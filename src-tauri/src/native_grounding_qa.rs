//! Fixed synthetic input setup, absent from normal builds. Never labels pairs.
use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    historical_retrieval as history,
    persistence::{SharedSqlitePool, SqliteSelfModelRepository},
};
use serde_json::{json, Value};
async fn raw(db: &SharedSqlitePool, id: &str, text: &str, at: i64) -> Result<(), String> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(db.pool())
        .await
        .map_err(|e| e.to_string())?;
    let subject =
        SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic Task056").unwrap();
    let turn = RawUserTurn::new(
        RawUserTurnId::new(id).unwrap(),
        SelfSubjectId::new("self").unwrap(),
        text,
        at,
    )
    .unwrap();
    SqliteSelfModelRepository::new(db.clone())
        .create_raw_user_turn_atomic(&turn, if count == 0 { Some(&subject) } else { None })
        .await
        .map(|_| ())
        .map_err(|_| "TASK056_SEED_FAILED".into())
}
pub(crate) async fn seed(db: &SharedSqlitePool) -> Result<(), String> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
        .fetch_one(db.pool())
        .await
        .map_err(|_| "TASK056_SEED_FAILED")?;
    if count != 0 {
        return Err("TASK056_SEED_REQUIRES_EMPTY_DATABASE".into());
    }
    let fixture: Value = serde_json::from_str(include_str!(
        "../../experiments/mind-mirror-philosophy-v0/task056_inputs.json"
    ))
    .unwrap();
    for (index, r) in fixture["records"].as_array().unwrap().iter().enumerate() {
        let id = r["id"].as_str().unwrap();
        let text = r["raw"].as_str().unwrap();
        raw(db, id, text, 1700000000000 + index as i64).await?;
        let item = json!({"id":"item-1","kind":r["kind"],"perspective":r["perspective"],"modality":r["modality"],"temporalScope":r["temporalScope"],"meaning":text,"support":{"sourceTurnId":id,"excerpt":text}});
        history::record(db,history::SemanticRecord{source_id:id.into(),provider_identity:json!({"provider":"TASK056_SYNTHETIC_SCHEMA_FIXTURE_NOT_MODEL_RUN"}),wire:json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[item],"unknowns":[]})}).await.map_err(|_|"TASK056_SEED_FAILED")?;
    }
    Ok(())
}
pub(crate) async fn correct(db: &SharedSqlitePool) -> Result<(), String> {
    raw(
        db,
        "task056-correction",
        "That earlier synthetic statement was not an accurate account.",
        1700000000999,
    )
    .await?;
    history::correct(
        db,
        history::CorrectionRequest {
            source_id: "task056-1".into(),
            correction_source_id: "task056-correction".into(),
            target_kind: "SOURCE".into(),
        },
    )
    .await
    .map_err(|_| "TASK056_CORRECTION_FAILED".into())
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task056_seed(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<(), String> {
    seed(database.inner()).await
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task056_correct(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<(), String> {
    correct(database.inner()).await
}
