//! Ephemeral per-window authority for optional exploration. Never durable identity authority.
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
use tauri::{async_runtime::Mutex, State, WebviewWindow};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Ticket {
    pub session: String,
    pub sequence: u64,
    pub request: u64,
}
#[derive(Default)]
pub(crate) struct Authority {
    states: Mutex<Sessions>,
}
#[derive(Default)]
struct Sessions {
    windows: HashMap<String, Entry>,
    require_write_session: bool,
}
struct Entry {
    session: String,
    sequence: u64,
    allowed: bool,
    request: u64,
    pending: bool,
    philosophy: Option<Philosophy>,
}
struct Philosophy {
    stop: Arc<AtomicBool>,
    claimed: bool,
}
impl Entry {
    fn revoke(&mut self) {
        self.pending = false;
        if let Some(work) = self.philosophy.take() {
            work.stop.store(true, Ordering::SeqCst);
        }
    }
}
impl Authority {
    pub async fn open(&self, window: &str) -> Result<String, String> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| "AUTH_ENTROPY_UNAVAILABLE")?;
        let session = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut states = self.states.lock().await;
        if let Some(old) = states.windows.get_mut(window) {
            old.revoke();
        }
        states.windows.insert(
            window.into(),
            Entry {
                session: session.clone(),
                sequence: 0,
                allowed: false,
                request: 0,
                pending: false,
                philosophy: None,
            },
        );
        Ok(session)
    }
    pub async fn update(
        &self,
        window: &str,
        session: &str,
        sequence: u64,
        reason: &str,
        assessing: bool,
    ) -> Result<u64, String> {
        if !["ALLOW", "NO_ANALYSIS", "PRESENCE", "CARE"].contains(&reason) {
            return Err("AUTH_REASON".into());
        }
        let mut states = self.states.lock().await;
        let e = states
            .windows
            .get_mut(window)
            .filter(|e| e.session == session)
            .ok_or("AUTH_SESSION_STALE")?;
        if sequence > e.sequence {
            e.sequence = sequence;
            e.allowed = reason == "ALLOW" && !assessing;
            e.revoke();
        }
        Ok(e.sequence)
    }
    pub async fn begin(
        &self,
        window: &str,
        session: &str,
        sequence: u64,
    ) -> Result<Ticket, String> {
        self.begin_for(window, session, sequence, false).await
    }
    async fn begin_for(
        &self,
        window: &str,
        session: &str,
        sequence: u64,
        philosophy: bool,
    ) -> Result<Ticket, String> {
        let mut states = self.states.lock().await;
        let e = states
            .windows
            .get_mut(window)
            .filter(|e| e.session == session && e.sequence == sequence && e.allowed)
            .ok_or("DISCOVERY_NOT_AUTHORIZED")?;
        e.request = e.request.checked_add(1).ok_or("AUTH_SEQUENCE_EXHAUSTED")?;
        e.revoke();
        e.pending = true;
        if philosophy {
            e.philosophy = Some(Philosophy {
                stop: Arc::new(AtomicBool::new(false)),
                claimed: false,
            });
        }
        Ok(Ticket {
            session: e.session.clone(),
            sequence: e.sequence,
            request: e.request,
        })
    }
    fn matches(e: &Entry, t: &Ticket) -> bool {
        e.session == t.session
            && e.sequence == t.sequence
            && e.request == t.request
            && e.allowed
            && e.pending
    }
    pub async fn current(&self, window: &str, t: &Ticket) -> bool {
        self.states
            .lock()
            .await
            .windows
            .get(window)
            .is_some_and(|e| e.philosophy.is_none() && Self::matches(e, t))
    }
    pub async fn claim_philosophy(&self, window: &str, ticket: &Ticket) -> Option<Arc<AtomicBool>> {
        let mut states = self.states.lock().await;
        let work = states
            .windows
            .get_mut(window)
            .filter(|e| Self::matches(e, ticket))?
            .philosophy
            .as_mut()?;
        if work.claimed {
            return None;
        }
        work.claimed = true;
        Some(work.stop.clone())
    }
    pub async fn finish_philosophy(&self, window: &str, ticket: &Ticket) -> bool {
        let mut states = self.states.lock().await;
        let Some(entry) = states
            .windows
            .get_mut(window)
            .filter(|e| e.philosophy.is_some() && Self::matches(e, ticket))
        else {
            return false;
        };
        entry.revoke();
        true
    }
    // Held through SQLite COMMIT/rollback. Updates and new requests use the SAME
    // mutex. Inference never holds it. Claim consumes the request even on failure.
    pub async fn with_commit<T>(
        &self,
        window: &str,
        t: &Ticket,
        commit: impl std::future::Future<Output = T>,
    ) -> Result<T, String> {
        let mut guard = self.states.lock().await;
        let e = guard
            .windows
            .get_mut(window)
            .filter(|e| e.philosophy.is_none() && Self::matches(e, t))
            .ok_or("DISCOVERY_REVOKED")?;
        e.pending = false;
        let result = commit.await;
        drop(guard);
        Ok(result)
    }

    // Hold the same lock through the commit of writes that can make new source
    // rows without an existing source or revision to check in SQLite.
    pub async fn with_source_write<T>(
        &self,
        window: &str,
        session: Option<&str>,
        write: impl std::future::Future<Output = T>,
    ) -> Result<T, &'static str> {
        let states = self.states.lock().await;
        let current = match session {
            Some(session) => states
                .windows
                .get(window)
                .is_some_and(|entry| entry.session == session),
            None => !states.require_write_session,
        };
        if !current {
            return Err("historySessionStale");
        }
        let result = write.await;
        drop(states);
        Ok(result)
    }

    pub async fn with_model_reset<T, E>(
        &self,
        window: &str,
        session: &str,
        reset: impl std::future::Future<Output = Result<T, E>>,
    ) -> Result<Result<T, E>, &'static str> {
        let mut states = self.states.lock().await;
        if !states
            .windows
            .get(window)
            .is_some_and(|entry| entry.session == session)
        {
            return Err("historySessionStale");
        }
        for entry in states.windows.values_mut() {
            entry.revoke();
        }
        let result = reset.await;
        if result.is_ok() {
            // Old documents and already queued calls cannot write to the empty
            // model. A new document opens an independent interaction session.
            states.windows.clear();
            states.require_write_session = true;
        }
        Ok(result)
    }
}
#[tauri::command]
pub(crate) async fn open_interaction_session(
    window: WebviewWindow,
    state: State<'_, Authority>,
) -> Result<String, String> {
    state.open(window.label()).await
}
#[tauri::command]
pub(crate) async fn sync_interaction_authority(
    window: WebviewWindow,
    state: State<'_, Authority>,
    session: String,
    sequence: u64,
    reason: String,
    assessing: bool,
) -> Result<u64, String> {
    state
        .update(window.label(), &session, sequence, &reason, assessing)
        .await
}
#[tauri::command]
pub(crate) async fn begin_optional_discovery(
    window: WebviewWindow,
    state: State<'_, Authority>,
    session: String,
    sequence: u64,
) -> Result<Ticket, String> {
    state.begin(window.label(), &session, sequence).await
}

#[tauri::command]
pub(crate) async fn begin_optional_philosophy(
    window: WebviewWindow,
    state: State<'_, Authority>,
    session: String,
    sequence: u64,
) -> Result<Ticket, String> {
    state
        .begin_for(window.label(), &session, sequence, true)
        .await
}

#[tauri::command]
pub(crate) async fn cancel_optional_philosophy(
    window: WebviewWindow,
    state: State<'_, Authority>,
    ticket: Ticket,
) -> Result<(), String> {
    state.finish_philosophy(window.label(), &ticket).await;
    Ok(())
}

#[cfg(test)]
mod philosophy_authority_tests {
    use super::*;

    #[test]
    fn philosophy_ticket_cannot_commit_discovery_and_is_revoked_by_care() {
        tauri::async_runtime::block_on(async {
            let authority = Authority::default();
            let session = authority.open("main").await.unwrap();
            authority
                .update("main", &session, 1, "ALLOW", false)
                .await
                .unwrap();
            let discovery = authority.begin("main", &session, 1).await.unwrap();
            assert!(authority
                .claim_philosophy("main", &discovery)
                .await
                .is_none());
            let ticket = authority
                .begin_for("main", &session, 1, true)
                .await
                .unwrap();
            assert!(!authority.current("main", &ticket).await);
            assert!(authority
                .with_commit("main", &ticket, async {})
                .await
                .is_err());
            let stop = authority.claim_philosophy("main", &ticket).await.unwrap();
            assert!(authority.claim_philosophy("main", &ticket).await.is_none());
            authority
                .update("main", &session, 2, "CARE", false)
                .await
                .unwrap();
            assert!(stop.load(Ordering::SeqCst));
            assert!(!authority.finish_philosophy("main", &ticket).await);
            assert!(authority
                .begin_for("main", &session, 2, true)
                .await
                .is_err());
        });
    }
}
