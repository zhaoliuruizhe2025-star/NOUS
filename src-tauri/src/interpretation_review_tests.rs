use super::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

fn request(revision:i64,action:&str,text:&str)->Request {
    Request {node_id:"portrait:source".into(),source_id:"source".into(),expected_source_text:"我不希望别人误以为我喜欢说大话。".into(),expected_revision:revision,original_statement:"你喜欢说大话。".into(),statement:text.into(),category:"unknown".into(),action:action.into()}
}
async fn setup(path:Option<&std::path::Path>)->(sqlx::SqlitePool,SharedSqlitePool){
    let options=match path {Some(p)=>SqliteConnectOptions::new().filename(p).create_if_missing(true),None=>SqliteConnectOptions::new().in_memory(true)}.foreign_keys(true);
    let pool=SqlitePoolOptions::new().max_connections(1).connect_with(options).await.unwrap();
    for migration in crate::migrations(){sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();}
    sqlx::raw_sql("INSERT INTO self_subjects VALUES('self','Self',1); INSERT INTO raw_user_turns VALUES('source','self','我不希望别人误以为我喜欢说大话。',1); INSERT INTO story_calibration_versions VALUES('story:misunderstood:1','misunderstood','source',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',1);").execute(&pool).await.unwrap();
    (pool.clone(),SharedSqlitePool::from_test_pool(pool))
}
#[test]
fn repeated_correction_rejection_classification_restart_preserves_raw_history(){tauri::async_runtime::block_on(async {
    let path=std::env::temp_dir().join(format!("nous-reading-{}-{}.db",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let(pool,db)=setup(Some(&path)).await;
    apply(&db,request(0,"CORRECT","我只是担心被误解。"),2).await.unwrap();
    apply(&db,request(1,"CORRECT","我不喜欢说大话，只是不希望被这样误解。"),3).await.unwrap();
    let mut r=request(2,"RECLASSIFY","我不喜欢说大话，只是不希望被这样误解。");r.category="opinion".into();apply(&db,r,4).await.unwrap();
    let mut r=request(3,"CONFIRM","我不喜欢说大话，只是不希望被这样误解。");r.category="opinion".into();apply(&db,r,5).await.unwrap();
    assert!(apply(&db,request(1,"CORRECT","stale overwrite"),6).await.is_err());
    let mut r=request(4,"REJECT","我不喜欢说大话，只是不希望被这样误解。");r.category="opinion".into();apply(&db,r,7).await.unwrap();
    assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='source'").fetch_one(&pool).await.unwrap(),request(0,"CONFIRM","x").expected_source_text);
    pool.close().await;drop(db);
    let pool=SqlitePoolOptions::new().connect_with(SqliteConnectOptions::new().filename(&path).foreign_keys(true)).await.unwrap();
    let db=SharedSqlitePool::from_test_pool(pool.clone());let rows=load(&db).await.unwrap();
    assert_eq!(rows.len(),5);assert_eq!(rows[0].original_statement,"你喜欢说大话。");assert_eq!(rows[4].action,"REJECT");assert_eq!(rows[4].category,"opinion");
    pool.close().await;drop(db);
    // Windows SQLite can release its worker handle after close returns.
    // Keep the isolated synthetic restart database for inspection.
});}
#[test]
fn failed_transaction_rolls_back_and_deletion_purges_feedback(){tauri::async_runtime::block_on(async {
    let(pool,db)=setup(None).await;
    sqlx::raw_sql("CREATE TRIGGER test_failure BEFORE INSERT ON history_documents BEGIN SELECT RAISE(ABORT,'injected storage failure'); END;").execute(&pool).await.unwrap();
    assert!(apply(&db,request(0,"CORRECT","corrected"),2).await.is_err());
    assert_eq!(load(&db).await.unwrap().len(),0);
    sqlx::query("DROP TRIGGER test_failure").execute(&pool).await.unwrap();
    apply(&db,request(0,"CORRECT","corrected"),3).await.unwrap();
    // Both insertion and update paths are guarded, including late model responses.
    assert!(sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES('source','{}','{}','CURRENT')").execute(&pool).await.is_err());
    sqlx::query("DELETE FROM raw_user_turns WHERE id='source'").execute(&pool).await.unwrap();
    assert_eq!(load(&db).await.unwrap().len(),0);
});}
#[test]
fn migration14_is_additive_and_late_analysis_cannot_overwrite_confirmation(){tauri::async_runtime::block_on(async {
    let(pool,db)=setup(None).await;
    sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES('source','{}','{}','CURRENT')").execute(&pool).await.unwrap();
    apply(&db,request(0,"CONFIRM","你喜欢说大话。"),2).await.unwrap();
    assert!(sqlx::query("UPDATE history_semantics SET wire='{\"items\":[]}' WHERE source_id='source'").execute(&pool).await.is_err());
    assert_eq!(sqlx::query_scalar::<_,String>("SELECT wire FROM history_semantics").fetch_one(&pool).await.unwrap(),"{}");
    assert_eq!(sqlx::query_scalar::<_,String>("PRAGMA integrity_check").fetch_one(&pool).await.unwrap(),"ok");
});}

#[test]
fn correcting_one_reading_keeps_sibling_nodes_and_raw_evidence(){tauri::async_runtime::block_on(async {
    let(pool,db)=setup(None).await;
    let wire=serde_json::json!({"sourceTurnId":"source","recommendedInteractionAction":"NO_QUESTION","items":[
        {"id":"wrong","perspective":"user","modality":"reported","kind":"opinion","meaning":"wrong"},
        {"id":"sibling","perspective":"user","modality":"reported","kind":"thought","meaning":"another thought"}
    ]});
    sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES('source',?,'{}','CURRENT')").bind(wire.to_string()).execute(&pool).await.unwrap();
    let mut r=request(0,"CORRECT","I fear a misunderstanding");r.node_id="material:source:wrong".into();
    apply(&db,r,2).await.unwrap();
    let materials=crate::historical_retrieval::living_materials(&db).await.unwrap();
    assert_eq!(materials.len(),1);assert_eq!(materials[0]["wire"]["items"][1]["id"],"sibling");
    assert_eq!(sqlx::query_scalar::<_,String>("SELECT state FROM history_semantics").fetch_one(&pool).await.unwrap(),"STALE");
    let repo=crate::persistence::SqliteSelfModelRepository::new(db.clone());
    let snapshot=repo.load_portable_user_data_snapshot().await.unwrap();
    assert_eq!(snapshot.source_schema_version,15);
    assert_eq!(snapshot.interpretation_reviews.len(),1);
});}

#[test]
fn task040_correction_quarantine_survives_restart_without_changing_other_sources(){tauri::async_runtime::block_on(async {
    let path=std::env::temp_dir().join(format!("nous-relations-{}-{}.db",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let(pool,db)=setup(Some(&path)).await;
    let wire=serde_json::json!({"sourceTurnId":"source","recommendedInteractionAction":"NO_QUESTION","items":[{"id":"a","perspective":"user","modality":"reported","kind":"opinion","meaning":"A"},{"id":"b","perspective":"user","modality":"reported","kind":"opinion","meaning":"B"},{"id":"c","perspective":"user","modality":"reported","kind":"thought","meaning":"C"}],"reportedRelations":[{"fromItemId":"b","toItemId":"c","kind":"reportedInfluence","support":{"sourceTurnId":"source","excerpt":"synthetic old receipt"}}]});
    sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES('source',?,'{}','CURRENT')").bind(wire.to_string()).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO raw_user_turns VALUES('unrelated','self','Unrelated',3)").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES('unrelated',?,'{}','CURRENT')").bind("{\"sourceTurnId\":\"unrelated\",\"items\":[]}").execute(&pool).await.unwrap();
    let mut r=request(0,"CORRECT","My corrected reading");r.node_id="material:source:a".into();apply(&db,r,4).await.unwrap();
    pool.close().await;drop(db);
    let pool=SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).foreign_keys(true)).await.unwrap();
    let db=SharedSqlitePool::from_test_pool(pool.clone());let rows=crate::historical_retrieval::living_materials(&db).await.unwrap();
    let challenged=rows.iter().find(|r|r["source"]["id"]=="source").unwrap();
    assert_eq!(challenged["state"],"STALE");assert_eq!(challenged["wire"],wire);
    assert_eq!(rows.iter().find(|r|r["source"]["id"]=="unrelated").unwrap()["state"],"CURRENT");
    assert_eq!(load(&db).await.unwrap()[0].statement,"My corrected reading");
    assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='source'").fetch_one(&pool).await.unwrap(),request(0,"CONFIRM","x").expected_source_text);
    assert_eq!(sqlx::query_scalar::<_,String>("PRAGMA integrity_check").fetch_one(&pool).await.unwrap(),"ok");
    assert!(sqlx::query("PRAGMA foreign_key_check").fetch_all(&pool).await.unwrap().is_empty());
    pool.close().await;drop(db);
});}
