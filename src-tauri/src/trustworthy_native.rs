//! Bounded on-demand native adapter; no Self Model write path.
use crate::{
    cognitive_v2::Source,
    cognitive_v2_native::{plan, snapshot},
    persistence::SharedSqlitePool,
    semantic_provider::LocalSemanticProvider,
    trustworthy_cognition as core,
};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
#[derive(Default)]
pub(crate) struct TrustState {
    cache: Mutex<core::Cache>,
    busy: AtomicBool,
}
impl TrustState {
    pub fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }
}
pub(crate) async fn infer(
    provider: &LocalSemanticProvider,
    s: Source,
    now: i64,
    seed: u32,
) -> (core::Understanding, Value) {
    let p = provider.clone();
    let text = s.text.clone();
    let result = tauri::async_runtime::spawn_blocking(move || p.topic_proposal(&text, seed)).await;
    match result {
        Ok(Ok(receipt)) => (
            core::understand(s, Some(receipt["parsed"].clone()), now),
            receipt,
        ),
        other => (
            core::understand(s, None, now),
            json!({"error":format!("{other:?}")}),
        ),
    }
}
pub(crate) async fn explore(
    db: &SharedSqlitePool,
    provider: &LocalSemanticProvider,
    cache: &mut core::Cache,
    id: &str,
    history_allowed: bool,
    now: i64,
    lang: &str,
) -> Result<(Value, Value), String> {
    let started = std::time::Instant::now();
    for old in cache.sources() {
        match snapshot(db, &old.id).await? {
            Some(s) => {
                let _ = cache.get(&s, now);
            }
            None => cache.invalidate(&old.id),
        }
    }
    let Some(anchor) = snapshot(db, id).await? else {
        cache.clear();
        return Err("SOURCE_UNAVAILABLE".into());
    };
    let mut sources = vec![anchor];
    if history_allowed {
        sources.extend(plan(db, id, true).await?)
    }
    let mut understood = vec![];
    let mut receipts = vec![];
    let mut anchor_inference_failed = false;
    for s in sources.iter().take(core::MAX_HISTORY + 1) {
        if let Some(u) = cache.get(s, now) {
            understood.push(u);
            continue;
        }
        let (u, receipt) = infer(provider, s.clone(), now, 42).await;
        if receipt.get("error").is_some() {
            if s.id == id { anchor_inference_failed = true; }
        } else {
            cache.insert(u.clone());
        }
        receipts.push(json!({"sourceId":s.id,"receipt":receipt,"assessment":u}));
        understood.push(u);
    }
    let mut fresh = vec![];
    for s in &sources {
        match snapshot(db, &s.id).await? {
            Some(n) => {
                if n != *s {
                    cache.invalidate(&s.id)
                }
                fresh.push(n)
            }
            None => cache.invalidate(&s.id),
        }
    }
    let anchor = understood
        .iter()
        .find(|u| u.source.id == id)
        .ok_or("SOURCE_UNAVAILABLE")?;
    let mut view = core::view(
        anchor,
        &understood,
        &fresh,
        now.saturating_add(started.elapsed().as_millis().try_into().unwrap_or(i64::MAX)),
        lang,
    );
    if anchor_inference_failed {
        // Keep deterministic source comparison available, but do not present a
        // model failure as a completed philosophical relevance judgment.
        view["philosophy"] = json!([]);
        view["philosophyEmpty"] = json!(if lang == "zh" {
            "本地哲学推理未能运行。请检查本地模型设置后重试。"
        } else {
            "Local philosophical inference could not run. Check the local model settings and try again."
        });
        view["inferenceUnavailable"] = json!(true);
    }
    Ok((
        view,
        json!({"receipts":receipts,"selfModelWrites":false,"contract":core::contract()}),
    ))
}
#[cfg(all(feature = "isolated-qa", debug_assertions))]
async fn task070_delayed_fixture(
    directory: &std::path::Path,
    source_id: &str,
) -> Option<Result<Value, String>> {
    // Explicit per-session QA activation. task065_reflect itself is absent from normal builds.
    if std::fs::read(directory.join("task070-async-probe.enabled")).ok().as_deref()
        != Some(b"NOUS_TASK070_ASYNC_V1\n")
    {
        return None;
    }
    let (delay_ms, title) = match source_id {
        "task070-slow-a" => (20_000, "TASK070 slow A"),
        "task070-slow-c" => (20_000, "TASK070 slow C"),
        "task070-fast-b" => (400, "TASK070 fast B"),
        "task070-error" => (400, "TASK070 error"),
        _ => return None,
    };
    let id = source_id.to_owned();
    Some(
        tauri::async_runtime::spawn_blocking(move || {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            if id == "task070-error" {
                return Err("TASK070_SYNTHETIC_NATIVE_ERROR".into());
            }
            let source = json!({
                "id": id,
                "text": "Synthetic QA source; no personal history or model output.",
                "recorded_at_ms": 0
            });
            Ok(json!({
                "format": "TRUST_VIEW_V1",
                "source": source.clone(),
                "mirror": [],
                "philosophy": [{
                    "title": title,
                    "sentences": ["Synthetic delayed native response for publication-order verification."],
                    "question": null,
                    "sources": [source]
                }],
                "explorationLabel": "QA ordering fixture",
                "empty": "No QA mirror card.",
                "philosophyEmpty": "No QA philosophy card."
            }))
        })
        .await
        .map_err(|e| e.to_string())
        .and_then(|result| result),
    )
}

#[cfg(all(feature = "isolated-qa", debug_assertions))]
fn task071_real_delay_enabled(directory: &std::path::Path) -> bool {
    std::fs::read(directory.join("task071-real-inference-delay.enabled"))
        .ok()
        .as_deref()
        == Some(b"NOUS_TASK071_REAL_INFERENCE_DELAY_V1\n")
}

#[cfg(all(feature = "isolated-qa", debug_assertions))]
#[tauri::command]
pub(crate) async fn task065_reflect(
    app: tauri::AppHandle,
    source_id: String,
    history_allowed: bool,
    language: String,
) -> Result<Value, String> {
    use tauri::Manager;
    let session = app.state::<crate::qa_isolation::SessionDirectory>();
    #[cfg(debug_assertions)]
    if let Some(result) = task070_delayed_fixture(&session.0, &source_id).await {
        return result;
    }
    let state = app.state::<TrustState>();
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("BUSY".into());
    }
    struct Busy<'a>(&'a AtomicBool);
    impl Drop for Busy<'_> {
        fn drop(&mut self) {
            self.0.store(false, Ordering::SeqCst)
        }
    }
    let _busy = Busy(&state.busy);
    let mut cache = std::mem::take(&mut *state.cache.lock().unwrap());
    let db = app.state::<SharedSqlitePool>();
    let provider = app.state::<LocalSemanticProvider>();
    let result = explore(
        db.inner(),
        provider.inner(),
        &mut cache,
        &source_id,
        history_allowed,
        chrono::Utc::now().timestamp_millis(),
        &language,
    )
    .await;
    // QA-only timing probe: hold the genuine model result before IPC publication.
    // The exact per-session marker is absent from standard preview sessions.
    #[cfg(debug_assertions)]
    if result.is_ok() && task071_real_delay_enabled(&session.0) {
        let _ = tauri::async_runtime::spawn_blocking(|| {
            std::thread::sleep(std::time::Duration::from_secs(15));
        }).await;
    }
    // This QA path intentionally drops cache at each UI request: no raw derivatives
    // survive closing the view or a source-deletion event. Tests exercise bounded reuse separately.
    cache.clear();
    result.map(|(view, _)| view)
}
#[cfg(all(feature = "isolated-qa", debug_assertions))]
#[tauri::command]
pub(crate) fn task065_clear(
    state: tauri::State<'_, TrustState>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) {
    state.clear();
}
#[cfg(test)]
#[path = "../../experiments/trustworthy-cognition/native_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "../../experiments/task071/native_unavailable_tests.rs"]
mod task071_unavailable_tests;

#[cfg(all(feature = "isolated-qa", debug_assertions))]
#[tauri::command]
pub(crate) async fn task065_seed(app: tauri::AppHandle) -> Result<(), String> {
    use crate::{
        domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
        historical_retrieval as history,
        persistence::SqliteSelfModelRepository,
    };
    use tauri::Manager;
    let session = app.state::<crate::qa_isolation::SessionDirectory>();
    let db = app.state::<SharedSqlitePool>();
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
        .fetch_one(db.pool())
        .await
        .map_err(|e| e.to_string())?;
    if count != 0 {
        return Err("EMPTY_QA_REQUIRED".into());
    }
    let subject =
        SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic Task065").unwrap();
    let cases: Value = serde_json::from_str(include_str!(
        "../../experiments/trustworthy-cognition/regression.json"
    ))
    .unwrap();
    let mut receipts = vec![];
    for (i, id) in [
        "value_zh",
        "leisure_zh",
        "love_zh",
        "authorship_zh",
        "authorship_en",
        "nested_imagination",
    ]
    .into_iter()
    .enumerate()
    {
        let c = cases
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap();
        let text = c["text"].as_str().unwrap();
        let at = chrono::Utc::now().timestamp_millis() + i as i64;
        let turn = RawUserTurn::new(
            RawUserTurnId::new(id).unwrap(),
            SelfSubjectId::new("self").unwrap(),
            text,
            at,
        )
        .unwrap();
        SqliteSelfModelRepository::new(db.inner().clone())
            .create_raw_user_turn_atomic(&turn, if i == 0 { Some(&subject) } else { None })
            .await
            .map_err(|e| e.to_string())?;
        let request=serde_json::from_value(json!({"requestId":format!("task065-{id}"),"source":{"id":id,"text":text,"submittedAtMs":at},"context":{"revision":"synthetic-v1","purpose":"understand","goal":null,"controls":["NO_MORE_QUESTIONS"]}})).unwrap();
        let response = serde_json::to_value(
            crate::semantic_provider::request_semantic_proposal(request, app.clone()).await,
        )
        .unwrap();
        if response["status"] == "READY" {
            if let Some(raw) = response["rawOutput"].as_str() {
                let wire: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
                history::record(
                    db.inner(),
                    history::SemanticRecord {
                        source_id: id.into(),
                        wire,
                        provider_identity: response["identity"].clone(),
                    },
                )
                .await
                .map_err(|e| e.to_string())?;
            }
        }
        receipts.push(json!({"id":id,"response":response}));
    }
    std::fs::write(
        session.0.join("task065-seed-receipts.json"),
        serde_json::to_vec_pretty(&receipts).unwrap(),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
