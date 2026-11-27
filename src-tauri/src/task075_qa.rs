//! Deterministic concurrency fixture, compiled ONLY for debug isolated-qa.
//! No model claim: this bypasses generation, not authorization or SQLite commit.
use super::*;
use tauri::{
    async_runtime::{Mutex, Sender},
    Manager,
};
#[derive(Default)]
pub(crate) struct Barrier {
    release: Mutex<Option<Sender<()>>>,
}
pub(crate) fn enabled(app: &tauri::AppHandle) -> bool {
    app.try_state::<crate::qa_isolation::SessionDirectory>()
        .is_some_and(|d| {
            std::fs::read(d.0.join("task075-authority.marker"))
                .ok()
                .as_deref()
                == Some(b"NOUS_TASK075_AUTH_QA_V1\n")
        })
}
fn check(app: &tauri::AppHandle) -> Result<(), String> {
    if enabled(app) {
        Ok(())
    } else {
        Err("TASK075_QA_ONLY".into())
    }
}
const WORDS:[&str;3]=[
 "2026-01-03: At work I asked to choose the order of my tasks instead of having every step assigned.",
 "2026-03-12: With my partner I want closeness, but also room to make my own decisions.",
 "2026-06-08: In a family discussion I pushed back when someone decided what would be best for me without asking."];
#[tauri::command]
pub(crate) async fn task075_seed(app: tauri::AppHandle) -> Result<(), String> {
    check(&app)?;
    let db = app.state::<SharedSqlitePool>();
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
        .fetch_one(db.pool())
        .await
        .map_err(|e| e.to_string())?;
    if count != 0 {
        return Err("QA_SEED_REQUIRES_EMPTY_DATABASE".into());
    }
    use crate::domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId};
    let subject = SelfSubject::new(
        SelfSubjectId::new("self").unwrap(),
        "Task075 synthetic concurrency QA",
    )
    .unwrap();
    let repo = crate::persistence::SqliteSelfModelRepository::new(db.inner().clone());
    for (i, text) in WORDS.iter().enumerate() {
        let id = format!("task075-{i}");
        let at = 1793890000000 + i as i64;
        let turn = RawUserTurn::new(
            RawUserTurnId::new(&id).unwrap(),
            SelfSubjectId::new("self").unwrap(),
            *text,
            at,
        )
        .unwrap();
        repo.create_raw_user_turn_atomic(&turn, if i == 0 { Some(&subject) } else { None })
            .await
            .map_err(|e| e.to_string())?;
        crate::beta_loop::source_provenance(
            &db,
            &id,
            "USER_VOLUNTEERED",
            Some(format!("episode-{i}")),
        )
        .await
        .map_err(|e| e.to_string())?;
        history::record(&db,history::SemanticRecord{source_id:id.clone(),provider_identity:json!({"provider":"TASK075_DETERMINISTIC_NOT_MODEL"}),wire:json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[{"id":"report","kind":"thought","perspective":"user","modality":"reported","temporalScope":"past","meaning":text,"support":{"sourceTurnId":id,"excerpt":text}}]})}).await.map_err(|e|e.to_string())?;
    }
    Ok(())
}
pub(crate) async fn run(
    app: &tauri::AppHandle,
    window: &str,
    request: &DiscoveryRequest,
    sources: &[Source],
    revision: i64,
    provenance: &[ProvenanceRow],
) -> Result<Value, String> {
    check(app)?;
    if sources.len() != 3 || sources.iter().any(|s| !WORDS.contains(&raw(s))) {
        return Err("QA_EXACT_SYNTHETIC_SOURCES_REQUIRED".into());
    }
    let mut p=Proposal{kind:"RECURRING_THEME".into(),statement:if request.locale=="en"{"Having a say in choices may matter across work, family discussion and closeness, although these settings differ."}else{"在工作、家庭讨论和亲密关系中，参与自己的选择可能是反复出现的考虑，但这些情境并不相同。"}.into(),context:if request.locale=="en"{"Choice within work and close relationships"}else{"工作和亲密关系中的选择"}.into(),rationale:if request.locale=="en"{"These separate accounts each describe participation in personal choices."}else{"这些独立记录都描述了参与个人选择的情况。"}.into(),limits:vec![],alternatives:vec![],assessments:sources.iter().map(|s|Assessment{source_id:id(s).into(),role:"SUPPORTING".into(),excerpt:raw(s).into(),context:if request.locale=="en"{"A recorded choice in its own setting"}else{"各自情境中记录的选择"}.into(),reason:if request.locale=="en"{"The source describes wanting a say in a choice."}else{"原始记录描述了希望参与选择。"}.into(),date:raw(s)[..10].into()}).collect(),change_source_id:String::new(),change_excerpt:String::new()};
    bound_explanation(&mut p, &request.locale);
    assess(sources, &p).map_err(|e| format!("QA_ASSESS:{e}"))?;
    if !locale_ok(sources, &p, &request.locale) {
        return Err("QA_LOCALE".into());
    }
    let barrier = app.state::<Barrier>();
    let (tx, mut rx) = tauri::async_runtime::channel(1);
    {
        let mut state = barrier.release.lock().await;
        if state.is_some() {
            return Err("QA_ALREADY_PAUSED".into());
        }
        *state = Some(tx);
    }
    receipt(
        app,
        json!({"event":"PAUSED_BEFORE_COMMIT","ticket":request.ticket}),
    );
    rx.recv().await.ok_or("QA_BARRIER_CLOSED")?;
    let db = app.state::<SharedSqlitePool>();
    let authority = app.state::<crate::native_interaction::Authority>();
    let result = authorized_commit_with_provenance(
        &authority,
        window,
        &request.ticket,
        &db,
        sources,
        &p,
        &json!({"provider":"TASK075_DETERMINISTIC_NOT_MODEL","requestedLocale":request.locale}),
        revision,
        Some(provenance),
    )
    .await;
    let status = match &result {
        Ok(_) => "CANDIDATE_PROPOSED",
        Err(e) if e == "DISCOVERY_REVOKED" => "CANCELLED",
        Err(_) => "NOT_PUBLISHED",
    };
    let reply = json!({"status":status,"examined":sources.len(),"selfModelChanged":false});
    receipt(
        app,
        json!({"event":"COMMIT_RESULT","result":reply,"error":result.err()}),
    );
    Ok(reply)
}
fn receipt(app: &tauri::AppHandle, value: Value) {
    use std::io::Write;
    let directory = app.state::<crate::qa_isolation::SessionDirectory>();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.0.join("task075-receipts.jsonl"))
    {
        let _ = writeln!(f, "{value}");
    }
}
#[tauri::command]
pub(crate) async fn task075_release(app: tauri::AppHandle) -> Result<(), String> {
    check(&app)?;
    let state = app.state::<Barrier>();
    let tx = state.release.lock().await.take().ok_or("QA_NOT_PAUSED")?;
    tx.send(()).await.map_err(|_| "QA_CLOSED".into())
}
#[tauri::command]
pub(crate) async fn task075_probe(app: tauri::AppHandle) -> Result<Value, String> {
    check(&app)?;
    let db = app.state::<SharedSqlitePool>();
    let doc = load(&db).await.map_err(|e| e.to_string())?;
    let state = app.state::<Barrier>();
    let result = json!({"paused":state.release.lock().await.is_some(),"revision":doc.revision,"versions":doc.versions.iter().map(|v|json!({"candidateId":v.candidate_id,"version":v.version,"lifecycle":v.lifecycle,"validity":v.validity})).collect::<Vec<_>>()});
    receipt(&app, json!({"event":"DATABASE_PROBE","state":result}));
    Ok(result)
}
