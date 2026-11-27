#[test]
fn task043_review_read_is_readonly_and_provenance_is_explicit() {
    run(async {
        let f=Fixture::version(14).await;
        f.raw("a","2026-10-01，我取消了当次跑步。",1).await;
        f.semantic("a","decision","取消当次跑步").await;
        let before:i64=sqlx::query_scalar("SELECT count(*) FROM history_index_queue").fetch_one(f.db.pool()).await.unwrap();
        let page=review_materials(&f.db,0).await.unwrap();assert_eq!(page["materials"].as_array().unwrap().len(),1);
        assert_eq!(page["materials"][0]["record"]["source"]["origin"],"UNKNOWN_ORIGIN");
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM beta_source_provenance").fetch_one(f.db.pool()).await.unwrap(),0);
        assert_eq!(before,sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_index_queue").fetch_one(f.db.pool()).await.unwrap());
        crate::beta_loop::source_provenance(&f.db,"a","USER_VOLUNTEERED",Some("park-closed".into())).await.unwrap();
        let next=review_materials(&f.db,0).await.unwrap();assert_eq!(next["materials"][0]["record"]["source"]["episodeId"],"park-closed");
        assert!(crate::beta_loop::source_provenance(&f.db,"a","USER_VOLUNTEERED",Some("different-event".into())).await.is_err());
        assert!(review_materials(&f.db,10001).await.is_err());f.close().await;
    });
}
#[test]
fn task043_calibration_cannot_be_relabelled_as_volunteered_evidence() {
    run(async {
        let f=Fixture::version(14).await;f.raw("answer","2026-10-01，我选择了休息。",1).await;f.semantic("answer","decision","休息").await;
        sqlx::query("INSERT INTO story_calibration_versions VALUES('cal','decision','answer',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',1)").execute(f.db.pool()).await.unwrap();
        assert_eq!(review_materials(&f.db,0).await.unwrap()["materials"][0]["provenanceLocked"],true);
        assert!(crate::beta_loop::source_provenance(&f.db,"answer","USER_VOLUNTEERED",Some("invented-event".into())).await.is_err());
        let mut conn=f.db.acquire_verified_connection().await.unwrap();let mut tx=(**conn.connection()).begin().await.unwrap();assert!(check_source_origin(&mut tx,"answer","USER_VOLUNTEERED").await.is_err());tx.rollback().await.unwrap();drop(conn);f.close().await;
    });
}
#[test]
fn task043_publication_rechecks_current_saved_semantics() {
    run(async {
        let f=Fixture::version(14).await;let req:Value=serde_json::from_str(include_str!("../../tests/fixtures/task025-foundation-publication.json")).unwrap();
        for n in req["operation"]["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="RAW_SOURCE") {let raw=&n["payload"]["raw"];f.raw(raw["id"].as_str().unwrap(),raw["text"].as_str().unwrap(),raw["submittedAtMs"].as_i64().unwrap()).await;}
        for n in req["operation"]["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="SEMANTIC_PROPOSAL") {let p=&n["payload"];record(&f.db,SemanticRecord{source_id:p["sourceId"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();}
        sqlx::query("UPDATE history_semantics SET state='STALE',revision=revision+1 WHERE source_id='prior'").execute(f.db.pool()).await.unwrap();
        assert!(crate::candidate_review::apply(&f.db,serde_json::from_value(req).unwrap(),1).await.is_err());
        assert!(serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().is_empty());f.close().await;
    });
}

async fn task043_seed_formation(f:&Fixture)->Value {
    let doc:Value=serde_json::from_str(include_str!("../../tests/fixtures/task043-controlled-publication.json")).unwrap();assert_eq!(doc["notCudaOutput"],true);
    for m in doc["materials"].as_array().unwrap(){let h=&m["record"];let r=&h["source"]["raw"];f.raw(r["id"].as_str().unwrap(),r["text"].as_str().unwrap(),r["submittedAtMs"].as_i64().unwrap()).await;let p=&h["semantic"];record(&f.db,SemanticRecord{source_id:r["id"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();}
    doc
}
async fn task043_sm_op(f:&Fixture,operation:Value)->Value {
    let current=serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();
    serde_json::to_value(crate::self_model::apply(&f.db,serde_json::from_value(json!({"expectedRevision":current["revision"],"operation":operation})).unwrap(),100).await.unwrap()).unwrap()
}
#[test]
fn task043_raw_extraction_review_authorization_correction_restart_chain() {
    run(async {
        let mut f=Fixture::version(14).await;let fixture=task043_seed_formation(&f).await;
        let original:Vec<(String,String)>=sqlx::query_as("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap();
        assert_eq!(review_materials(&f.db,0).await.unwrap()["materials"].as_array().unwrap().len(),2);
        for m in fixture["materials"].as_array().unwrap(){let s=&m["record"]["source"];crate::beta_loop::source_provenance(&f.db,s["raw"]["id"].as_str().unwrap(),"USER_VOLUNTEERED",Some(s["episodeId"].as_str().unwrap().into())).await.unwrap();}
        let cid=fixture["publication"]["candidateNodeId"].as_str().unwrap();
        let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":fixture["publication"]})).unwrap(),10).await.unwrap();
        assert!(serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().is_empty());
        let cr=serde_json::to_value(cr).unwrap();
        crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":cid,"version":1,"action":"ACCEPT"}})).unwrap(),20).await.unwrap();
        let p=task043_sm_op(&f,json!({"type":"proposeCandidate","candidateId":cid,"candidateVersion":2,"revisionType":"ADD"})).await;
        assert!(p["versions"].as_array().unwrap().is_empty());
        let d=task043_sm_op(&f,json!({"type":"decide","proposalId":p["proposals"][0]["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
        assert_eq!(d["versions"][0]["evidence"].as_array().unwrap().len(),2);assert_eq!(d["versions"][0]["lifecycleStatus"],"ACTIVE");
        let p=task043_sm_op(&f,json!({"type":"proposeDirect","entryId":d["versions"][0]["entryId"],"entryVersion":1,"revisionType":"CORRECT","statement":"合成验收：这只描述那两次安排，不代表以后总会取消。","scope":d["versions"][0]["scope"],"temporalScope":d["versions"][0]["temporalScope"]})).await;
        assert_eq!(p["versions"][0]["lifecycleStatus"],"REVIEW_REQUIRED");
        let p=p["proposals"].as_array().unwrap().last().unwrap();
        task043_sm_op(&f,json!({"type":"decide","proposalId":p["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
        f.restart().await;let reopened=serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();assert_eq!(reopened["versions"][0]["lifecycleStatus"],"INVALIDATED");assert_eq!(reopened["versions"][1]["epistemicStatus"],"USER_AUTHORED_UNVERIFIED");assert_eq!(reopened["versions"][1]["lifecycleStatus"],"ACTIVE");
        assert!(reopened["authorizations"].as_array().unwrap().iter().all(|a|a["independentEvidence"]==false));
        assert_eq!(original,sqlx::query_as::<_,(String,String)>("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap());f.close().await;
    });
}
#[test]
fn task043_rejected_candidate_does_not_create_long_term_entry_or_reappear() {
    run(async {let f=Fixture::version(14).await;let fixture=task043_seed_formation(&f).await;for m in fixture["materials"].as_array().unwrap(){let s=&m["record"]["source"];crate::beta_loop::source_provenance(&f.db,s["raw"]["id"].as_str().unwrap(),"USER_VOLUNTEERED",Some(s["episodeId"].as_str().unwrap().into())).await.unwrap();}let cid=fixture["publication"]["candidateNodeId"].as_str().unwrap();let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":fixture["publication"]})).unwrap(),10).await.unwrap();let cr=serde_json::to_value(cr).unwrap();let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":cid,"version":1,"action":"REJECT"}})).unwrap(),20).await.unwrap();assert!(serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().is_empty());let cr=serde_json::to_value(cr).unwrap();assert!(crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":fixture["publication"]})).unwrap(),30).await.is_err());f.close().await;});
}
#[test]
#[ignore="Explicit fresh Task043 synthetic GUI export only"]
fn task043_export_gui_fixture(){run(async{let f=Fixture::version(14).await;task043_seed_formation(&f).await;sqlx::raw_sql("UPDATE story_calibration_workspace SET status='SKIPPED';UPDATE onboarding_workspace SET status='SKIPPED';").execute(f.db.pool()).await.unwrap();let target=PathBuf::from(std::env::var("NOUS_TASK043_SYNTHETIC_EXPORT").expect("Explicit synthetic target required"));assert_eq!(target.file_name().unwrap(),"synthetic-gui.db");assert!(target.parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task043-evidence-"));assert!(!target.exists());f.db.pool().close().await;std::fs::copy(&f.path,&target).unwrap();f.close().await;});}

#[test]
#[ignore="Explicit Task043 old-owner-copy compatibility only"]
fn task043_old_copy_compatibility(){run(async{
 let path=PathBuf::from(std::env::var("NOUS_TASK043_COMPAT_COPY").expect("Explicit isolated copy required"));
 assert_eq!(path.file_name().unwrap(),"compatibility.db");assert_eq!(path.parent().unwrap().file_name().unwrap(),"private");assert!(path.parent().unwrap().parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task043-evidence-"));assert!(path.exists());
 let pool=SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).create_if_missing(false).foreign_keys(true)).await.unwrap();let db=SharedSqlitePool::from_test_pool(pool.clone());
 let before:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(&pool).await.unwrap();
 let p=review_materials(&db,0).await.unwrap();assert_eq!(p["coverage"]["raw"],35);assert_eq!(p["coverage"]["current"],23);assert_eq!(p["coverage"]["stale"],4);assert_eq!(p["coverage"]["withoutSemantics"],8);
 crate::self_model::load(&db).await.unwrap();let after:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(&pool).await.unwrap();assert_eq!(before,after);
 assert_eq!(sqlx::query_scalar::<_,String>("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(&pool).await.unwrap(),"15");pool.close().await;
});}


#[test]
fn task077_fresh_formation_read_preserves_lazy_owner_and_rejects_multiple_owners() {
    run(async {
        let f = Fixture::version(14).await;
        sqlx::query("DELETE FROM self_subjects").execute(f.db.pool()).await.unwrap();
        let page = review_materials(&f.db, 0).await.unwrap();
        assert_eq!(page["materials"], json!([]));
        assert_eq!(page["coverage"], json!({"raw":0,"current":0,"stale":0,"withoutSemantics":0}));
        assert_eq!(page["automaticInference"], false);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM self_subjects").fetch_one(f.db.pool()).await.unwrap(), 0);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_index_queue").fetch_one(f.db.pool()).await.unwrap(), 0);
        assert!(review_materials(&f.db, 10001).await.is_err());
        sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('a','A',0),('b','B',0)").execute(f.db.pool()).await.unwrap();
        assert!(review_materials(&f.db, 0).await.is_err());
        f.close().await;
    });
}
