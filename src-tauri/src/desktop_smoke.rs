//! Compile-gated Task030 disposable desktop host. No default SQL plugin, no private DB.
//! Real production UI/commands/provider; only OS file-picker returns are fixture-bound.
use crate::{persistence::SharedSqlitePool, semantic_provider::LocalSemanticProvider};
use serde_json::{json, Value};
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool, Row};
use std::{error::Error, fs, path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};
use tauri::{Manager, State};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub(crate) struct BoundSmoke { directory:PathBuf, selections:AtomicUsize }
fn valid_id(id:&str)->bool { id.starts_with("desktop-smoke-") && id.len()<80 && id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-') }
fn resolve()->Result<BoundSmoke>{
 let id=std::env::args().nth(1).ok_or("explicit disposable run ID required")?;
 if !valid_id(&id){return Err("invalid disposable run ID".into());}
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().ok_or("workspace")?.canonicalize()?;
 let requested=root.join("experiments/task030").join(&id);
 // Reject junctions/symlinks in every child path; never redirect a test DB outside workspace.
 let mut cursor=requested.as_path();while cursor!=root {let m=fs::symlink_metadata(cursor)?;if m.file_type().is_symlink() {return Err("linked disposable directory rejected".into());}cursor=cursor.parent().ok_or("scope")?;}
 let directory=requested.canonicalize()?;if !directory.starts_with(root.join("experiments/task030")){return Err("scope".into());}
 let binding:Value=serde_json::from_slice(&fs::read(directory.join("binding.json"))?)?;
 if binding["syntheticOnly"]!=true||binding["runId"]!=id||binding["defaultPersistenceAllowed"]!=false{return Err("disposable authorization binding required".into());}
 if directory.join("nous-smoke.db").exists(){return Err("fresh disposable DB required; no implicit reuse".into());}
 Ok(BoundSmoke{directory,selections:AtomicUsize::new(0)})
}
impl BoundSmoke {
 pub(crate) fn selected_assets(&self)->std::result::Result<(PathBuf,PathBuf),String>{
  let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
  let model=root.join("experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf");
  let exe=if self.selections.fetch_add(1,Ordering::SeqCst)==0 {root.join("experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe")} else {self.directory.join("unavailable/llama-server.exe")};
  Ok((exe,model))
 }
 fn write(&self,name:&str,value:&Value)->std::result::Result<(),String>{fs::write(self.directory.join(name),serde_json::to_vec_pretty(value).map_err(|_|"serialize")?).map_err(|_|"write".to_owned())}
}
async fn seed(db:&SharedSqlitePool)->std::result::Result<Value,String>{
 let op:Value=serde_json::from_str(include_str!("../../tests/fixtures/task028-comparison-publication.json")).map_err(|_|"fixture")?;
 for n in op["nodes"].as_array().ok_or("nodes")?.iter().filter(|n|n["kind"]=="RAW_SOURCE"){
  let r=&n["payload"]["raw"];
  sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,(SELECT id FROM self_subjects LIMIT 1),?,?)")
   .bind(r["id"].as_str().ok_or("id")?).bind(r["text"].as_str().ok_or("text")?).bind(r["submittedAtMs"].as_i64().ok_or("time")?).execute(db.pool()).await.map_err(|e|e.to_string())?;
  sqlx::query("INSERT INTO beta_source_provenance(source_id,origin,episode_id,created_at) VALUES(?,'USER_VOLUNTEERED',?,?)")
   .bind(r["id"].as_str().unwrap()).bind(n["payload"]["episodeId"].as_str().ok_or("episode")?).bind(r["submittedAtMs"].as_i64().unwrap()).execute(db.pool()).await.map_err(|e|e.to_string())?;
 }
 for n in op["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="SEMANTIC_PROPOSAL") {
  let p=&n["payload"];
  crate::historical_retrieval::record(db,serde_json::from_value(json!({"sourceId":p["sourceId"],"wire":p["wire"],"providerIdentity":p["providerIdentity"]})).map_err(|e|e.to_string())?).await.map_err(|e|e.to_string())?;
 }
 let revision:i64=sqlx::query_scalar("SELECT revision FROM candidate_review_workspace WHERE id=1").fetch_one(db.pool()).await.map_err(|e|e.to_string())?;
 let doc=crate::candidate_review::apply(db,crate::candidate_review::Request{expected_revision:revision,operation:serde_json::from_value(op).map_err(|e|e.to_string())?},1770000000000).await.map_err(|e|e.to_string())?;
 serde_json::to_value(doc).map_err(|e|e.to_string())
}
#[tauri::command]
pub(crate) async fn task030_probe(bound:State<'_,BoundSmoke>,db:State<'_,SharedSqlitePool>,provider:State<'_,LocalSemanticProvider>,stage:String,ui:Value)->std::result::Result<Value,String>{
 if !stage.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-')||stage.len()>60{return Err("stage".into());}
 if stage=="seed-candidate-fixture"{return seed(&db).await;}
 let raw=sqlx::query("SELECT id,text,submitted_at_ms FROM raw_user_turns ORDER BY submitted_at_ms").fetch_all(db.pool()).await.map_err(|e|e.to_string())?.iter().map(|r|json!({"id":r.get::<String,_>(0),"text":r.get::<String,_>(1),"submittedAtMs":r.get::<i64,_>(2)})).collect::<Vec<_>>();
 let runs=sqlx::query("SELECT snapshot FROM beta_runs").fetch_all(db.pool()).await.map_err(|e|e.to_string())?.iter().map(|r|r.get::<Option<String>,_>(0)).collect::<Vec<_>>();
 let value=json!({"stage":stage,"ui":ui,"raw":raw,"runs":runs,"provider":provider.smoke_diagnostics(),"defaultPersistenceOpened":false,"sqlPluginInstalled":false,"databasePath":bound.directory.join("nous-smoke.db"),"webviewDataDirectory":bound.directory.join("webview"),"filePicker":"FIXTURE_BOUND_RETURN_NOT_NATIVE_DIALOG_VERIFIED"});
 bound.write(&format!("{stage}.json"),&value)?;Ok(value)
}
#[tauri::command]
pub(crate) fn task030_finish(app:tauri::AppHandle,bound:State<'_,BoundSmoke>,provider:State<'_,LocalSemanticProvider>,report:Value)->std::result::Result<(),String>{
 bound.write("desktop-result.json",&json!({"report":report,"runtimeBeforeExit":provider.smoke_diagnostics(),"syntheticOnly":true,"defaultPersistenceOpened":false}))?;
 app.exit(0);Ok(())
}
pub(super) fn run()->Result<()> {
 let bound=resolve()?;fs::create_dir_all(bound.directory.join("unavailable"))?;fs::write(bound.directory.join("unavailable/llama-server.exe"),b"Task030 unavailable-runtime fixture; never executable")?;
 let database=bound.directory.join("nous-smoke.db");
 let pool=tauri::async_runtime::block_on(async{
  let pool=SqlitePool::connect_with(SqliteConnectOptions::new().filename(&database).create_if_missing(true).foreign_keys(true)).await?;
  for migration in super::migrations(){sqlx::raw_sql(migration.sql).execute(&pool).await?;}
  Ok::<_,sqlx::Error>(pool)
 })?;
 let mut context=super::app_context();context.config_mut().identifier="com.nous.task030-disposable".into();context.config_mut().plugins.0.clear();context.config_mut().build.dev_url=None;
 for w in &mut context.config_mut().app.windows{w.create=false;w.data_directory=Some(bound.directory.join("webview"));}
 super::application_builder().plugin(tauri_plugin_dialog::init()).manage(SharedSqlitePool::from_desktop_smoke_pool(pool)).manage(bound).setup(|app|{
  app.state::<LocalSemanticProvider>().set_secret_dir(app.state::<BoundSmoke>().directory.join("provider-secrets"));
  let config=app.config().app.windows.first().ok_or("window")?;
  tauri::WebviewWindowBuilder::from_config(app,config)?.initialization_script(include_str!("../../experiments/task030/desktop_smoke.js")).build()?;Ok(())
 }).build(context)?.run(|app,event|{if matches!(event,tauri::RunEvent::Exit){let provider=app.state::<LocalSemanticProvider>();provider.shutdown();let bound=app.state::<BoundSmoke>();let _=bound.write("shutdown.json",&provider.smoke_diagnostics());}});
 Ok(())
}
#[cfg(test)] mod tests {use super::*;#[test]fn rejects_default_and_path_escape(){for id in ["","default","desktop-smoke-../a","desktop-smoke-a/b","desktop-smoke-a\\b"]{assert!(!valid_id(id));}assert!(valid_id("desktop-smoke-task030-001"));}}
