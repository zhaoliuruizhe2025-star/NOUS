//! Fixed Owner trial words, available only in the explicitly bound isolated QA app.
//! The fixture supplies source-local proposals, never pair labels or durable belief authority.
use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    historical_retrieval as history,
    persistence::{SharedSqlitePool, SqliteSelfModelRepository},
};
use serde_json::{json, Value};

pub(crate) async fn seed(db: &SharedSqlitePool) -> Result<(), String> {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
        .fetch_one(db.pool())
        .await
        .map_err(|_| "TASK061_SEED_UNAVAILABLE")?;
    if count != 0 {
        return Err("TASK061_REQUIRES_EMPTY_QA_DATABASE".into());
    }
    let fixture: Value = serde_json::from_str(include_str!(
        "../../experiments/mind-mirror-philosophy-v0/task061_inputs.json"
    ))
    .map_err(|_| "TASK061_FIXTURE_INVALID")?;
    if fixture["format"] != "TASK061_OWNER_TRIAL_SYNTHETIC_ONLY" {
        return Err("TASK061_FIXTURE_INVALID".into());
    }
    let subject = SelfSubject::new(
        SelfSubjectId::new("self").unwrap(),
        "Synthetic Task061 trial",
    )
    .map_err(|_| "TASK061_FIXTURE_INVALID")?;
    for (index, r) in fixture["records"]
        .as_array()
        .ok_or("TASK061_FIXTURE_INVALID")?
        .iter()
        .enumerate()
    {
        let id = r["id"].as_str().ok_or("TASK061_FIXTURE_INVALID")?;
        let words = r["raw"].as_str().ok_or("TASK061_FIXTURE_INVALID")?;
        let turn = RawUserTurn::new(
            RawUserTurnId::new(id).map_err(|_| "TASK061_FIXTURE_INVALID")?,
            SelfSubjectId::new("self").unwrap(),
            words,
            1793550000000 + index as i64,
        )
        .map_err(|_| "TASK061_FIXTURE_INVALID")?;
        SqliteSelfModelRepository::new(db.clone())
            .create_raw_user_turn_atomic(&turn, if index == 0 { Some(&subject) } else { None })
            .await
            .map_err(|_| "TASK061_SEED_UNAVAILABLE")?;
        let item = json!({"id":"item-1","kind":r["kind"],"perspective":"user","modality":r["modality"],"temporalScope":r["temporalScope"],"meaning":words,"support":{"sourceTurnId":id,"excerpt":words}});
        history::record(db, history::SemanticRecord {
            source_id: id.into(),
            provider_identity: json!({"provider":"TASK061_FIXED_SYNTHETIC_PROPOSAL_NOT_GEMMA"}),
            wire: json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[item],"unknowns":[]}),
        })
        .await
        .map_err(|_| "TASK061_SEED_UNAVAILABLE")?;
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn task061_seed(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<(), String> {
    seed(database.inner()).await
}
