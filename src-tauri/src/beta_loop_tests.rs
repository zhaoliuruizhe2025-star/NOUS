use super::*;
use crate::persistence::SqliteSelfModelRepository;
use sqlx::sqlite::{SqliteConnectOptions,SqlitePoolOptions};
use std::path::PathBuf;
struct Fixture {db:SharedSqlitePool,path:PathBuf}
impl Fixture {
    async fn new() -> Self {
        static NEXT_FIXTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task029");
        std::fs::create_dir_all(&dir).unwrap();
        let instance = NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = dir.join(format!("beta-{}-{now}-{instance}.sqlite", std::process::id()));
        let db = Self::open(&path).await;
        let migrations = crate::migrations();
        for migration in &migrations {
            sqlx::raw_sql(migration.sql).execute(db.pool()).await.unwrap();
        }
        sqlx::query("CREATE TABLE _sqlx_migrations(version INTEGER PRIMARY KEY,success BOOLEAN)")
            .execute(db.pool()).await.unwrap();
        for migration in migrations {
            sqlx::query("INSERT INTO _sqlx_migrations VALUES(?,true)")
                .bind(migration.version).execute(db.pool()).await.unwrap();
        }
        sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('owner','Isolated engineering fixture',1)")
            .execute(db.pool()).await.unwrap();
        let fixture = Self { db, path };
        fixture.raw("now", "我留下今天的一段经历。", 100).await;
        fixture.raw("past", "另一段过去的经历。", 50).await;
        fixture
    }
 async fn open(path:&std::path::Path)->SharedSqlitePool {SharedSqlitePool::from_test_pool(SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(path).create_if_missing(true).foreign_keys(true)).await.unwrap())}
 async fn raw(&self,id:&str,text:&str,at:i64){sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,'owner',?,?)").bind(id).bind(text).bind(at).execute(self.db.pool()).await.unwrap();}
 async fn restart(&mut self){self.db.pool().close().await;self.db=Self::open(&self.path).await;}
 async fn seed(&self,id:&str,snapshot:Value,refs:Vec<String>){advance(&self.db,Advance{id:id.into(),source_id:"now".into(),expected_revision:None,state:"SAVED".into(),snapshot:Some(snapshot),source_refs:refs,diagnostic:None}).await.unwrap();}
 async fn publish(&self)->Value {let op:Value=serde_json::from_str(include_str!("../../tests/fixtures/task028-comparison-publication.json")).unwrap();for n in op["nodes"].as_array().unwrap(){if n["kind"]=="RAW_SOURCE"{let raw=&n["payload"]["raw"];let id=raw["id"].as_str().unwrap();sqlx::query("DELETE FROM raw_user_turns WHERE id=?").bind(id).execute(self.db.pool()).await.unwrap();self.raw(id,raw["text"].as_str().unwrap(),raw["submittedAtMs"].as_i64().unwrap()).await;}}for n in op["nodes"].as_array().unwrap(){if n["kind"]=="SEMANTIC_PROPOSAL"{let p=&n["payload"];crate::historical_retrieval::record(&self.db,crate::historical_retrieval::SemanticRecord{source_id:p["sourceId"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();}}let doc=crate::candidate_review::apply(&self.db,crate::candidate_review::Request{expected_revision:0,operation:serde_json::from_value(op).unwrap()},100).await.unwrap();serde_json::to_value(doc).unwrap()}
}
impl Drop for Fixture {fn drop(&mut self){let _=std::fs::remove_file(&self.path);}}
fn run(f:impl std::future::Future<Output=()>){tauri::async_runtime::block_on(f)}
fn req(id:&str,rev:i64,state:&str)->Advance {Advance{id:id.into(),source_id:"now".into(),expected_revision:Some(rev),state:state.into(),snapshot:Some(json!({"receipt":{"source":{"id":"now","text":"我留下今天的一段经历。"}},"presentation":{"experienceSaved":true}})),source_refs:vec!["now".into()],diagnostic:None}}
fn fb(id:&str,run:&str)->Feedback{Feedback{id:id.into(),run_id:Some(run.into()),candidate_id:None,revision_id:None,category:"NOT_MY_MEANING".into(),details:Some("反馈不是心理证据".into()),effect_event:None,selected_source_id:None,deny_relation:false}}

#[test]
fn pipeline_persists_outcome_without_provider_transport_bodies() {
    run(async {
        let mut fixture = Fixture::new().await;
        fixture.seed("privacy", json!({}), vec![]).await;
        let mut next = req("privacy", 0, "FAILED_NON_FATAL");
        let snapshot = next.snapshot.as_mut().unwrap();
        snapshot["semantic"] = json!({
            "trace": {
                "providerInput": {"messages": ["synthetic-private-prompt"]},
                "rawHttpResponse": "synthetic-private-response",
                "originalProviderOutput": "synthetic-private-output",
                "requestSubmitted": true,
                "validation": {"state": "INVALID"},
                "runtimeIdentity": {"ownedPid": 42}
            }
        });
        advance(&fixture.db, next).await.unwrap();
        fixture.restart().await;
        let stored: String = sqlx::query_scalar("SELECT snapshot FROM beta_runs WHERE id='privacy'")
            .fetch_one(fixture.db.pool()).await.unwrap();
        assert!(!stored.contains("synthetic-private-"));
        let decoded: Value = serde_json::from_str(&stored).unwrap();
        assert_eq!(decoded["receipt"]["source"]["text"], "我留下今天的一段经历。");
        assert_eq!(decoded["semantic"]["trace"]["validation"]["state"], "INVALID");
        assert_eq!(decoded["semantic"]["trace"]["runtimeIdentity"]["ownedPid"], 42);
        assert_eq!(decoded["semantic"]["trace"]["requestSubmitted"], true);
        fixture.db.pool().close().await;
    });
}
#[test]fn schema10_to11_upgrade_preserves_existing_data_and_survives_restart(){run(async{
    let dir=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task032");
    std::fs::create_dir_all(&dir).unwrap();
    let path=dir.join(format!("upgrade-{}-{}.sqlite",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let db=Fixture::open(&path).await;
    for migration in crate::migrations().into_iter().take(10){sqlx::raw_sql(migration.sql).execute(db.pool()).await.unwrap();}
    sqlx::query("CREATE TABLE _sqlx_migrations(version INTEGER PRIMARY KEY,success BOOLEAN NOT NULL)").execute(db.pool()).await.unwrap();
    for version in 1..=10{sqlx::query("INSERT INTO _sqlx_migrations VALUES(?,true)").bind(version).execute(db.pool()).await.unwrap();}
    sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('owner','Schema 10 synthetic fixture',1)").execute(db.pool()).await.unwrap();
    sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES('kept','owner','迁移前的合成经历。',2)").execute(db.pool()).await.unwrap();
    let migration=crate::migrations().into_iter().nth(10).unwrap();
    sqlx::raw_sql(migration.sql).execute(db.pool()).await.unwrap();
    sqlx::query("INSERT INTO _sqlx_migrations VALUES(11,true)").execute(db.pool()).await.unwrap();
    db.pool().close().await;
    let reopened=Fixture::open(&path).await;
    let text:String=sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id='kept'").fetch_one(reopened.pool()).await.unwrap();
    let version:String=sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(reopened.pool()).await.unwrap();
    let workspace_count:i64=sqlx::query_scalar("SELECT count(*) FROM beta_runs").fetch_one(reopened.pool()).await.unwrap();
    assert_eq!(text,"迁移前的合成经历。");
    assert_eq!(version,"11");
    assert_eq!(workspace_count,0);
    reopened.pool().close().await;
    drop(reopened);
    drop(db);
    // SQLite's worker can release its final Windows handle just after Pool::close.
    // Retry only ERROR_SHARING_VIOLATION; all migration assertions above still apply.
    for attempt in 0..20 {
        match std::fs::remove_file(&path) {
            Ok(()) => break,
            Err(e) if cfg!(windows) && e.raw_os_error()==Some(32) && attempt<19 =>
                std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(e) => panic!("synthetic database cleanup failed: {e}"),
        }
    }
});}
#[test]fn candidate_ready_requires_actual_durable_candidate_for_this_raw_source(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;let mut r=req("r",0,"CANDIDATE_READY");r.snapshot=Some(json!({"durableCandidateId":"invented"}));assert!(advance(&f.db,r).await.is_err());let doc=f.publish().await;f.seed("valid",json!({}),vec![]).await;let id=doc["versions"][0]["candidateId"].as_str().unwrap();let mut r=req("valid",0,"CANDIDATE_READY");r.snapshot=Some(json!({"durableCandidateId":id}));advance(&f.db,r).await.unwrap();f.raw("unrelated","只是另一条无关记录。",300).await;advance(&f.db,Advance{id:"other".into(),source_id:"unrelated".into(),expected_revision:None,state:"SAVED".into(),snapshot:None,diagnostic:None,source_refs:vec![]}).await.unwrap();let mut other=req("other",0,"CANDIDATE_READY");other.source_id="unrelated".into();other.snapshot=Some(json!({"durableCandidateId":id}));assert!(advance(&f.db,other).await.is_err());});}
#[test]fn feedback_source_correction_uses_real_event_and_invalidates_durable_dependents(){run(async{let mut f=Fixture::new().await;f.publish().await;f.seed("r",json!({}),vec![]).await;f.raw("correction","当时不是害怕，是课程太多没有时间。",301).await;crate::historical_retrieval::correct(&f.db,crate::historical_retrieval::CorrectionRequest{source_id:"now".into(),correction_source_id:"correction".into(),target_kind:"INTERPRETATION".into()}).await.unwrap();let mut r=fb("f","r");r.effect_event=Some("source-correction:correction".into());feedback(&f.db,r).await.unwrap();f.restart().await;let v=load(&f.db,false).await.unwrap();assert_eq!(v["feedback"][0]["resolutionStatus"],"CORRECTION_LINKED");assert_eq!(v["runs"][0]["diagnostic"],"SOURCE_CORRECTED");let graph=serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap();assert!(graph["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="CANDIDATE").all(|n|n["validity"]!="CURRENT"));});}
#[test]fn edited_self_description_deletion_purges_associated_revision_feedback(){run(async{let mut f=Fixture::new().await;let doc=f.publish().await;let id=doc["versions"][0]["candidateId"].as_str().unwrap();crate::candidate_review::apply(&f.db,crate::candidate_review::Request{expected_revision:1,operation:serde_json::from_value(json!({"type":"review","candidateId":id,"version":1,"action":"ACCEPT"})).unwrap()},301).await.unwrap();let p=crate::self_model::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":{"type":"proposeCandidate","candidateId":id,"candidateVersion":2,"revisionType":"ADD"}})).unwrap(),302).await.unwrap();let p=serde_json::to_value(p).unwrap();let pid=p["proposals"][0]["id"].as_str().unwrap();let d=crate::self_model::apply(&f.db,serde_json::from_value(json!({"expectedRevision":1,"operation":{"type":"decide","proposalId":pid,"proposalVersion":1,"action":"EDIT_AND_AUTHORIZE","editedText":"独立自述：最近课程很满，我只接有时间做的额外工作。"}})).unwrap(),303).await.unwrap();let d=serde_json::to_value(d).unwrap();let sid=d["authoredSources"][0]["id"].as_str().unwrap();let mut r=fb("f","unused");r.run_id=None;r.revision_id=Some(pid.into());r.details=Some("独立自述：最近课程很满，我只接有时间做的额外工作。".into());feedback(&f.db,r).await.unwrap();crate::self_model::apply(&f.db,serde_json::from_value(json!({"expectedRevision":2,"operation":{"type":"deleteAuthoredSource","sourceId":sid}})).unwrap(),304).await.unwrap();f.restart().await;let v=load(&f.db,false).await.unwrap();assert!(v["feedback"][0]["userText"].is_null());assert_eq!(v["feedback"][0]["resolutionStatus"],"SOURCE_DELETED");assert!(!serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap().to_string().contains("独立自述：最近课程很满"));});}
#[test]fn developer_layer_classification_is_diagnostic_only(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;feedback(&f.db,fb("f","r")).await.unwrap();classify(&f.db,"f","COMPARISON").await.unwrap();assert!(classify(&f.db,"f","MODEL_ERROR").await.is_err());let v=load(&f.db,false).await.unwrap();assert_eq!(v["feedback"][0]["suspectedLayer"],"COMPARISON");assert_eq!(v["feedback"][0]["independentEvidence"],false);assert_eq!(v["trainingData"],false);});}
#[test]fn pending_restart_recovers_without_resubmitting_model_or_losing_raw(){run(async{let mut f=Fixture::new().await;f.seed("r",json!({"raw":"technical pending"}),vec![]).await;advance(&f.db,req("r",0,"SEMANTIC_PENDING")).await.unwrap();f.restart().await;let doc=load(&f.db,true).await.unwrap();assert_eq!(doc["runs"][0]["state"],"FAILED_NON_FATAL");assert_eq!(doc["runs"][0]["diagnostic"],"INTERRUPTED_RETRY_EXPLICITLY");let raw:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id='now'").fetch_one(f.db.pool()).await.unwrap();assert_eq!(raw,1);});}
#[test]fn cas_and_terminal_states_reject_late_worker_completion(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;assert!(advance(&f.db,req("r",2,"SEMANTIC_PENDING")).await.is_err());advance(&f.db,req("r",0,"FAILED_NON_FATAL")).await.unwrap();assert!(advance(&f.db,req("r",1,"CANDIDATE_READY")).await.is_err());assert_eq!(load(&f.db,false).await.unwrap()["runs"][0]["state"],"FAILED_NON_FATAL");});}
#[test]fn missing_raw_never_manufactures_a_successful_saved_job(){run(async{let f=Fixture::new().await;let mut r=req("r",0,"SAVED");r.expected_revision=None;r.source_id="missing".into();assert!(advance(&f.db,r).await.is_err());assert!(load(&f.db,false).await.unwrap()["runs"].as_array().unwrap().is_empty());});}
#[test]fn off_setting_is_durable_and_quality_feedback_is_not_evidence(){run(async{let mut f=Fixture::new().await;assert!(!set_enabled(&f.db,None).await.unwrap());set_enabled(&f.db,Some(true)).await.unwrap();f.seed("r",json!({}),vec![]).await;feedback(&f.db,fb("feedback","r")).await.unwrap();f.restart().await;assert!(set_enabled(&f.db,None).await.unwrap());let doc=load(&f.db,false).await.unwrap();assert_eq!(doc["feedback"][0]["suspectedLayer"],"UNKNOWN");assert_eq!(doc["feedback"][0]["independentEvidence"],false);assert_eq!(doc["trainingData"],false);assert!(serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap()["nodes"].as_array().unwrap().is_empty());});}
#[test]fn deleting_any_cited_history_purges_diagnostics_notes_and_survives_restart(){run(async{let mut f=Fixture::new().await;f.seed("r",json!({"retrieval":{"results":[{"source":{"raw":{"id":"past","text":"另一段过去的经历。"}}}]}}),vec![]).await;feedback(&f.db,fb("feedback","r")).await.unwrap();let repo=SqliteSelfModelRepository::new(f.db.clone());repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new("past").unwrap()).await.unwrap();f.restart().await;let doc=load(&f.db,false).await.unwrap();assert!(doc["runs"][0]["snapshot"].is_null());assert!(doc["feedback"][0]["userText"].is_null());assert_eq!(doc["feedback"][0]["resolutionStatus"],"SOURCE_DELETED");assert!(!doc.to_string().contains("另一段过去"));assert!(advance(&f.db,req("r",2,"COMPLETE")).await.is_err());});}
#[test]fn deletion_does_not_erase_unrelated_feedback(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;feedback(&f.db,fb("feedback","r")).await.unwrap();SqliteSelfModelRepository::new(f.db.clone()).delete_raw_user_turn(&crate::domain::RawUserTurnId::new("past").unwrap()).await.unwrap();let doc=load(&f.db,false).await.unwrap();assert_eq!(doc["feedback"][0]["userText"],"反馈不是心理证据");});}
#[test]fn deleted_source_cannot_be_reinserted_in_late_debug_trace(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;sqlx::query("DELETE FROM raw_user_turns WHERE id='past'").execute(f.db.pool()).await.unwrap();let mut r=req("r",0,"SEMANTIC_PENDING");r.snapshot=Some(json!({"history":{"sourceId":"past","text":"copy"}}));assert!(advance(&f.db,r).await.is_err());});}
#[test]fn minimized_export_omits_private_text_and_never_claims_anonymity(){run(async{let f=Fixture::new().await;f.seed("r",json!({"providerInput":"private text","originalProviderOutput":"private text"}),vec![]).await;feedback(&f.db,fb("f","r")).await.unwrap();let min=f.path.with_extension("min.json");export_to(&f.db,&min,false).await.unwrap();let v:Value=serde_json::from_slice(&std::fs::read(&min).unwrap()).unwrap();assert_eq!(v["privacy"],"REVIEW_BEFORE_SHARING");assert_eq!(v["anonymizationGuaranteed"],false);assert!(!v.to_string().contains("private text"));assert!(!v.to_string().contains("反馈不是心理证据"));assert!(!v.to_string().contains("providerInput"));assert!(export_to(&f.db,&min,true).await.is_err());std::fs::remove_file(min).unwrap();});}
#[test]fn full_explicit_export_includes_pipeline_and_durable_review_revision_chain(){run(async{let f=Fixture::new().await;f.seed("r",json!({"providerInput":"private local engineering sample"}),vec![]).await;let full=f.path.with_extension("full.json");export_to(&f.db,&full,true).await.unwrap();let v:Value=serde_json::from_slice(&std::fs::read(&full).unwrap()).unwrap();assert_eq!(v["mode"],"FULL_LOCAL_PRIVATE");assert_eq!(v["trainingData"],false);assert!(v["candidateReview"].is_object());assert!(v["selfModelRevision"].is_object());assert!(v.to_string().contains("private local engineering sample"));std::fs::remove_file(full).unwrap();});}
#[test]
fn exports_and_backups_preserve_history_onboarding_and_decision_versions() {
    run(async {
        let f = Fixture::new().await;
        f.seed("r", json!({"stage":"saved"}), vec![]).await;
        sqlx::raw_sql(
            "INSERT INTO decisions VALUES ('test-decision','owner',NULL,'I signed up for the evening class.',12);
             INSERT INTO decision_outcome_revisions VALUES
                ('test-decision',NULL,0,NULL,'2024-04-09',NULL,12),
                ('test-decision',NULL,1,'I signed up for the weekend class.','2024-04-09','I wanted more practice.',13);"
        ).execute(f.db.pool()).await.unwrap();
        let repo = SqliteSelfModelRepository::new(f.db.clone());
        let export = f.path.with_extension("portable.json");
        crate::application::export_user_data_to_path(&repo, &export, 99).await.unwrap();
        let saved: Value = serde_json::from_slice(&std::fs::read(&export).unwrap()).unwrap();
        assert_eq!(saved["formatVersion"], 11);
        assert_eq!(saved["sourceSchemaVersion"], 15);
        assert_eq!(saved["betaLoop"]["runs"][0]["id"], "r");
        assert_eq!(saved["onboarding"]["independentEvidence"], false);
        assert_eq!(saved["onboarding"]["storyCalibration"]["onboardingVersion"], 3);
        assert_eq!(saved["decisions"][0]["description"], "I signed up for the evening class.");
        assert_eq!(saved["decisionOutcomeRevisions"][1]["description"], "I signed up for the weekend class.");
        assert_eq!(saved["decisionOutcomeRevisions"][1]["userMeaning"], "I wanted more practice.");
        let backup = f.path.with_extension("backup.sqlite");
        crate::application::create_database_backup_to_path(&repo, &backup).await.unwrap();
        let restored = Fixture::open(&backup).await;
        assert_eq!(load(&restored, false).await.unwrap()["runs"][0]["id"], "r");
        let recovered = SqliteSelfModelRepository::new(restored.clone())
            .load_portable_user_data_snapshot().await.unwrap();
        assert_eq!(recovered.decision_outcome_revisions.unwrap().len(), 2);
        restored.pool().close().await;
        std::fs::remove_file(export).unwrap();
        std::fs::remove_file(backup).unwrap();
    });
}
#[test]fn disputed_relation_stales_dependents_not_raw_and_blocks_repackaging(){run(async{let mut f=Fixture::new().await;let doc=f.publish().await;let id=doc["nodes"].as_array().unwrap().iter().find(|n|n["kind"]=="CONNECTION").unwrap()["id"].as_str().unwrap();let operation=serde_json::from_value(json!({"type":"disputeConnection","nodeId":id,"details":"这两件事情完全不一样"})).unwrap();let changed=crate::candidate_review::apply(&f.db,crate::candidate_review::Request{expected_revision:1,operation},101).await.unwrap();let v=serde_json::to_value(changed).unwrap();assert!(v["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="RAW_SOURCE").all(|n|n["validity"]=="CURRENT"));assert!(v["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="CANDIDATE").all(|n|n["validity"]=="STALE"));f.restart().await;assert_eq!(serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap()["versions"][0]["validity"],"STALE");});}
#[test]fn candidate_feedback_correction_is_verified_and_restart_durable(){run(async{let mut f=Fixture::new().await;let doc=f.publish().await;let id=doc["versions"][0]["candidateId"].as_str().unwrap();let operation=serde_json::from_value(json!({"type":"review","candidateId":id,"version":1,"action":"CORRECT","details":"不是这个意思"})).unwrap();let next=crate::candidate_review::apply(&f.db,crate::candidate_review::Request{expected_revision:1,operation},102).await.unwrap();let next=serde_json::to_value(next).unwrap();let event=next["reviews"].as_array().unwrap().last().unwrap()["eventId"].as_str().unwrap();let mut r=fb("f","none");r.run_id=None;r.candidate_id=Some(id.into());r.effect_event=Some(event.into());feedback(&f.db,r).await.unwrap();f.restart().await;assert_eq!(load(&f.db,false).await.unwrap()["feedback"][0]["resolutionStatus"],"CORRECTION_LINKED");assert_eq!(serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().last().unwrap()["lifecycle"],"CORRECTED");});}
#[test]fn invented_effects_and_arbitrary_layers_cannot_claim_model_error(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;let mut r=fb("f","r");r.effect_event=Some("invented".into());assert!(feedback(&f.db,r).await.is_err());assert_eq!(category_layer("NOT_MY_MEANING"),Some("UNKNOWN"));assert_eq!(category_layer("GUESSED_REASON"),Some("UNKNOWN"));assert_eq!(category_layer("MODEL_ERROR"),None);});}
#[test]fn explicit_missing_source_enters_native_retrieval_but_is_not_evidence(){run(async{let f=Fixture::new().await;f.seed("r",json!({}),vec![]).await;let mut r=fb("miss","r");r.category="RETRIEVAL_MISS".into();r.selected_source_id=Some("past".into());feedback(&f.db,r).await.unwrap();let request=serde_json::from_value(json!({"currentExperienceId":"now","historyAllowed":true,"excludedSources":[],"excludedTopics":[],"selectionFeedbackId":"miss","topK":6})).unwrap();let result=crate::historical_retrieval::retrieve(&f.db,request).await.unwrap();assert!(result.results.iter().any(|h|h.source["raw"]["id"]=="past"));let graph=serde_json::to_value(crate::candidate_review::load(&f.db).await.unwrap()).unwrap();assert!(graph["nodes"].as_array().unwrap().is_empty());let forbidden=serde_json::from_value(json!({"currentExperienceId":"now","historyAllowed":true,"excludedSources":["past"],"excludedTopics":[],"selectionFeedbackId":"miss","topK":6})).unwrap();assert!(crate::historical_retrieval::retrieve(&f.db,forbidden).await.unwrap().results.is_empty());});}
#[test]fn explicit_denial_of_unpromoted_history_excludes_only_that_pair(){run(async{let f=Fixture::new().await;f.seed("r",json!({"comparison":{"sourceId":"past"}}),vec!["past".into()]).await;let mut r=fb("deny","r");r.category="SOURCES_DIFFER".into();r.selected_source_id=Some("past".into());r.deny_relation=true;feedback(&f.db,r).await.unwrap();let mut miss=fb("miss","r");miss.category="RETRIEVAL_MISS".into();miss.selected_source_id=Some("past".into());feedback(&f.db,miss).await.unwrap();let request=serde_json::from_value(json!({"currentExperienceId":"now","historyAllowed":true,"excludedSources":[],"excludedTopics":[],"selectionFeedbackId":"miss","topK":6})).unwrap();assert!(crate::historical_retrieval::retrieve(&f.db,request).await.unwrap().results.is_empty());assert!(crate::historical_retrieval::load_source(&f.db,"past").await.unwrap().is_some());});}
#[test]fn guarded_answer_is_never_relabelled_as_an_independent_volunteered_episode(){run(async{let f=Fixture::new().await;f.seed("r",json!({"semantic":{"intake":{"action":"CLARIFY"},"trace":{"guard":{"reason":"ALLOWED"}}}}),vec![]).await;let mut r=req("r",0,"CLARIFICATION_REQUIRED");r.snapshot=Some(json!({"semantic":{"intake":{"action":"CLARIFY"},"trace":{"guard":{"reason":"ALLOWED"}}}}));advance(&f.db,r).await.unwrap();f.raw("answer","主要是这学期没有时间。",120).await;link_answer(&f.db,"r","answer").await.unwrap();assert!(source_provenance(&f.db,"answer","USER_VOLUNTEERED",Some("new-episode".into())).await.is_err());let request=serde_json::from_value(json!({"currentExperienceId":"answer","historyAllowed":true,"excludedSources":[],"excludedTopics":[],"topK":6})).unwrap();let result=crate::historical_retrieval::retrieve(&f.db,request).await.unwrap();let current=result.current.unwrap();assert_eq!(current.source["origin"],"USER_CLARIFICATION");assert!(current.source["episodeId"].is_null());});}
#[test]fn optional_user_episode_grouping_does_not_use_record_count(){run(async{let f=Fixture::new().await;source_provenance(&f.db,"now","USER_VOLUNTEERED",Some("same-real-episode".into())).await.unwrap();source_provenance(&f.db,"past","USER_VOLUNTEERED",Some("same-real-episode".into())).await.unwrap();let request=serde_json::from_value(json!({"currentExperienceId":"now","historyAllowed":true,"excludedSources":[],"excludedTopics":[],"topK":6})).unwrap();let r=crate::historical_retrieval::retrieve(&f.db,request).await.unwrap();assert_eq!(r.current.unwrap().source["episodeId"],"same-real-episode");let mut conn=f.db.acquire_verified_connection().await.unwrap();let mut tx=conn.connection().begin().await.unwrap();assert!(check_source_provenance(&mut tx,&json!({"raw":{"id":"now"},"origin":"USER_VOLUNTEERED","episodeId":"manufactured-vote"})).await.is_err());});}
