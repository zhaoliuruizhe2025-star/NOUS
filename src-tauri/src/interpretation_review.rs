//! Explicit review of source-bound display readings, not an SM-v1 authorization.
use serde::{Deserialize, Serialize};
use sqlx::{Connection, Row, Sqlite, Transaction};
use tauri::State;
use crate::persistence::{PersistenceError, SharedSqlitePool};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub(crate) struct Review {
    node_id: String, revision: i64, source_id: String, source_text: String, original_statement: String,
    statement: String, category: String, action: String, created_at_ms: i64,
}
#[derive(Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    node_id: String, source_id: String, expected_source_text: String, expected_revision: i64,
    original_statement: String, statement: String, category: String, action: String,
}
fn invalid() -> String { "interpretationChangedOrUnavailable".into() }

pub(crate) async fn export(tx: &mut Transaction<'_, Sqlite>) -> Result<Vec<Review>, PersistenceError> {
    let exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='interpretation_reviews'").fetch_one(&mut **tx).await?;
    if exists==0 { return Ok(vec![]) }
    Ok(sqlx::query("SELECT v.*,r.text AS source_text FROM interpretation_reviews v JOIN raw_user_turns r ON r.id=v.source_id ORDER BY node_id,revision").fetch_all(&mut **tx).await?.into_iter().map(|r|Review {
        node_id:r.get("node_id"),revision:r.get("revision"),source_id:r.get("source_id"),
        source_text:r.get("source_text"),original_statement:r.get("original_statement"),statement:r.get("statement"),
        category:r.get("category"),action:r.get("action"),created_at_ms:r.get("created_at_ms"),
    }).collect())
}
async fn load(db:&SharedSqlitePool)->Result<Vec<Review>,String> {
    let mut c=db.acquire_verified_connection().await.map_err(|_|invalid())?;
    let mut tx=(**c.connection()).begin().await.map_err(|_|invalid())?;
    let result=export(&mut tx).await.map_err(|_|invalid())?;
    tx.commit().await.map_err(|_|invalid())?;
    Ok(result)
}
#[tauri::command]
pub(crate) async fn load_interpretation_reviews(db:State<'_,SharedSqlitePool>)->Result<Vec<Review>,String>{load(db.inner()).await}

async fn apply(db:&SharedSqlitePool,r:Request,at:i64)->Result<Vec<Review>,String>{
    if !["CONFIRM","CORRECT","REJECT","RECLASSIFY"].contains(&r.action.as_str()) ||
        !["unknown","thought","opinion","belief","portrait"].contains(&r.category.as_str()) ||
        r.statement.trim().is_empty() || r.statement.len()>16384 || r.original_statement.trim().is_empty() || r.original_statement.len()>16384 || r.expected_revision<0 {
        return Err(invalid())
    }
    let mut c=db.acquire_verified_connection().await.map_err(|_|invalid())?;
    let mut tx=(**c.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_|invalid())?;
    let raw:Option<String>=sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?").bind(&r.source_id).fetch_optional(&mut *tx).await.map_err(|_|invalid())?;
    if raw.as_deref()!=Some(r.expected_source_text.as_str()) { return Err(invalid()) }
    let replaced:i64=sqlx::query_scalar("SELECT count(*) FROM history_corrections WHERE target_id=?").bind(&r.source_id).fetch_one(&mut *tx).await.map_err(|_|invalid())?;
    if replaced>0 {return Err(invalid())}
    // Bind to an existing source, never an arbitrary model/candidate ID.
    let portrait=r.node_id==format!("portrait:{}",r.source_id);
    if portrait {
        let exists:i64=sqlx::query_scalar("SELECT count(*) FROM story_calibration_versions WHERE source_id=? AND state='CURRENT'").bind(&r.source_id).fetch_one(&mut *tx).await.map_err(|_|invalid())?;
        if exists!=1 { return Err(invalid()) }
    } else {
        let wire:Option<String>=sqlx::query_scalar("SELECT wire FROM history_semantics WHERE source_id=?").bind(&r.source_id).fetch_optional(&mut *tx).await.map_err(|_|invalid())?;
        let wire:serde_json::Value=serde_json::from_str(wire.as_deref().ok_or_else(invalid)?).map_err(|_|invalid())?;
        if !wire["items"].as_array().into_iter().flatten().any(|i|i["id"].as_str().is_some_and(|id|r.node_id==format!("material:{}:{}",r.source_id,id)) && i["perspective"]=="user" && i["modality"]=="reported") { return Err(invalid()) }
    }
    let previous=export(&mut tx).await.map_err(|_|invalid())?.into_iter().filter(|v|v.node_id==r.node_id).last();
    if previous.as_ref().map_or(0,|v|v.revision)!=r.expected_revision { return Err(invalid()) }
    let original=previous.as_ref().map_or(r.original_statement.as_str(),|v|v.original_statement.as_str());
    if let Some(p)=&previous {
        if p.source_id!=r.source_id || (r.action!="CORRECT" && r.statement!=p.statement) || (r.action=="CONFIRM" && r.category!=p.category) {return Err(invalid())}
    } else if r.action!="CORRECT" && r.statement!=r.original_statement { return Err(invalid()) }
    sqlx::query("INSERT INTO interpretation_reviews VALUES(?,?,?,?,?,?,?,?)")
        .bind(&r.node_id).bind(r.expected_revision+1).bind(&r.source_id).bind(original)
        .bind(&r.statement).bind(&r.category).bind(&r.action).bind(at).execute(&mut *tx).await.map_err(|_|invalid())?;
    if r.action!="CONFIRM" {
        // Quarantine the challenged machine extraction and existing dependents.
        // The raw source is intact; feedback text does not impersonate a raw experience.
        crate::historical_retrieval::invalidate_interpretation(&mut tx,&r.source_id,&format!("review:{}:{}",r.node_id,r.expected_revision+1),at).await.map_err(|_|invalid())?;
    }
    let result=export(&mut tx).await.map_err(|_|invalid())?;
    tx.commit().await.map_err(|_|invalid())?;
    Ok(result)
}
#[tauri::command]
pub(crate) async fn review_interpretation(db:State<'_,SharedSqlitePool>,request:Request)->Result<Vec<Review>,String>{
    let at=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|invalid())?.as_millis() as i64;
    apply(db.inner(),request,at).await
}

#[cfg(test)]
#[path="interpretation_review_tests.rs"]
mod tests;
