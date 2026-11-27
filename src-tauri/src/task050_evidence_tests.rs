#[test]
fn task050_source_binding_blocks_wrong_identity_and_raced_save(){run(async{
 let f=Fixture::version(14).await;let data=task047_seed(&f,false).await;
 let material=&data["materials"][0]["record"];let raw=&material["source"]["raw"];
 let id=raw["id"].as_str().unwrap();let text=raw["text"].as_str().unwrap();let time=raw["submittedAtMs"].as_i64().unwrap();
 assert!(crate::semantic_evidence::capture(&f.db,id,"other history",time).await.is_err());
 assert!(crate::semantic_evidence::capture(&f.db,id,text,time+1).await.is_err());
 let binding=crate::semantic_evidence::capture(&f.db,id,text,time).await.unwrap();
 assert_eq!(binding["semanticEntailmentProved"],false);
 let make=||SemanticRecord{source_id:id.into(),wire:material["semantic"]["wire"].clone(),provider_identity:json!({"sourceBinding":binding})};
 record(&f.db,make()).await.unwrap();
 let before:String=sqlx::query_scalar("SELECT wire FROM history_semantics WHERE source_id=?").bind(id).fetch_one(f.db.pool()).await.unwrap();
 assert!(record(&f.db,make()).await.is_err());
 assert_eq!(before,sqlx::query_scalar::<_,String>("SELECT wire FROM history_semantics WHERE source_id=?").bind(id).fetch_one(f.db.pool()).await.unwrap());f.close().await;
});}

#[test]
fn task050_parent_revision_is_bound_but_unrelated_sources_are_not(){run(async{
 let f=Fixture::version(14).await;let data=task047_seed(&f,true).await;let raw=&data["materials"][3]["record"]["source"]["raw"];
 let id=raw["id"].as_str().unwrap();let text=raw["text"].as_str().unwrap();let time=raw["submittedAtMs"].as_i64().unwrap();
 let before=crate::semantic_evidence::capture(&f.db,id,text,time).await.unwrap();
 sqlx::query("UPDATE history_semantics SET revision=revision+1 WHERE source_id='prior-a'").execute(f.db.pool()).await.unwrap();
 assert_eq!(before,crate::semantic_evidence::capture(&f.db,id,text,time).await.unwrap());
 sqlx::query("UPDATE history_semantics SET revision=revision+1 WHERE source_id='parent'").execute(f.db.pool()).await.unwrap();
 assert_ne!(before,crate::semantic_evidence::capture(&f.db,id,text,time).await.unwrap());
 assert!(record(&f.db,SemanticRecord{source_id:id.into(),wire:data["materials"][3]["record"]["semantic"]["wire"].clone(),provider_identity:json!({"sourceBinding":before})}).await.is_err());
 sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='parent'").execute(f.db.pool()).await.unwrap();
 assert!(crate::semantic_evidence::capture(&f.db,id,text,time).await.is_err());f.close().await;
});}

#[test]
#[ignore="Task050 exact isolated old DB copy, read-only, no migrations/inference"]
fn task050_old_copy_readonly_compatibility(){run(async{
 assert_eq!(std::env::var("NOUS_TASK050_OLD_COPY").as_deref(),Ok("1"));
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("work/task050-validation");
 let path=root.join("schema14-copy.sqlite");assert!(root.join("isolation.json").is_file());
 let before=std::fs::read(&path).unwrap();
 let pool=SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).read_only(true).create_if_missing(false).foreign_keys(true)).await.unwrap();
 assert_eq!(sqlx::query_scalar::<_,String>("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(&pool).await.unwrap(),"15");
 assert_eq!(sqlx::query_scalar::<_,String>("PRAGMA integrity_check").fetch_one(&pool).await.unwrap(),"ok");
 assert!(sqlx::query("PRAGMA foreign_key_check").fetch_all(&pool).await.unwrap().is_empty());
 let mut tx=pool.begin().await.unwrap();assert!(crate::candidate_review::snapshot(&mut tx).await.unwrap().is_some());assert!(crate::self_model::snapshot(&mut tx).await.unwrap().is_some());crate::beta_loop::snapshot(&mut tx).await.unwrap();tx.rollback().await.unwrap();pool.close().await;
 assert_eq!(before,std::fs::read(&path).unwrap());
});}

#[test]
#[ignore="Task050 controlled software GUI seed, exact fresh isolated session only"]
fn task050_export_controlled_gui(){run(async{
 assert_eq!(std::env::var("NOUS_TASK050_EXPORT").as_deref(),Ok("1"));
 let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
 let config=root.join("work/qa-sessions/session-050000000001/qa.json");
 let target=crate::qa_isolation::resolve(&root,&["--qa-session".into(),config.to_str().unwrap().into()]).unwrap();assert!(!target.reopen);
 let f=Fixture::version(14).await;task047_seed(&f,false).await;
 sqlx::raw_sql("UPDATE story_calibration_workspace SET status='SKIPPED';UPDATE onboarding_workspace SET status='SKIPPED';UPDATE app_metadata SET value='true' WHERE key='automatic_understanding';CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL);INSERT INTO qa_sandbox_identity VALUES('session-050000000001');").execute(f.db.pool()).await.unwrap();
 f.db.pool().close().await;std::fs::copy(&f.path,&target.database).unwrap();f.close().await;
 std::fs::write(config,r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"REOPEN"}"#).unwrap();
});}
