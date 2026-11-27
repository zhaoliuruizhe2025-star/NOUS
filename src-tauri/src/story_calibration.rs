use serde::{Deserialize, Serialize};
use sqlx::{Connection, Row};
use tauri::State;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::persistence::SharedSqlitePool;

const KEYS: [&str;4] = ["decision","uncertainty","belief","misunderstood"];
#[derive(Debug,Serialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct StoryError { code: &'static str }
fn err(code:&'static str)->StoryError { StoryError{code} }
fn time()->Result<i64,StoryError>{SystemTime::now().duration_since(UNIX_EPOCH).ok().and_then(|d|i64::try_from(d.as_millis()).ok()).ok_or(err("clockUnavailable"))}
fn index(key:&str)->Result<i64,StoryError>{KEYS.iter().position(|k|*k==key).map(|n|n as i64).ok_or(err("invalidQuestion"))}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct StoryAnswer { question_key:String, source_id:String, text:String, revision:i64, supersedes_source_id:Option<String> }
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct StoryWorkspace { onboarding_version:i64, status:String, current_question:i64, revision:i64, answers:Vec<StoryAnswer>, source_ids:Vec<String>, summary_authority:&'static str, independent_evidence:bool, offer_only:bool }
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Save { question_key:String, source_id:String, text:String }
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Advance { question_key:String, outcome:String }
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Finish { outcome:String }
#[derive(Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Delete { question_key:String }

async fn load(db:&SharedSqlitePool)->Result<StoryWorkspace,StoryError>{
 let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;
 let row=sqlx::query("SELECT status,current_question,revision FROM story_calibration_workspace WHERE id=1").fetch_one(&mut **c.connection()).await.map_err(|_|err("loadFailed"))?;
 let answers=sqlx::query("SELECT v.question_key,v.source_id,r.text,v.revision,p.source_id AS supersedes_source_id FROM story_calibration_versions v JOIN raw_user_turns r ON r.id=v.source_id LEFT JOIN story_calibration_versions p ON p.id=v.supersedes_id WHERE v.state='CURRENT' ORDER BY CASE v.question_key WHEN 'decision' THEN 0 WHEN 'uncertainty' THEN 1 WHEN 'belief' THEN 2 ELSE 3 END")
 .fetch_all(&mut **c.connection()).await.map_err(|_|err("loadFailed"))?.into_iter().map(|r|StoryAnswer{question_key:r.get("question_key"),source_id:r.get("source_id"),text:r.get("text"),revision:r.get("revision"),supersedes_source_id:r.get("supersedes_source_id")}).collect();
 let source_ids=sqlx::query_scalar("SELECT source_id FROM story_calibration_versions ORDER BY question_key,revision").fetch_all(&mut **c.connection()).await.map_err(|_|err("loadFailed"))?;
 let prior_user:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns r WHERE NOT EXISTS(SELECT 1 FROM story_calibration_versions v WHERE v.source_id=r.id)").fetch_one(&mut **c.connection()).await.map_err(|_|err("loadFailed"))?;
 let offer_only=row.get::<String,_>("status")=="PENDING" && row.get::<i64,_>("revision")==0 && prior_user>0;
 Ok(StoryWorkspace{onboarding_version:3,status:row.get("status"),current_question:row.get("current_question"),revision:row.get("revision"),answers,source_ids,summary_authority:"EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY",independent_evidence:false,offer_only})
}
#[tauri::command]
pub(crate) async fn load_story_calibration(db:State<'_,SharedSqlitePool>)->Result<StoryWorkspace,StoryError>{load(db.inner()).await}
#[tauri::command]
pub(crate) async fn begin_story_calibration(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    db:State<'_,SharedSqlitePool>,
) -> Result<StoryWorkspace,StoryError> {
    authority
        .with_source_write(window.label(), data_session.as_deref(), async {
            let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;
            sqlx::query("UPDATE story_calibration_workspace SET status='PENDING',current_question=0,revision=revision+1,updated_at_ms=? WHERE id=1 AND status='SKIPPED'").bind(time()?).execute(&mut **c.connection()).await.map_err(|_|err("saveFailed"))?;
            drop(c);load(db.inner()).await
        })
        .await.map_err(|code| err(code))?
}
#[tauri::command]
pub(crate) async fn save_story_answer(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    db:State<'_,SharedSqlitePool>,
    request:Save,
) -> Result<StoryWorkspace,StoryError> {
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            save_answer(db.inner(),request),
        )
        .await.map_err(|code| err(code))?
}
async fn save_answer(db:&SharedSqlitePool,request:Save)->Result<StoryWorkspace,StoryError>{
 let idx=index(&request.question_key)?; if request.text.trim().is_empty()||request.source_id.trim().is_empty(){return Err(err("invalidAnswer"))}
 let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;
 let mut tx=(**c.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_|err("saveFailed"))?;
 let row=sqlx::query("SELECT status,current_question FROM story_calibration_workspace WHERE id=1").fetch_one(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 let status:String=row.get("status");let current:i64=row.get("current_question");
 if status=="IN_PROGRESS"||status=="PENDING" {if current!=idx{return Err(err("staleQuestion"))}}
 let now=time()?;
 let subjects:Vec<(String,)>=sqlx::query_as("SELECT id FROM self_subjects ORDER BY created_at_ms,id LIMIT 2").fetch_all(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 let subject=match subjects.as_slice(){[]=>{sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('self','Self',?)").bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;"self".to_owned()},[(id,)]=>id.clone(),_=>return Err(err("subjectInvariant"))};
 sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,?,?,?)").bind(&request.source_id).bind(subject).bind(&request.text).bind(now).execute(&mut *tx).await.map_err(|_|err("answerConflict"))?;
 let prior:Option<(String,i64,String)>=sqlx::query_as("SELECT id,revision,source_id FROM story_calibration_versions WHERE question_key=? AND state='CURRENT'").bind(&request.question_key).fetch_optional(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 if let Some((id,_,source))=&prior{
  sqlx::query("UPDATE story_calibration_versions SET state='SUPERSEDED' WHERE id=?").bind(id).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
  crate::historical_retrieval::correct_in_transaction(&mut tx,source,&request.source_id,false).await.map_err(|_|err("saveFailed"))?;
 }
 let revision=prior.as_ref().map_or(1,|(_,v,_)|v+1);
 sqlx::query("INSERT INTO story_calibration_versions(id,question_key,source_id,revision,supersedes_id,state,origin,created_at_ms) VALUES(?,?,?,?,?,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',?)")
 .bind(format!("story:{}:{}",request.question_key,revision)).bind(&request.question_key).bind(&request.source_id).bind(revision).bind(prior.as_ref().map(|(id,_,_)|id)).bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 sqlx::query("INSERT INTO story_calibration_progress(question_key,outcome,updated_at_ms) VALUES(?,'ANSWERED',?) ON CONFLICT(question_key) DO UPDATE SET outcome='ANSWERED',updated_at_ms=excluded.updated_at_ms").bind(&request.question_key).bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 let next=if status=="PENDING"||status=="IN_PROGRESS"{idx+1}else{current};let next_status=if next>=4{"COMPLETED"}else if status=="PENDING"||status=="IN_PROGRESS"{"IN_PROGRESS"}else{status.as_str()};
 sqlx::query("UPDATE story_calibration_workspace SET status=?,current_question=?,revision=revision+1,updated_at_ms=? WHERE id=1").bind(next_status).bind(next).bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 tx.commit().await.map_err(|_|err("saveFailed"))?;drop(c);load(db).await
}
#[tauri::command]
pub(crate) async fn advance_story_question(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    db:State<'_,SharedSqlitePool>,
    request:Advance,
) -> Result<StoryWorkspace,StoryError> {
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            advance_question(db.inner(),request),
        )
        .await.map_err(|code| err(code))?
}
async fn advance_question(db:&SharedSqlitePool,request:Advance)->Result<StoryWorkspace,StoryError>{
 let idx=index(&request.question_key)?;if request.outcome!="SKIPPED"&&request.outcome!="UNKNOWN"{return Err(err("invalidOutcome"))}
 let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;let mut tx=(**c.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_|err("saveFailed"))?;
 let current:Option<i64>=sqlx::query_scalar("SELECT current_question FROM story_calibration_workspace WHERE id=1 AND status IN ('PENDING','IN_PROGRESS')").fetch_optional(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 if current!=Some(idx){return Err(err("staleQuestion"))}
 let now=time()?;sqlx::query("INSERT INTO story_calibration_progress(question_key,outcome,updated_at_ms) VALUES(?,?,?) ON CONFLICT(question_key) DO UPDATE SET outcome=excluded.outcome,updated_at_ms=excluded.updated_at_ms").bind(&request.question_key).bind(&request.outcome).bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 sqlx::query("UPDATE story_calibration_workspace SET status=?,current_question=?,revision=revision+1,updated_at_ms=? WHERE id=1").bind(if idx==3{"COMPLETED"}else{"IN_PROGRESS"}).bind(idx+1).bind(now).execute(&mut *tx).await.map_err(|_|err("saveFailed"))?;
 tx.commit().await.map_err(|_|err("saveFailed"))?;drop(c);load(db).await
}
#[tauri::command]
pub(crate) async fn finish_story_calibration(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    db:State<'_,SharedSqlitePool>,
    request:Finish,
) -> Result<StoryWorkspace,StoryError> {
    authority
        .with_source_write(window.label(), data_session.as_deref(), async {
            if request.outcome!="SKIPPED"&&request.outcome!="COMPLETED"{return Err(err("invalidOutcome"))}
            let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;
            let n=sqlx::query("UPDATE story_calibration_workspace SET status=?,current_question=4,revision=revision+1,updated_at_ms=? WHERE id=1 AND (?='SKIPPED' OR current_question=4)").bind(&request.outcome).bind(time()?).bind(&request.outcome).execute(&mut **c.connection()).await.map_err(|_|err("saveFailed"))?.rows_affected();
            if n!=1{return Err(err("incompleteCalibration"))}drop(c);load(db.inner()).await
        })
        .await.map_err(|code| err(code))?
}
#[tauri::command]
pub(crate) async fn delete_story_answer(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    db:State<'_,SharedSqlitePool>,
    request:Delete,
) -> Result<StoryWorkspace,StoryError> {
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            delete_answer(db.inner(),request),
        )
        .await.map_err(|code| err(code))?
}
async fn delete_answer(db:&SharedSqlitePool,request:Delete)->Result<StoryWorkspace,StoryError>{
 index(&request.question_key)?;let mut c=db.acquire_verified_connection().await.map_err(|_|err("storageUnavailable"))?;let mut tx=(**c.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_|err("deleteFailed"))?;
 let sources:Vec<(String,)>=sqlx::query_as("SELECT source_id FROM story_calibration_versions WHERE question_key=?").bind(&request.question_key).fetch_all(&mut *tx).await.map_err(|_|err("deleteFailed"))?;
 sqlx::query("DELETE FROM story_calibration_versions WHERE question_key=?").bind(&request.question_key).execute(&mut *tx).await.map_err(|_|err("deleteFailed"))?;
 for (source,) in sources{crate::persistence::delete_raw_user_turn_in_transaction(&mut tx,&source).await.map_err(|_|err("deleteFailed"))?;}
 sqlx::query("DELETE FROM story_calibration_progress WHERE question_key=?").bind(&request.question_key).execute(&mut *tx).await.map_err(|_|err("deleteFailed"))?;
 sqlx::query("UPDATE story_calibration_workspace SET revision=revision+1,updated_at_ms=? WHERE id=1").bind(time()?).execute(&mut *tx).await.map_err(|_|err("deleteFailed"))?;
 tx.commit().await.map_err(|_|err("deleteFailed"))?;drop(c);load(db).await
}

#[cfg(test)]
mod tests{
 use super::*;
 use sqlx::sqlite::SqlitePoolOptions;
 const MIGRATIONS:[&str;13]=[
  include_str!("../migrations/0001_initialize.sql"),include_str!("../migrations/0002_create_self_model.sql"),
  include_str!("../migrations/0003_create_lived_experience_records.sql"),include_str!("../migrations/0004_create_evidence_links.sql"),
  include_str!("../migrations/0005_create_structured_corrections.sql"),include_str!("../migrations/0006_create_raw_user_turns.sql"),
  include_str!("../migrations/0007_create_structured_source_provenance.sql"),include_str!("../migrations/0008_candidate_review_workspace.sql"),
  include_str!("../migrations/0009_self_model_revision_workspace.sql"),include_str!("../migrations/0010_local_historical_retrieval.sql"),
  include_str!("../migrations/0011_beta_cognitive_loop.sql"),include_str!("../migrations/0012_first_time_calibration.sql"),
  include_str!("../migrations/0013_story_calibration.sql")];
 #[test]
 fn existing_beta_answers_survive_and_new_story_sources_are_separate(){
  tauri::async_runtime::block_on(async{
   let pool=SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
   sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await.unwrap();
   for sql in MIGRATIONS.iter().take(12){sqlx::raw_sql(sql).execute(&pool).await.unwrap();}
   sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('self','Self',1)").execute(&pool).await.unwrap();
   sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES('old','self','private old answer',2)").execute(&pool).await.unwrap();
   sqlx::query("INSERT INTO onboarding_context_versions(id,question_key,source_id,revision,state,origin,created_at_ms) VALUES('old-version','attention','old',1,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',2)").execute(&pool).await.unwrap();
   sqlx::query("INSERT INTO beta_runs(id,source_id,revision,state,created_at,updated_at,snapshot) VALUES('run','old',0,'SAVED_ONLY',2,2,'{\"source\":\"old\"}')").execute(&pool).await.unwrap();
   sqlx::query("INSERT INTO beta_feedback(id,run_id,category,layer,status,created_at,details) VALUES('feedback','run','OTHER','UNKNOWN','OPEN',3,'owner note')").execute(&pool).await.unwrap();
   sqlx::query("UPDATE onboarding_workspace SET status='SKIPPED',current_question=4 WHERE id=1").execute(&pool).await.unwrap();
   let candidate_before:String=sqlx::query_scalar("SELECT document FROM candidate_review_workspace WHERE id=1").fetch_one(&pool).await.unwrap();
   let self_before:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace WHERE id=1").fetch_one(&pool).await.unwrap();
   sqlx::raw_sql(MIGRATIONS[12]).execute(&pool).await.unwrap();
   let db=SharedSqlitePool::from_test_pool(pool.clone());
   assert_eq!(load(&db).await.unwrap().status,"SKIPPED");
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='old'").fetch_one(&pool).await.unwrap(),"private old answer");
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM onboarding_context_versions").fetch_one(&pool).await.unwrap(),1);
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT details FROM beta_feedback WHERE id='feedback'").fetch_one(&pool).await.unwrap(),"owner note");
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT snapshot FROM beta_runs WHERE id='run'").fetch_one(&pool).await.unwrap(),"{\"source\":\"old\"}");
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT document FROM candidate_review_workspace WHERE id=1").fetch_one(&pool).await.unwrap(),candidate_before);
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT document FROM self_model_revision_workspace WHERE id=1").fetch_one(&pool).await.unwrap(),self_before);
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(&pool).await.unwrap(),"13");
  });
 }

 #[test]
 fn four_stories_revise_and_delete_using_canonical_source_invalidation(){
  tauri::async_runtime::block_on(async {
   let pool=SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
   sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await.unwrap();
   for sql in MIGRATIONS{sqlx::raw_sql(sql).execute(&pool).await.unwrap();}
   let db=SharedSqlitePool::from_test_pool(pool.clone());
   assert!(!load(&db).await.unwrap().offer_only);
   for key in KEYS {
    let saved=save_answer(&db,Save{question_key:key.into(),source_id:key.into(),text:format!("synthetic {key} story")}).await.unwrap();
    assert!(!saved.independent_evidence);
   }
   assert_eq!(load(&db).await.unwrap().status,"COMPLETED");
   assert_eq!(load(&db).await.unwrap().answers.len(),4);
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM evidence_links").fetch_one(&pool).await.unwrap(),0);
   let revised=save_answer(&db,Save{question_key:"decision".into(),source_id:"new-decision".into(),text:"corrected synthetic story".into()}).await.unwrap();
   assert_eq!(revised.answers[0].revision,2);
   assert_eq!(revised.answers[0].supersedes_source_id.as_deref(),Some("decision"));
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT excluded FROM history_documents WHERE source_id='decision'").fetch_one(&pool).await.unwrap(),1);
   assert_eq!(sqlx::query_scalar::<_,String>("SELECT correction_source_id FROM history_corrections WHERE target_id='decision'").fetch_one(&pool).await.unwrap(),"new-decision");
   let deleted=delete_answer(&db,Delete{question_key:"decision".into()}).await.unwrap();
   assert_eq!(deleted.answers.len(),3);
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM raw_user_turns WHERE id IN ('decision','new-decision')").fetch_one(&pool).await.unwrap(),0);
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_corrections").fetch_one(&pool).await.unwrap(),0);
   assert_eq!(deleted.status,"COMPLETED");
  });
 }
 #[test]
 fn skip_unknown_are_not_answers_and_old_experiences_offer_optional_calibration(){
  tauri::async_runtime::block_on(async {
   let pool=SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
   sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await.unwrap();
   for sql in MIGRATIONS{sqlx::raw_sql(sql).execute(&pool).await.unwrap();}
   let db=SharedSqlitePool::from_test_pool(pool.clone());
   sqlx::raw_sql("INSERT INTO self_subjects VALUES('self','Self',1); INSERT INTO raw_user_turns VALUES('existing','self','existing synthetic experience',1);").execute(&pool).await.unwrap();
   assert!(load(&db).await.unwrap().offer_only);
   for (i,key) in KEYS.iter().enumerate(){
    advance_question(&db,Advance{question_key:(*key).into(),outcome:if i%2==0{"SKIPPED"}else{"UNKNOWN"}.into()}).await.unwrap();
   }
   let state=load(&db).await.unwrap();assert!(state.answers.is_empty());assert_eq!(state.status,"COMPLETED");assert!(!state.offer_only);
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM raw_user_turns").fetch_one(&pool).await.unwrap(),1);
   assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM story_calibration_progress WHERE outcome='UNKNOWN'").fetch_one(&pool).await.unwrap(),2);
  });
 }
}
