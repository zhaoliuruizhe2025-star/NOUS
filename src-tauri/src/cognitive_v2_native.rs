//! On-demand research integration using existing index and access state.
//! No Tauri production command is registered; no Owner database is used by tests.
use crate::{cognitive_v2 as core, historical_retrieval as history, persistence::SharedSqlitePool, semantic_provider::LocalSemanticProvider};
use serde_json::{json,Value};

pub(crate) async fn snapshot(db:&SharedSqlitePool,id:&str)->Result<Option<core::Source>,String>{
 let Some(raw)=history::load_source(db,id).await.map_err(|e|e.to_string())? else{return Ok(None)};
 let mut c=db.acquire_verified_connection().await.map_err(|e|e.to_string())?;
 let row:Option<(Option<i64>,Option<String>,Option<String>)>=sqlx::query_as("SELECT s.revision,s.wire,s.source_metadata FROM raw_user_turns r LEFT JOIN history_semantics s ON s.source_id=r.id LEFT JOIN history_documents d ON d.source_id=r.id WHERE r.id=? AND coalesce(d.excluded,0)=0 AND (s.state IS NULL OR s.state='CURRENT') AND NOT EXISTS(SELECT 1 FROM history_corrections h WHERE h.target_id=r.id)").bind(id).fetch_optional(&mut **c.connection()).await.map_err(|e|e.to_string())?;
 let Some((revision,wire,metadata))=row else{return Ok(None)};
 if let Some(ref w)=wire {let v:Value=serde_json::from_str(w).map_err(|_|"CORRUPT_SEMANTICS")?;if v["recommendedInteractionAction"]!="NO_QUESTION"{return Ok(None)}}
 Ok(Some(core::Source{id:id.into(),text:raw["text"].as_str().ok_or("SOURCE_TEXT")?.into(),recorded_at_ms:raw["submittedAtMs"].as_i64().ok_or("SOURCE_TIME")?,version:core::digest(&json!([revision,wire,metadata]).to_string()),allowed:true}))
}
// FTS is only one candidate lane. A bounded recent fallback allows zero-token-overlap
// expressions to be considered; history-wide semantic recall is NOT claimed.
pub(crate) async fn plan(db:&SharedSqlitePool,id:&str,history_allowed:bool)->Result<Vec<core::Source>,String>{
 if !history_allowed{return Ok(vec![])}
 let retrieved=history::retrieve(db,history::Request{current_experience_id:id.into(),history_allowed,excluded_sources:vec![],excluded_topics:vec![],from_ms:None,to_ms:None,explicit_reference:None,selection_feedback_id:None,top_k:Some(core::MAX_HISTORY)}).await.map_err(|e|e.to_string())?;
 if retrieved.status=="HISTORY_NOT_ALLOWED"{return Ok(vec![])}
 let mut ids:Vec<String>=retrieved.results.iter().filter_map(|r|r.source["raw"]["id"].as_str().map(str::to_owned)).collect();
 let mut c=db.acquire_verified_connection().await.map_err(|e|e.to_string())?;
 let recent:Vec<String>=sqlx::query_scalar("SELECT r.id FROM raw_user_turns r LEFT JOIN history_documents d ON d.source_id=r.id LEFT JOIN history_semantics s ON s.source_id=r.id WHERE r.id<>? AND coalesce(d.excluded,0)=0 AND (s.state IS NULL OR s.state='CURRENT') AND NOT EXISTS(SELECT 1 FROM history_corrections h WHERE h.target_id=r.id) ORDER BY r.submitted_at_ms DESC,r.id LIMIT 3").bind(id).fetch_all(&mut **c.connection()).await.map_err(|e|e.to_string())?;
 drop(c);
 for r in recent {if !ids.contains(&r){ids.push(r)}}
 let mut sources=vec![];
 for candidate in ids {if candidate==id{continue}if let Some(s)=snapshot(db,&candidate).await?{sources.push(s)}if sources.len()>=core::MAX_HISTORY{break}}
 Ok(sources)
}
pub(crate) async fn infer(provider:&LocalSemanticProvider,source:core::Source,now:i64)->Result<(core::Assessment,Value),String>{
 let p=provider.clone();let text=source.text.clone();
 let first=tauri::async_runtime::spawn_blocking(move||p.cognitive_proposal(&text,None,42)).await.map_err(|e|e.to_string())??;
 let candidate=serde_json::from_value::<core::Projection>(first["parsed"].clone()).ok().is_some_and(|p|p.candidate());
 let second=if candidate {let p=provider.clone();let text=source.text.clone();let proposal=first["parsed"].clone();Some(tauri::async_runtime::spawn_blocking(move||p.cognitive_proposal(&text,Some(&proposal),143)).await.map_err(|e|e.to_string())??)}else{None};
 let assessment=core::assess(source,first["parsed"].clone(),second.as_ref().map(|r|r["parsed"].clone()),now);
 Ok((assessment,json!({"first":first,"verification":second})))
}
pub(crate) async fn explore(db:&SharedSqlitePool,provider:&LocalSemanticProvider,cache:&mut core::Cache,id:&str,history_allowed:bool,now:i64,language:&str)->Result<Value,String>{
 // Revalidate the bounded cache itself, including sources no longer returned by
 // retrieval. Otherwise corrected/deleted source text could linger in RAM.
 for old in cache.sources(){
  match snapshot(db,&old.id).await? {Some(current)=>{let _=cache.get(&current,now);},None=>cache.invalidate(&old.id)}
 }
 let Some(anchor)=snapshot(db,id).await? else{cache.clear();return Err("SOURCE_UNAVAILABLE".into())};
 let mut sources=vec![anchor];sources.extend(plan(db,id,history_allowed).await?);
 let mut readings=vec![];let mut receipts=vec![];
 for s in sources.iter().take(core::MAX_HISTORY+1){
  if let Some(r)=cache.get(s,now){readings.push(r);continue}
  match infer(provider,s.clone(),now).await {Ok((assessment,receipt))=>{receipts.push(json!({"sourceId":s.id,"assessmentStatus":assessment.status,"receipt":receipt}));if let Some(r)=assessment.reading{cache.insert(r.clone());readings.push(r)}},Err(e)=>{receipts.push(json!({"sourceId":s.id,"error":e}));if s.id==id{break}}}
 }
 // Every dependency is checked again after inference. Source correction, deletion,
 // exclusion and semantic revision invalidate both mirror and philosophy results.
 let mut current=vec![];
 for s in &sources {if let Some(fresh)=snapshot(db,&s.id).await?{if fresh!=*s{cache.invalidate(&s.id)}current.push(fresh)}else{cache.invalidate(&s.id)}}
 let Some(a)=readings.iter().find(|r|r.source.id==id) else{return Ok(json!({"status":"ABSTAIN","mirror":[],"philosophy":[],"receipts":receipts,"selfModelWrites":false}))};
 let mut result=core::explore(a,&readings,&current,now,language);result["receipts"]=json!(receipts);Ok(result)
}
#[cfg(test)]
#[path="../../experiments/cognitive-architecture-v2/native_tests.rs"]
mod tests;
