//! Local quality diagnostics, never raw evidence or an authorization authority.
use crate::persistence::{SharedSqlitePool,PersistenceError};
use serde::Deserialize;
use serde_json::{json,Value};
use sqlx::{Connection,Sqlite,Transaction};
use tauri::State;
use std::collections::BTreeSet;
fn fail(s:&str)->PersistenceError { PersistenceError::NotReady(s.into()) }
fn now()->i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 }
pub(crate) fn terminal(s:&str)->bool { matches!(s,"SAVED_ONLY"|"NO_QUESTION"|"NO_RELEVANT_HISTORY"|"NO_USABLE_EVIDENCE"|"NO_CANDIDATE"|"CANDIDATE_READY"|"FAILED_NON_FATAL"|"COMPLETE") }
fn phase(s:&str)->Option<u8> { Some(match s {"SAVED"=>0,"SEMANTIC_PENDING"=>1,"SEMANTIC_DONE"=>2,"CLARIFICATION_REQUIRED"=>3,"RETRIEVAL_PENDING"=>4,"COMPARISON_PENDING"=>5,"REASONING_PENDING"=>6,_ if terminal(s)=>7,_=>return None}) }
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Advance { pub id:String,pub source_id:String,pub expected_revision:Option<i64>,pub state:String,pub snapshot:Option<Value>,pub diagnostic:Option<String>,pub source_refs:Vec<String> }
pub(crate) async fn advance(db:&SharedSqlitePool,mut r:Advance)->Result<Value,PersistenceError> {
 if r.id.len()>128 || r.id.is_empty() || phase(&r.state).is_none() || r.diagnostic.as_ref().is_some_and(|s|s.len()>128) { return Err(fail("Invalid pipeline state")); }
 let mut conn=db.acquire_verified_connection().await?;
 let mut tx=conn.connection().begin_with("BEGIN IMMEDIATE").await?;
 let source:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id=?").bind(&r.source_id).fetch_one(&mut *tx).await?;
 if source!=1 { return Err(fail("Saved source required")); }
 let prior:Option<(i64,String,Option<String>)>=sqlx::query_as("SELECT revision,state,source_id FROM beta_runs WHERE id=?").bind(&r.id).fetch_optional(&mut *tx).await?;
 let revision=match prior {Some((rev,state,source))=>{
  if source.as_deref()!=Some(&r.source_id) || r.expected_revision!=Some(rev) || terminal(&state) || phase(&r.state)<phase(&state) {return Err(fail("Stale/terminal pipeline"));} rev+1
 },None=>{if r.expected_revision.is_some() || r.state!="SAVED" {return Err(fail("Must begin after saved raw"));}0}};
 if r.state=="SAVED" {
  sqlx::query("UPDATE beta_runs SET state='COMPLETE',diagnostic='QUESTION_SUPERSEDED',revision=revision+1 WHERE source_id=? AND id<>? AND state='CLARIFICATION_REQUIRED'").bind(&r.source_id).bind(&r.id).execute(&mut *tx).await?;
 }
 // Transport payloads are for the active session. Keep the saved original,
 // disposition and provenance without copying prompts or HTTP bodies to SQLite.
 if let Some(trace) = r.snapshot.as_mut()
   .and_then(|snapshot| snapshot.pointer_mut("/semantic/trace"))
   .and_then(Value::as_object_mut) {
  for key in ["providerInput", "rawHttpResponse", "originalProviderOutput"] {
   trace.remove(key);
  }
 }
 let payload=r.snapshot.as_ref().map(Value::to_string);
 if payload.as_ref().is_some_and(|s|s.len()>2_000_000) {return Err(fail("Trace limit"));}
 let mut refs:BTreeSet<String>=r.source_refs.into_iter().collect(); refs.insert(r.source_id.clone());
 if refs.len()>32 {return Err(fail("Source scope limit"));}
 // Derive additional references from bounded actual raw/source fields, rather than
 // trusting caller supplied deletion references to cover copied historical payloads.
 fn collect(v:&Value,out:&mut BTreeSet<String>) {match v {Value::Object(m)=>{if let Some(raw)=m.get("raw").or_else(||m.get("source")) {if let Some(id)=raw.get("id").and_then(Value::as_str){out.insert(id.into());}} if let Some(id)=m.get("sourceId").and_then(Value::as_str){out.insert(id.into());}for x in m.values(){collect(x,out)}},Value::Array(a)=>for x in a {collect(x,out)},_=>{}} }
 if let Some(v)=&r.snapshot {collect(v,&mut refs);}
 if r.state=="CANDIDATE_READY" {
  let id=r.snapshot.as_ref().and_then(|s|s.get("durableCandidateId")).and_then(Value::as_str).ok_or_else(||fail("Real durable Candidate required"))?;
  let doc=crate::candidate_review::snapshot(&mut tx).await?.ok_or_else(||fail("Real Candidate workspace required"))?;
  let v=serde_json::to_value(doc).map_err(|_|fail("Candidate identity"))?;
   let nodes=v["nodes"].as_array().ok_or_else(||fail("Candidate graph"))?;
   if !nodes.iter().any(|n|n["id"]==id && n["kind"]=="CANDIDATE" && n["validity"]=="CURRENT") {return Err(fail("No current durable Candidate"));}
   let mut ancestry=BTreeSet::from([id.to_string()]);loop {let prior=ancestry.clone();for n in nodes.iter().filter(|n|prior.contains(n["id"].as_str().unwrap_or(""))){for d in n["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str){ancestry.insert(d.into());}}if prior==ancestry{break;}}
   if !nodes.iter().any(|n|ancestry.contains(n["id"].as_str().unwrap_or(""))&&n["kind"]=="RAW_SOURCE"&&n.pointer("/payload/raw/id")==Some(&json!(r.source_id))){return Err(fail("Candidate must depend on current experience"));}
 }
 for id in &refs {let exists:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id=?").bind(id).fetch_one(&mut *tx).await?;if exists!=1{return Err(fail("Trace references deleted source"));}}
 sqlx::query("INSERT INTO beta_runs(id,source_id,revision,state,created_at,updated_at,snapshot,diagnostic) VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET revision=excluded.revision,state=excluded.state,updated_at=excluded.updated_at,snapshot=excluded.snapshot,diagnostic=excluded.diagnostic")
 .bind(&r.id).bind(&r.source_id).bind(revision).bind(&r.state).bind(now()).bind(now()).bind(payload).bind(&r.diagnostic).execute(&mut *tx).await?;
 for id in refs {sqlx::query("INSERT OR IGNORE INTO beta_run_sources VALUES(?,?)").bind(&r.id).bind(id).execute(&mut *tx).await?;}
 // Diagnostic payloads are bounded, not a permanent second private-history store.
 // Preserve traces explicitly attached to feedback; canonical raw/Candidate stores
 // and content-free job states are never removed by this retention rule.
 sqlx::query("UPDATE beta_runs SET snapshot=NULL WHERE id NOT IN (SELECT id FROM beta_runs ORDER BY updated_at DESC,id DESC LIMIT 200) AND id NOT IN (SELECT run_id FROM beta_feedback WHERE run_id IS NOT NULL) AND state IN ('SAVED_ONLY','NO_QUESTION','NO_RELEVANT_HISTORY','NO_USABLE_EVIDENCE','NO_CANDIDATE','CANDIDATE_READY','FAILED_NON_FATAL','COMPLETE')").execute(&mut *tx).await?;
 tx.commit().await?; Ok(json!({"id":r.id,"revision":revision,"state":r.state,"experienceSaved":true}))
}
pub(crate) async fn link_answer(db:&SharedSqlitePool,run:&str,source:&str)->Result<(),PersistenceError>{
 let mut conn=db.acquire_verified_connection().await?;let mut tx=conn.connection().begin_with("BEGIN IMMEDIATE").await?;
 let linked:Option<String>=sqlx::query_scalar("SELECT source_id FROM beta_clarification_answers WHERE run_id=?").bind(run).fetch_optional(&mut *tx).await?;
 if let Some(id)=linked {if id==source {tx.commit().await?;return Ok(())}return Err(fail("Question already answered"));}
 let parent:Option<String>=sqlx::query_scalar("SELECT source_id FROM beta_runs WHERE id=? AND state='CLARIFICATION_REQUIRED' AND json_extract(snapshot,'$.semantic.intake.action')='CLARIFY' AND json_extract(snapshot,'$.semantic.trace.guard.reason')='ALLOWED'").bind(run).fetch_optional(&mut *tx).await?;
 let parent=parent.ok_or_else(||fail("No current guarded question"))?;
 if parent==source {return Err(fail("Answer must be a new user raw turn"));}
 let invalid:i64=sqlx::query_scalar("SELECT (EXISTS(SELECT 1 FROM history_semantics WHERE source_id=? AND state='STALE') OR EXISTS(SELECT 1 FROM history_corrections WHERE target_id=?) OR EXISTS(SELECT 1 FROM history_documents WHERE source_id=? AND excluded=1))").bind(&parent).bind(&parent).bind(&parent).fetch_one(&mut *tx).await?;
 if invalid!=0{return Err(fail("Question source changed"));}
 sqlx::query("INSERT INTO beta_clarification_answers VALUES(?,?,?)").bind(source).bind(parent).bind(run).execute(&mut *tx).await?;
 sqlx::query("UPDATE beta_runs SET state='COMPLETE',diagnostic='QUESTION_ANSWERED',revision=revision+1,updated_at=? WHERE id=?").bind(now()).bind(run).execute(&mut *tx).await?;
 tx.commit().await?;Ok(())
}
pub(crate) async fn source_provenance(db:&SharedSqlitePool,source:&str,origin:&str,episode:Option<String>)->Result<(),PersistenceError>{
 let mut conn=db.acquire_verified_connection().await?;let mut tx=conn.connection().begin_with("BEGIN IMMEDIATE").await?;
 source_provenance_in_transaction(&mut tx,source,origin,episode).await?;
 tx.commit().await?;Ok(())
}
pub(crate) async fn source_provenance_in_transaction(tx:&mut Transaction<'_,Sqlite>,source:&str,origin:&str,episode:Option<String>)->Result<(),PersistenceError>{
 if !["USER_VOLUNTEERED","UNKNOWN_ORIGIN"].contains(&origin) || episode.as_ref().is_some_and(|s|s.trim().is_empty()||s.len()>128) || origin=="UNKNOWN_ORIGIN"&&episode.is_some(){return Err(fail("Invalid user provenance assertion"));}
 if origin=="USER_VOLUNTEERED" && crate::historical_retrieval::calibration_source(tx,source).await? {return Err(fail("Calibration answer cannot become volunteered evidence"));}
 let source_exists:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns r LEFT JOIN history_documents d ON r.id=d.source_id WHERE r.id=? AND coalesce(d.excluded,0)=0 AND NOT EXISTS(SELECT 1 FROM history_corrections WHERE correction_source_id=r.id) AND NOT EXISTS(SELECT 1 FROM beta_clarification_answers WHERE source_id=r.id)").bind(source).fetch_one(&mut **tx).await?;
 if source_exists!=1{return Err(fail("Corrections/answers/deleted sources cannot become volunteered episodes"));}
 if crate::candidate_review::published_source_ids(tx).await?.contains(source) {return Err(fail("Published provenance requires formal correction"));}
 let prior:Option<(String,Option<String>)>=sqlx::query_as("SELECT origin,episode_id FROM beta_source_provenance WHERE source_id=?").bind(source).fetch_optional(&mut **tx).await?;
 if let Some((old_origin,old_episode))=prior {
  if old_origin==origin && old_episode==episode {return Ok(());}
  if old_origin!="UNKNOWN_ORIGIN" || old_episode.is_some() || origin!="USER_VOLUNTEERED" {return Err(fail("Existing provenance requires formal correction"));}
  sqlx::query("UPDATE beta_source_provenance SET origin=?,episode_id=?,created_at=max(created_at+1,?) WHERE source_id=?")
   .bind(origin).bind(episode).bind(now()).bind(source).execute(&mut **tx).await?;
  return Ok(());
 }
 sqlx::query("INSERT INTO beta_source_provenance VALUES(?,?,?,?)").bind(source).bind(origin).bind(episode).bind(now()).execute(&mut **tx).await?;
 Ok(())
}
pub(crate) async fn check_source_provenance(tx:&mut Transaction<'_,Sqlite>,p:&Value)->Result<(),PersistenceError>{
 let exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_source_provenance'").fetch_one(&mut **tx).await?;if exists==0{return Ok(());}
 let id=p.pointer("/raw/id").and_then(Value::as_str).ok_or_else(||fail("Raw source identity"))?;
 let expected:Option<(String,Option<String>)>=sqlx::query_as("SELECT origin,episode_id FROM beta_source_provenance WHERE source_id=?").bind(id).fetch_optional(&mut **tx).await?;
 if let Some((origin,episode))=expected {if p["origin"]!=origin || p.get("episodeId").and_then(Value::as_str)!=episode.as_deref(){return Err(fail("Source cannot bypass user episode grouping"));}}Ok(())
}
pub(crate) async fn export_to(db:&SharedSqlitePool,path:&std::path::Path,full:bool)->Result<(),PersistenceError>{
 let mut conn=db.acquire_verified_connection().await?;let mut tx=conn.connection().begin().await?;
 let value=if full {export_state(&mut tx).await?}else{snapshot(&mut tx).await?};
 let value=if full {json!({"format":"BETA-v1","mode":"FULL_LOCAL_PRIVATE","privacy":"REVIEW_BEFORE_SHARING","trainingData":false,"diagnostics":value,"candidateReview":crate::candidate_review::snapshot(&mut tx).await?,"selfModelRevision":crate::self_model::snapshot(&mut tx).await?})}else{minimized(value)};
 tx.commit().await?;
 let data=serde_json::to_vec_pretty(&value).map_err(|_|fail("Export serialization"))?;
 use crate::application::database_backup::{TempArtifact,publish_artifact};
 let artifact=TempArtifact::new(path,"json").map_err(|_|fail("Export destination"))?;
 artifact.write_bytes(&data).map_err(|_|fail("Export write"))?;
 publish_artifact(&artifact,path).map_err(|_|fail("Export publication"))?;Ok(())
}
pub(crate) async fn snapshot(tx:&mut Transaction<'_,Sqlite>)->Result<Value,PersistenceError> {snapshot_scope(tx,false).await}
pub(crate) async fn export_state(tx:&mut Transaction<'_,Sqlite>)->Result<Value,PersistenceError> {snapshot_scope(tx,true).await}
async fn snapshot_scope(tx:&mut Transaction<'_,Sqlite>,full:bool)->Result<Value,PersistenceError> {
 let runs:Vec<(String,Option<String>,i64,String,i64,Option<String>,Option<String>)>=sqlx::query_as(if full {"SELECT id,source_id,revision,state,updated_at,snapshot,diagnostic FROM beta_runs ORDER BY updated_at DESC,id"}else{"SELECT id,source_id,revision,state,updated_at,snapshot,diagnostic FROM beta_runs WHERE state='CLARIFICATION_REQUIRED' OR id IN (SELECT id FROM beta_runs ORDER BY updated_at DESC,id LIMIT 200) ORDER BY updated_at DESC,id"}).fetch_all(&mut **tx).await?;
 let feedback:Vec<(String,Option<String>,Option<String>,Option<String>,String,String,String,i64,Option<String>,Option<String>,Option<String>)>=sqlx::query_as(if full {"SELECT id,run_id,candidate_id,revision_id,category,layer,status,created_at,details,effect_event,selected_source_id FROM beta_feedback ORDER BY created_at DESC,id"}else{"SELECT id,run_id,candidate_id,revision_id,category,layer,status,created_at,details,effect_event,selected_source_id FROM beta_feedback ORDER BY created_at DESC,id LIMIT 500"}).fetch_all(&mut **tx).await?;
 let count:i64=sqlx::query_scalar("SELECT count(*) FROM beta_feedback").fetch_one(&mut **tx).await?;
 let layers:Vec<(String,i64)>=sqlx::query_as("SELECT layer,count(*) FROM beta_feedback GROUP BY layer").fetch_all(&mut **tx).await?;
 let categories:Vec<(String,i64)>=sqlx::query_as("SELECT category,count(*) FROM beta_feedback GROUP BY category").fetch_all(&mut **tx).await?;
 let statuses:Vec<(String,i64)>=sqlx::query_as("SELECT status,count(*) FROM beta_feedback GROUP BY status").fetch_all(&mut **tx).await?;
 let provenance:Vec<(String,String,Option<String>,i64)>=sqlx::query_as("SELECT source_id,origin,episode_id,created_at FROM beta_source_provenance ORDER BY source_id").fetch_all(&mut **tx).await?;
 let answers:Vec<(String,Option<String>,String)>=sqlx::query_as("SELECT source_id,parent_source_id,run_id FROM beta_clarification_answers ORDER BY source_id").fetch_all(&mut **tx).await?;
 let denied:Vec<(String,String,String)>=sqlx::query_as("SELECT current_source_id,historical_source_id,feedback_id FROM beta_disputed_relations ORDER BY current_source_id,historical_source_id").fetch_all(&mut **tx).await?;
 Ok(json!({"format":"BETA-v1","authority":"QUALITY_DIAGNOSTIC_NOT_EVIDENCE","trainingData":false,"counts":{"total":count,"layers":layers,"categories":categories,"statuses":statuses},"sourceProvenance":provenance,"clarificationAnswers":answers,"disputedRelations":denied,"runs":runs.into_iter().map(|(id,source,revision,state,at,s,d)|json!({"id":id,"sourceId":source,"revision":revision,"state":state,"updatedAt":at,"snapshot":s.and_then(|s|serde_json::from_str::<Value>(&s).ok()),"diagnostic":d})).collect::<Vec<_>>(),"feedback":feedback.into_iter().map(|(id,run,candidate,revision,c,layer,status,at,details,effect,selected)|json!({"id":id,"runId":run,"candidateId":candidate,"revisionId":revision,"category":c,"suspectedLayer":layer,"resolutionStatus":status,"timestamp":at,"userText":details,"effectEvent":effect,"selectedSourceId":selected,"independentEvidence":false})).collect::<Vec<_>>()}))
}
pub(crate) async fn load(db:&SharedSqlitePool,recover:bool)->Result<Value,PersistenceError> {
 let mut conn=db.acquire_verified_connection().await?;let mut tx=conn.connection().begin_with("BEGIN IMMEDIATE").await?;
 if recover { // A new process never silently regenerates model requests.
  sqlx::query("UPDATE beta_runs SET state='FAILED_NON_FATAL',diagnostic='INTERRUPTED_RETRY_EXPLICITLY',revision=revision+1 WHERE state NOT IN ('SAVED_ONLY','NO_QUESTION','NO_RELEVANT_HISTORY','NO_USABLE_EVIDENCE','NO_CANDIDATE','CANDIDATE_READY','FAILED_NON_FATAL','COMPLETE','CLARIFICATION_REQUIRED')").execute(&mut *tx).await?;
 }
 // Invalidate only questions whose source/interpretation has actually changed.
 sqlx::query("UPDATE beta_runs SET state='COMPLETE',diagnostic='QUESTION_SOURCE_CHANGED',revision=revision+1 WHERE state='CLARIFICATION_REQUIRED' AND (EXISTS(SELECT 1 FROM history_semantics s WHERE s.source_id=beta_runs.source_id AND s.state='STALE') OR EXISTS(SELECT 1 FROM history_corrections c WHERE c.target_id=beta_runs.source_id) OR EXISTS(SELECT 1 FROM history_documents d WHERE d.source_id=beta_runs.source_id AND d.excluded=1))").execute(&mut *tx).await?;
 let value=snapshot(&mut tx).await?;tx.commit().await?;Ok(value)
}
pub(crate) fn category_layer(c:&str)->Option<&'static str> {Some(match c {"NOT_MY_MEANING"=>"UNKNOWN","IRRELEVANT_HISTORY"=>"RETRIEVAL","RETRIEVAL_MISS"=>"RETRIEVAL","SOURCES_DIFFER"=>"COMPARISON","GUESSED_REASON"=>"UNKNOWN","LEADING_QUESTION"=>"CLARIFICATION_GUARD","SCOPE_TOO_BROAD"=>"CANDIDATE","UNNECESSARY_ANALYSIS"=>"REASONING","OTHER"=>"UNKNOWN",_=>return None})}
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Feedback {pub id:String,pub run_id:Option<String>,pub candidate_id:Option<String>,pub revision_id:Option<String>,pub category:String,pub details:Option<String>,pub effect_event:Option<String>,pub selected_source_id:Option<String>,#[serde(default)] pub deny_relation:bool}
pub(crate) async fn feedback(db:&SharedSqlitePool,r:Feedback)->Result<Value,PersistenceError> {
 let layer=category_layer(&r.category).ok_or_else(||fail("Unknown complaint"))?;
 if r.id.is_empty() || r.id.len()>128 || r.details.as_ref().is_some_and(|s|s.len()>8192) {return Err(fail("Feedback limit"));}
 let mut conn=db.acquire_verified_connection().await?;let mut tx=conn.connection().begin_with("BEGIN IMMEDIATE").await?;
 let mut refs=BTreeSet::new();
 let mut authored_refs=BTreeSet::new();
 if let Some(event)=&r.effect_event {if let Some(source)=event.strip_prefix("source-correction:") {
  let target:Option<String>=sqlx::query_scalar("SELECT h.target_id FROM history_corrections h JOIN beta_runs b ON h.target_id=b.source_id WHERE h.correction_source_id=? AND b.id=?").bind(source).bind(&r.run_id).fetch_optional(&mut *tx).await?;
  if target.is_none(){return Err(fail("Unverified raw correction"));}refs.insert(source.into());
 }else if r.candidate_id.is_none(){return Err(fail("Correction must have a verified target event"));}}
 if let Some(run)=&r.run_id {let found:i64=sqlx::query_scalar("SELECT count(*) FROM beta_runs WHERE id=? AND snapshot IS NOT NULL").bind(run).fetch_one(&mut *tx).await?;if found!=1{return Err(fail("Unavailable trace"));}let ids:Vec<String>=sqlx::query_scalar("SELECT source_id FROM beta_run_sources WHERE run_id=?").bind(run).fetch_all(&mut *tx).await?;refs.extend(ids);}
 if let Some(candidate)=&r.candidate_id {
  let doc=crate::candidate_review::snapshot(&mut tx).await?.ok_or_else(||fail("No Candidate"))?;
  let value=serde_json::to_value(doc).map_err(|_|fail("Candidate trace"))?;
  let nodes=value["nodes"].as_array().ok_or_else(||fail("Candidate nodes"))?;
  let n=nodes.iter().find(|n|n["id"]==*candidate).ok_or_else(||fail("No Candidate"))?;
  let mut ids=BTreeSet::from([candidate.clone()]);loop {let prior=ids.clone();for node in nodes.iter().filter(|n|prior.contains(n["id"].as_str().unwrap_or(""))) {for id in node["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str) {ids.insert(id.into());}}if prior==ids {break;}}
  for node in nodes.iter().filter(|n|ids.contains(n["id"].as_str().unwrap_or(""))) {if node["kind"]=="RAW_SOURCE" {if let Some(id)=node.pointer("/payload/raw/id").and_then(Value::as_str){refs.insert(id.into());}}}
  if n["kind"]!="CANDIDATE" || refs.is_empty() {return Err(fail("Candidate source unavailable"));}
  if let Some(event)=&r.effect_event {if !value["reviews"].as_array().into_iter().flatten().any(|v|v["eventId"]==*event && (v["targetId"]==*candidate || v["affectedNodes"].as_array().into_iter().flatten().any(|v|v==candidate))) {return Err(fail("Unverified correction effect"));}}
 }
 if let Some(revision)=&r.revision_id {
  let doc=crate::self_model::snapshot(&mut tx).await?.ok_or_else(||fail("Revision unavailable"))?;
  let v=serde_json::to_value(doc).map_err(|_|fail("Revision trace"))?;
  let p=v["proposals"].as_array().into_iter().flatten().find(|p|p["id"]==*revision).ok_or_else(||fail("Revision unavailable"))?;
  for e in p["evidence"].as_array().into_iter().flatten(){if let Some(id)=e["sourceId"].as_str(){refs.insert(id.into());}}
  // Edited authorization creates a separate user-authored source on the resulting
  // entry, not on the original proposal. Preserve that deletion dependency too.
  let edited=v["authorizations"].as_array().into_iter().flatten().filter(|a|a["proposalId"]==*revision).filter_map(|a|a["authoredSourceId"].as_str());
  for id in p["authoredSourceRefs"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(edited){if v["authoredSources"].as_array().into_iter().flatten().any(|s|s["id"]==id && !s["text"].is_null()){authored_refs.insert(id.to_string());}}
 }
 if let Some(id)=&r.selected_source_id {refs.insert(id.clone());}
 if refs.is_empty()&&authored_refs.is_empty(){return Err(fail("Feedback must reference a live local object"));}
 for id in &refs {let found:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id=?").bind(id).fetch_one(&mut *tx).await?;if found!=1{return Err(fail("Deleted feedback source"));}}
 sqlx::query("INSERT INTO beta_feedback VALUES(?,?,?,?,?,?,?,?,?,?,?)").bind(&r.id).bind(&r.run_id).bind(&r.candidate_id).bind(&r.revision_id).bind(&r.category).bind(layer).bind(if r.effect_event.is_some(){"CORRECTION_LINKED"}else{"UNRESOLVED"}).bind(now()).bind(&r.details).bind(&r.effect_event).bind(&r.selected_source_id).execute(&mut *tx).await?;
 for id in refs {sqlx::query("INSERT INTO beta_feedback_sources VALUES(?,?)").bind(&r.id).bind(id).execute(&mut *tx).await?;}
 for id in authored_refs {sqlx::query("INSERT INTO beta_feedback_authored_sources VALUES(?,?)").bind(&r.id).bind(id).execute(&mut *tx).await?;}
 if r.deny_relation {
  if !["IRRELEVANT_HISTORY","SOURCES_DIFFER"].contains(&r.category.as_str()) {return Err(fail("Explicit comparison denial required"));}
  let run=r.run_id.as_ref().ok_or_else(||fail("Comparison trace required"))?;
  let selected=r.selected_source_id.as_ref().ok_or_else(||fail("Compared historical source required"))?;
  let current:Option<String>=sqlx::query_scalar("SELECT b.source_id FROM beta_runs b JOIN beta_run_sources s ON b.id=s.run_id WHERE b.id=? AND s.source_id=? AND b.source_id<>s.source_id").bind(run).bind(selected).fetch_optional(&mut *tx).await?;
  let current=current.ok_or_else(||fail("Not a compared source"))?;
  sqlx::query("INSERT OR IGNORE INTO beta_disputed_relations VALUES(?,?,?)").bind(current).bind(selected).bind(&r.id).execute(&mut *tx).await?;
  sqlx::query("UPDATE beta_runs SET state='FAILED_NON_FATAL',diagnostic='COMPARISON_REVIEW_REQUIRED',revision=revision+1 WHERE id=?").bind(run).execute(&mut *tx).await?;
 }
 if r.effect_event.as_ref().is_some_and(|s|s.starts_with("source-correction:")) {sqlx::query("UPDATE beta_runs SET state='FAILED_NON_FATAL',diagnostic='SOURCE_CORRECTED',revision=revision+1 WHERE id=?").bind(&r.run_id).execute(&mut *tx).await?;}
 // Invalidate only questions whose source/interpretation has actually changed.
 sqlx::query("UPDATE beta_runs SET state='COMPLETE',diagnostic='QUESTION_SOURCE_CHANGED',revision=revision+1 WHERE state='CLARIFICATION_REQUIRED' AND (EXISTS(SELECT 1 FROM history_semantics s WHERE s.source_id=beta_runs.source_id AND s.state='STALE') OR EXISTS(SELECT 1 FROM history_corrections c WHERE c.target_id=beta_runs.source_id) OR EXISTS(SELECT 1 FROM history_documents d WHERE d.source_id=beta_runs.source_id AND d.excluded=1))").execute(&mut *tx).await?;
 let value=snapshot(&mut tx).await?;tx.commit().await?;Ok(value)
}
pub(crate) async fn set_enabled(db:&SharedSqlitePool,enabled:Option<bool>)->Result<bool,PersistenceError> {let mut conn=db.acquire_verified_connection().await?;if let Some(value)=enabled {sqlx::query("UPDATE app_metadata SET value=? WHERE key='automatic_understanding'").bind(if value{"true"}else{"false"}).execute(&mut **conn.connection()).await?;}let s:String=sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='automatic_understanding'").fetch_one(&mut **conn.connection()).await?;Ok(s=="true")}
pub(crate) fn minimized(v:Value)->Value {let runs=v["runs"].as_array().into_iter().flatten().map(|r|json!({"id":r["id"],"state":r["state"],"updatedAt":r["updatedAt"],"diagnostic":r["diagnostic"]})).collect::<Vec<_>>();let feedback=v["feedback"].as_array().into_iter().flatten().map(|f|json!({"id":f["id"],"category":f["category"],"suspectedLayer":f["suspectedLayer"],"resolutionStatus":f["resolutionStatus"],"timestamp":f["timestamp"]})).collect::<Vec<_>>();json!({"format":"BETA-v1","mode":"MINIMIZED","privacy":"REVIEW_BEFORE_SHARING","anonymizationGuaranteed":false,"trainingData":false,"runs":runs,"feedback":feedback})}
#[tauri::command] pub(crate) async fn load_beta_workspace(database:State<'_,SharedSqlitePool>)->Result<Value,String>{load(&database,false).await.map_err(|_|"betaStorageUnavailable".into())}
#[tauri::command] pub(crate) async fn recover_beta_pipeline(database:State<'_,SharedSqlitePool>)->Result<Value,String>{load(&database,true).await.map_err(|_|"betaRecoveryUnavailable".into())}
#[tauri::command] pub(crate) async fn advance_beta_pipeline(database:State<'_,SharedSqlitePool>,request:Advance)->Result<Value,String>{advance(&database,request).await.map_err(|_|"betaStateConflict".into())}
#[tauri::command] pub(crate) async fn save_beta_feedback(database:State<'_,SharedSqlitePool>,request:Feedback)->Result<Value,String>{feedback(&database,request).await.map_err(|_|"betaFeedbackUnavailable".into())}
#[tauri::command] pub(crate) async fn automatic_understanding(database:State<'_,SharedSqlitePool>,enabled:Option<bool>)->Result<bool,String>{set_enabled(&database,enabled).await.map_err(|_|"betaSettingUnavailable".into())}
#[tauri::command] pub(crate) async fn link_beta_clarification_answer(database:State<'_,SharedSqlitePool>,run_id:String,source_id:String)->Result<(),String>{link_answer(&database,&run_id,&source_id).await.map_err(|_|"answerLinkUnavailableRawSaved".into())}
#[tauri::command] pub(crate) async fn review_beta_source_provenance(database:State<'_,SharedSqlitePool>,source_id:String,origin:String,episode_id:Option<String>)->Result<(),String>{source_provenance(&database,&source_id,&origin,episode_id).await.map_err(|_|"sourceProvenanceUnavailable".into())}
#[tauri::command] pub(crate) async fn resolve_beta_feedback(database:State<'_,SharedSqlitePool>,feedback_id:String,resolved:bool)->Result<(),String>{let mut c=database.acquire_verified_connection().await.map_err(|_|"betaStorageUnavailable")?;let changed=sqlx::query("UPDATE beta_feedback SET status=? WHERE id=? AND status<>'SOURCE_DELETED'").bind(if resolved{"RESOLVED"}else{"UNRESOLVED"}).bind(feedback_id).execute(&mut **c.connection()).await.map_err(|_|"betaFeedbackUnavailable")?;if changed.rows_affected()!=1{return Err("betaFeedbackUnavailable".into());}Ok(())}
pub(crate) async fn classify(db:&SharedSqlitePool,id:&str,layer:&str)->Result<(),PersistenceError>{
 if !["CAPTURE","SEMANTIC_PROVIDER","CLARIFICATION_GUARD","RETRIEVAL","COMPARISON","EVIDENCE","REASONING","CANDIDATE","SELF_MODEL_REVISION","PRESENTATION","UNKNOWN"].contains(&layer){return Err(fail("Not a diagnostic layer"));}
 let mut c=db.acquire_verified_connection().await?;
 let changed=sqlx::query("UPDATE beta_feedback SET layer=? WHERE id=? AND status<>'SOURCE_DELETED'").bind(layer).bind(id).execute(&mut **c.connection()).await?;
 if changed.rows_affected()!=1{return Err(fail("Feedback unavailable"));}Ok(())
}
#[tauri::command]pub(crate) async fn classify_beta_feedback(database:State<'_,SharedSqlitePool>,feedback_id:String,layer:String)->Result<(),String>{classify(&database,&feedback_id,&layer).await.map_err(|_|"betaFeedbackUnavailable".into())}
#[tauri::command] pub(crate) async fn export_beta_feedback(app:tauri::AppHandle,database:State<'_,SharedSqlitePool>,full:bool)->Result<&'static str,String>{
 let Some(path)=crate::commands::choose_save_destination(app,"beta-feedback","json").await.map_err(|_|"exportDestinationUnavailable")? else{return Ok("cancelled")};
 export_to(&database,&path,full).await.map_err(|_|"betaExportUnavailable")?;Ok("completed")
}
pub(crate) async fn purge_authored_feedback(tx:&mut Transaction<'_,Sqlite>,id:&str)->Result<(),PersistenceError>{let exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_feedback_authored_sources'").fetch_one(&mut **tx).await?;if exists>0{sqlx::query("UPDATE beta_feedback SET details=NULL,status='SOURCE_DELETED' WHERE id IN (SELECT feedback_id FROM beta_feedback_authored_sources WHERE authored_source_id=?)").bind(id).execute(&mut **tx).await?;}Ok(())}
#[cfg(test)]
#[path="beta_loop_tests.rs"]
mod tests;

/// Parent/question are context, not new evidence or a source-span replacement.
pub(crate) async fn answer_context(db:&SharedSqlitePool,source:&str)->Result<Option<Value>,PersistenceError>{
 let mut c=db.acquire_verified_connection().await?;
 let row:Option<(String,String,String)>=sqlx::query_as("SELECT p.id,p.text,json_extract(b.snapshot,'$.semantic.intake.question') FROM beta_clarification_answers a JOIN raw_user_turns p ON p.id=a.parent_source_id JOIN beta_runs b ON b.id=a.run_id WHERE a.source_id=? AND NOT EXISTS(SELECT 1 FROM history_semantics s WHERE s.source_id=p.id AND s.state='STALE') AND NOT EXISTS(SELECT 1 FROM history_corrections h WHERE h.target_id=p.id) AND NOT EXISTS(SELECT 1 FROM history_documents d WHERE d.source_id=p.id AND d.excluded=1)").bind(source).fetch_optional(&mut **c.connection()).await?;
 let linked:i64=sqlx::query_scalar("SELECT count(*) FROM beta_clarification_answers WHERE source_id=?").bind(source).fetch_one(&mut **c.connection()).await?;
 if linked>0 && row.is_none(){return Err(fail("Clarification context unavailable; explicit re-review required"));}
 Ok(row.map(|(id,text,question)|json!({"parentSourceId":id,"originalExpression":text,"question":question,"role":"USER_CLARIFICATION_CONTEXT_NOT_INDEPENDENT_EVIDENCE","constraint":"Interpret only the new answer. Quote only its own words. Do not infer agreement, independent evidence or long-term authorization."})))
}
