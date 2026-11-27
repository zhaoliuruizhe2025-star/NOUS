//! Snapshot binding, not semantic entailment or authorization.
//! Current extraction never receives retrieved prose. A result may be saved only
//! while its raw source, interpretation revision and clarification parent remain
//! the same. Existing source-review/SM transactions still own content authority.
use crate::persistence::{PersistenceError, SharedSqlitePool};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{Connection, Sqlite, Transaction};

fn fail() -> PersistenceError { PersistenceError::NotReady("SOURCE_BINDING_UNAVAILABLE_OR_REVIEW_REQUIRED".into()) }
fn hash(s: &str) -> String { format!("{:x}", Sha256::digest(s.as_bytes())) }

async fn source(tx: &mut Transaction<'_, Sqlite>, id: &str, current: bool) -> Result<Value, PersistenceError> {
    let raw: Option<(String,i64)> = sqlx::query_as("SELECT text,submitted_at_ms FROM raw_user_turns WHERE id=?")
        .bind(id).fetch_optional(&mut **tx).await?;
    let (text,time)=raw.ok_or_else(fail)?;
    let invalid:i64=sqlx::query_scalar("SELECT (EXISTS(SELECT 1 FROM history_documents WHERE source_id=? AND excluded=1) OR EXISTS(SELECT 1 FROM history_corrections WHERE target_id=?) OR EXISTS(SELECT 1 FROM history_semantics WHERE source_id=? AND state<>'CURRENT'))")
        .bind(id).bind(id).bind(id).fetch_one(&mut **tx).await?;
    if invalid!=0 {return Err(fail())}
    let semantic:Option<(i64,String)>=sqlx::query_as("SELECT revision,wire FROM history_semantics WHERE source_id=?")
        .bind(id).fetch_optional(&mut **tx).await?;
    let reviews:Vec<(String,i64,String)>=sqlx::query_as("SELECT node_id,revision,action FROM interpretation_reviews WHERE source_id=? ORDER BY node_id,revision")
        .bind(id).fetch_all(&mut **tx).await?;
    if (current && !reviews.is_empty()) || reviews.iter().any(|(_,_,a)|a=="CORRECT"||a=="REJECT") {return Err(fail())}
    Ok(json!({"id":id,"rawSha256":hash(&text),"submittedAtMs":time,
        "semanticRevision":semantic.as_ref().map(|s|s.0),
        "semanticSha256":semantic.as_ref().map(|s|hash(&s.1)),"reviews":reviews}))
}

// A confirmed display review does not block reading the original words.
// Corrections, rejection, exclusion and stale semantics still fail closed.
pub(crate) async fn reflection_binding(tx: &mut Transaction<'_, Sqlite>, id: &str) -> Result<Value, PersistenceError> {
    Ok(json!({"current":source(tx,id,false).await?}))
}

pub(crate) async fn capture_tx(tx:&mut Transaction<'_,Sqlite>,id:&str)->Result<Value,PersistenceError>{
    let current=source(tx,id,true).await?;
    let parent:Option<(String,String)>=sqlx::query_as("SELECT parent_source_id,run_id FROM beta_clarification_answers WHERE source_id=?")
        .bind(id).fetch_optional(&mut **tx).await?;
    let parent=if let Some((parent_id,run_id))=parent {
        Some(json!({"runId":run_id,"source":source(tx,&parent_id,false).await?}))
    } else {None};
    Ok(json!({"contract":"SOURCE_SNAPSHOT_V1","current":current,"parent":parent,"semanticEntailmentProved":false}))
}

pub(crate) async fn capture(db:&SharedSqlitePool,id:&str,text:&str,time:i64)->Result<Value,PersistenceError>{
    let mut connection=db.acquire_verified_connection().await?;
    let mut tx=connection.connection().begin().await?;
    let binding=capture_tx(&mut tx,id).await?;
    if binding["current"]["rawSha256"]!=hash(text)||binding["current"]["submittedAtMs"]!=time {return Err(fail())}
    tx.rollback().await?;
    Ok(binding)
}
