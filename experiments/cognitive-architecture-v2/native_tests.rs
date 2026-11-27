use super::*;
use crate::{domain::{RawUserTurn,RawUserTurnId,SelfSubject,SelfSubjectId},persistence::SqliteSelfModelRepository};
use std::{path::PathBuf,fs};
async fn database()->SharedSqlitePool {
 let pool=sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect_with(sqlx::sqlite::SqliteConnectOptions::new().in_memory(true).foreign_keys(true)).await.unwrap();
 for m in crate::migrations(){sqlx::raw_sql(m.sql).execute(&pool).await.unwrap();}
 SharedSqlitePool::from_test_pool(pool)
}
async fn raw(db:&SharedSqlitePool,id:&str,text:&str,at:i64){
 let count:i64=sqlx::query_scalar("SELECT count(*) FROM self_subjects").fetch_one(db.pool()).await.unwrap();
 let owner=SelfSubject::new(SelfSubjectId::new("self").unwrap(),"Synthetic Task064").unwrap();
 let turn=RawUserTurn::new(RawUserTurnId::new(id).unwrap(),SelfSubjectId::new("self").unwrap(),text,at).unwrap();
 SqliteSelfModelRepository::new(db.clone()).create_raw_user_turn_atomic(&turn,if count==0{Some(&owner)}else{None}).await.unwrap();
}
#[test]
fn legacy_raw_source_correction_and_deletion_invalidate_without_semantic_overwrite(){tauri::async_runtime::block_on(async{
 let db=database().await;raw(&db,"old","An old authored synthetic record",1).await;raw(&db,"correction","The earlier record was wrong",2).await;
 assert!(snapshot(&db,"old").await.unwrap().is_some());
 history::correct(&db,history::CorrectionRequest{source_id:"old".into(),correction_source_id:"correction".into(),target_kind:"SOURCE".into()}).await.unwrap();
 assert!(snapshot(&db,"old").await.unwrap().is_none());
 assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='old'").fetch_one(db.pool()).await.unwrap(),"An old authored synthetic record");
 SqliteSelfModelRepository::new(db.clone()).delete_raw_user_turn(&RawUserTurnId::new("correction").unwrap()).await.unwrap();
 assert!(snapshot(&db,"correction").await.unwrap().is_none());
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_semantics").fetch_one(db.pool()).await.unwrap(),0);
 db.pool().close().await;
});}
#[test]
fn bounded_legacy_candidates_need_permission_and_do_not_require_semantic_labels(){tauri::async_runtime::block_on(async{
 let db=database().await;for i in 0..7{raw(&db,&format!("s{i}"),&format!("Authored synthetic unrelated record number {i}"),i+1).await;}
 assert!(plan(&db,"s6",false).await.unwrap().is_empty());
 assert_eq!(plan(&db,"s6",true).await.unwrap().len(),core::MAX_HISTORY);
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_semantics").fetch_one(db.pool()).await.unwrap(),0);
 db.pool().close().await;
});}
#[test]
#[ignore="Explicit synthetic CUDA receipts, never Owner DB"]
fn task064_replay_real_model_outputs(){
 assert_eq!(std::env::var("NOUS_TASK064").as_deref(),Ok("1"));
 let out=PathBuf::from("target/legacy-local-qa/cognitive-architecture-v2");
 let mut stages=vec![];
 for stage in ["development","heldout"]{
  let input:Value=serde_json::from_slice(&fs::read(out.join(format!("{stage}.json"))).unwrap()).unwrap();let mut rows=vec![];
  for seed in [42,19]{
   let mut readings=vec![];let mut sources=vec![];let mut assessments=vec![];
   for r in input["results"].as_array().unwrap().iter().filter(|r|r["seed"]==seed){
    let s=core::Source{id:r["id"].as_str().unwrap().into(),text:r["text"].as_str().unwrap().into(),recorded_at_ms:1,version:"synthetic-raw-v1".into(),allowed:true};sources.push(s.clone());
    let a=core::assess(s,r["parsed"].clone(),r.get("verification").map(|v|v["parsed"].clone()),1);
    assessments.push(json!({"id":r["id"],"assessment":a}));if let Some(r)=a.reading{readings.push(r)}
   }
   for a in &readings {rows.push(json!({"id":a.source.id,"seed":seed,"result":core::explore(a,&readings,&sources,2,"zh")}));}
   rows.push(json!({"seed":seed,"assessments":assessments}));
  }
  stages.push(json!({"stage":stage,"rows":rows}));
 }
 let path=out.join("rust-replay-final.json");assert!(!path.exists());fs::write(path,serde_json::to_vec_pretty(&stages).unwrap()).unwrap();
}
#[test]
#[ignore="Owner-authorized existing Gemma CUDA; fresh synthetic raw sources only"]
fn task064_native_cuda_path(){
 assert_eq!(std::env::var("NOUS_TASK064").as_deref(),Ok("1"));
 tauri::async_runtime::block_on(async{
 let out=PathBuf::from("target/legacy-local-qa/cognitive-architecture-v2");assert!(!out.join("native-live-final-v2.json").exists());
 let profile:Value=serde_json::from_slice(&fs::read("target/legacy-local-qa/local-model-profile-v1.json").unwrap()).unwrap();
 let provider=LocalSemanticProvider::default();provider.set_secret_dir(out.join("native-secrets"));provider.configure(PathBuf::from(profile["runtimePath"].as_str().unwrap()),PathBuf::from(profile["modelPath"].as_str().unwrap())).unwrap();
 let db=database().await;let cases:Vec<Value>=serde_json::from_str(include_str!("heldout.json")).unwrap();
 for (i,id) in ["authorship_zh","authorship_en","free_afternoon"].into_iter().enumerate(){let c=cases.iter().find(|c|c["id"]==id).unwrap();raw(&db,id,c["text"].as_str().unwrap(),100+i as i64).await;}
 let before:Vec<(String,String,i64)>=sqlx::query_as("SELECT id,text,submitted_at_ms FROM raw_user_turns ORDER BY id").fetch_all(db.pool()).await.unwrap();
 let candidates=plan(&db,"authorship_zh",true).await.unwrap();assert!(candidates.iter().any(|s|s.id=="authorship_en"));
 let mut cache=core::Cache::default();let started=std::time::Instant::now();
 let first=explore(&db,&provider,&mut cache,"authorship_zh",true,1000,"zh").await.unwrap();
 let cached=explore(&db,&provider,&mut cache,"authorship_zh",true,2000,"zh").await.unwrap();
 // Service unavailable must abstain; it must not substitute invented semantics.
 provider.shutdown();let unconfigured=LocalSemanticProvider::default();let unavailable=infer(&unconfigured,snapshot(&db,"free_afternoon").await.unwrap().unwrap(),2001).await.err();assert!(unavailable.is_some());
 raw(&db,"fix","The earlier synthetic statement needs correction",200).await;
 history::correct(&db,history::CorrectionRequest{source_id:"authorship_en".into(),correction_source_id:"fix".into(),target_kind:"SOURCE".into()}).await.unwrap();
 let after_correction=explore(&db,&unconfigured,&mut cache,"authorship_zh",true,2002,"zh").await.unwrap();
 assert!(after_correction["mirror"].as_array().unwrap().is_empty());
 assert!(!cache.sources().iter().any(|s|s.id=="authorship_en"),"corrected raw derivatives must leave cache");
 let current= snapshot(&db,"authorship_zh").await.unwrap().unwrap();
 SqliteSelfModelRepository::new(db.clone()).delete_raw_user_turn(&RawUserTurnId::new("authorship_zh").unwrap()).await.unwrap();
 let after_delete=explore(&db,&unconfigured,&mut cache,&current.id,false,2003,"zh").await.err();assert!(after_delete.is_some());assert!(cache.sources().is_empty());
 assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='authorship_en'").fetch_one(db.pool()).await.unwrap(),before.iter().find(|r|r.0=="authorship_en").unwrap().1);
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_semantics").fetch_one(db.pool()).await.unwrap(),0);
 let record=json!({"function":"cognitive_v2_native::explore + LocalSemanticProvider::cognitive_proposal","syntheticOnly":true,"seconds":started.elapsed().as_secs_f64(),"candidates":candidates,"first":first,"cached":cached,"unavailable":unavailable,"afterCorrection":after_correction,"afterDelete":after_delete,"originalCorrectedTextPreserved":true,"semanticRowsWritten":0,"productionQualified":false});
 fs::write(out.join("native-live-final-v2.json"),serde_json::to_vec_pretty(&record).unwrap()).unwrap();db.pool().close().await;
 });
}
#[test]
#[ignore="Replay actual production provider output through existing native reflection discovery"]
fn task064_existing_mirror_baseline(){
 assert_eq!(std::env::var("NOUS_TASK064").as_deref(),Ok("1"));
 tauri::async_runtime::block_on(async{
 let out=PathBuf::from("target/legacy-local-qa/cognitive-architecture-v2");assert!(!out.join("existing-mirror-baseline.json").exists());
 let input:Value=serde_json::from_slice(&fs::read(out.join("production-baseline.json")).unwrap()).unwrap();let db=database().await;
 for (i,r) in input["results"].as_array().unwrap().iter().enumerate(){
  if r["response"]["status"]!="READY"{continue}
  let wire:Value=serde_json::from_str(r["response"]["rawOutput"].as_str().unwrap()).unwrap();let id=wire["sourceTurnId"].as_str().unwrap();
  raw(&db,id,r["text"].as_str().unwrap(),100+i as i64).await;
  history::record(&db,history::SemanticRecord{source_id:id.into(),wire,provider_identity:r["response"]["identity"].clone()}).await.unwrap();
 }
 let result=crate::concept_memory::discover(&db).await.unwrap();
 fs::write(out.join("existing-mirror-baseline.json"),serde_json::to_vec_pretty(&result).unwrap()).unwrap();db.pool().close().await;
 });
}
