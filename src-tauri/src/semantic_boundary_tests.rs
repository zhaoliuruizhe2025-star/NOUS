async fn task045_seed_formation(f:&Fixture)->Value {
    let doc:Value=serde_json::from_str(include_str!("../../tests/fixtures/task045-cuda-publication.json")).unwrap();assert_eq!(doc["actualCudaExtraction"],true);
    for m in doc["materials"].as_array().unwrap(){let h=&m["record"];let r=&h["source"]["raw"];f.raw(r["id"].as_str().unwrap(),r["text"].as_str().unwrap(),r["submittedAtMs"].as_i64().unwrap()).await;let p=&h["semantic"];record(&f.db,SemanticRecord{source_id:r["id"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();}
    doc
}
async fn task045_sm_op(f:&Fixture,operation:Value)->Value {
    let current=serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();
    serde_json::to_value(crate::self_model::apply(&f.db,serde_json::from_value(json!({"expectedRevision":current["revision"],"operation":operation})).unwrap(),100).await.unwrap()).unwrap()
}
#[test]
fn task045_raw_extraction_review_authorization_correction_restart_chain() {
    run(async {
        let mut f=Fixture::version(14).await;let fixture=task045_seed_formation(&f).await;
        let original:Vec<(String,String)>=sqlx::query_as("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap();
        assert_eq!(review_materials(&f.db,0).await.unwrap()["materials"].as_array().unwrap().len(),2);
        for m in fixture["materials"].as_array().unwrap(){let s=&m["record"]["source"];crate::beta_loop::source_provenance(&f.db,s["raw"]["id"].as_str().unwrap(),"USER_VOLUNTEERED",Some(s["episodeId"].as_str().unwrap().into())).await.unwrap();}
        let cid=fixture["publication"]["candidateNodeId"].as_str().unwrap();
        let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":fixture["publication"]})).unwrap(),10).await.unwrap();
        assert!(serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().is_empty());
        let cr=serde_json::to_value(cr).unwrap();
        crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":cid,"version":1,"action":"ACCEPT"}})).unwrap(),20).await.unwrap();
        let p=task045_sm_op(&f,json!({"type":"proposeCandidate","candidateId":cid,"candidateVersion":2,"revisionType":"ADD"})).await;
        assert!(p["versions"].as_array().unwrap().is_empty());
        let d=task045_sm_op(&f,json!({"type":"decide","proposalId":p["proposals"][0]["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
        assert_eq!(d["versions"][0]["evidence"].as_array().unwrap().len(),2);assert_eq!(d["versions"][0]["lifecycleStatus"],"ACTIVE");
        let p=task045_sm_op(&f,json!({"type":"proposeDirect","entryId":d["versions"][0]["entryId"],"entryVersion":1,"revisionType":"CORRECT","statement":"合成验收：这只描述那两次安排，不代表以后总会取消。","scope":d["versions"][0]["scope"],"temporalScope":d["versions"][0]["temporalScope"]})).await;
        assert_eq!(p["versions"][0]["lifecycleStatus"],"REVIEW_REQUIRED");
        let p=p["proposals"].as_array().unwrap().last().unwrap();
        task045_sm_op(&f,json!({"type":"decide","proposalId":p["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
        f.restart().await;let reopened=serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();assert_eq!(reopened["versions"][0]["lifecycleStatus"],"INVALIDATED");assert_eq!(reopened["versions"][1]["epistemicStatus"],"USER_AUTHORED_UNVERIFIED");assert_eq!(reopened["versions"][1]["lifecycleStatus"],"ACTIVE");
        assert!(reopened["authorizations"].as_array().unwrap().iter().all(|a|a["independentEvidence"]==false));
        assert_eq!(original,sqlx::query_as::<_,(String,String)>("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap());f.close().await;
    });
}
#[test]
fn task045_rejected_candidate_does_not_create_long_term_entry_or_reappear() {
    run(async {let f=Fixture::version(14).await;let fixture=task045_seed_formation(&f).await;for m in fixture["materials"].as_array().unwrap(){let s=&m["record"]["source"];crate::beta_loop::source_provenance(&f.db,s["raw"]["id"].as_str().unwrap(),"USER_VOLUNTEERED",Some(s["episodeId"].as_str().unwrap().into())).await.unwrap();}let cid=fixture["publication"]["candidateNodeId"].as_str().unwrap();let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":fixture["publication"]})).unwrap(),10).await.unwrap();let cr=serde_json::to_value(cr).unwrap();let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":cid,"version":1,"action":"REJECT"}})).unwrap(),20).await.unwrap();assert!(serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().is_empty());let cr=serde_json::to_value(cr).unwrap();assert!(crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":fixture["publication"]})).unwrap(),30).await.is_err());f.close().await;});
}
#[test]
#[ignore="Explicit fresh Task045 synthetic GUI export only"]
fn task045_export_gui_fixture(){run(async{let f=Fixture::version(14).await;let fixture=task045_seed_formation(&f).await;for m in fixture["materials"].as_array().unwrap(){let s=&m["record"]["source"];crate::beta_loop::source_provenance(&f.db,s["raw"]["id"].as_str().unwrap(),"USER_VOLUNTEERED",Some(s["episodeId"].as_str().unwrap().into())).await.unwrap();}crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":fixture["publication"]})).unwrap(),10).await.unwrap();sqlx::raw_sql("UPDATE story_calibration_workspace SET status='SKIPPED';UPDATE onboarding_workspace SET status='SKIPPED';").execute(f.db.pool()).await.unwrap();let target=PathBuf::from(std::env::var("NOUS_TASK045_SYNTHETIC_EXPORT").expect("Explicit synthetic target required"));assert_eq!(target.file_name().unwrap(),"synthetic-gui.db");assert!(target.parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task045-evidence-"));assert!(!target.exists());f.db.pool().close().await;std::fs::copy(&f.path,&target).unwrap();f.close().await;});}

#[test]
#[ignore="Explicit Task045 old-owner-copy compatibility only"]
fn task045_old_copy_compatibility(){run(async{
 let path=PathBuf::from(std::env::var("NOUS_TASK045_COMPAT_COPY").expect("Explicit isolated copy required"));
 assert_eq!(path.file_name().unwrap(),"compatibility.db");assert_eq!(path.parent().unwrap().file_name().unwrap(),"private");assert!(path.parent().unwrap().parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task045-evidence-"));assert!(path.exists());
 let pool=SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).create_if_missing(false).foreign_keys(true)).await.unwrap();let db=SharedSqlitePool::from_test_pool(pool.clone());
 let before:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(&pool).await.unwrap();
 let p=review_materials(&db,0).await.unwrap();assert_eq!(p["coverage"]["raw"],35);assert_eq!(p["coverage"]["current"],23);assert_eq!(p["coverage"]["stale"],4);assert_eq!(p["coverage"]["withoutSemantics"],8);
 crate::self_model::load(&db).await.unwrap();let after:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(&pool).await.unwrap();assert_eq!(before,after);
 assert_eq!(sqlx::query_scalar::<_,String>("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(&pool).await.unwrap(),"15");pool.close().await;
});}
