use super::*;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::{future::Future, path::PathBuf};

fn run(f: impl Future<Output = ()>) {
    tauri::async_runtime::block_on(f);
}
struct Fixture {
    db: SharedSqlitePool,
    path: PathBuf,
}
impl Fixture {
    async fn new() -> Self {
        Self::version(10).await
    }
    async fn version(version: usize) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "nous-task027-{}-{nonce}.sqlite",
            std::process::id()
        ));
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        for m in crate::migrations().into_iter().take(version) {
            sqlx::raw_sql(m.sql).execute(&pool).await.unwrap();
        }
        sqlx::query("CREATE TABLE _sqlx_migrations(version BIGINT PRIMARY KEY,description TEXT,installed_on TEXT,success BOOLEAN,checksum BLOB,execution_time BIGINT)").execute(&pool).await.unwrap();
        for i in 1..=version {
            sqlx::query("INSERT INTO _sqlx_migrations VALUES(?,'fixture','now',1,X'00',0)")
                .bind(i as i64)
                .execute(&pool)
                .await
                .unwrap();
        }
        sqlx::query(
            "INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('self','Test',0)",
        )
        .execute(&pool)
        .await
        .unwrap();
        Self {
            db: SharedSqlitePool::from_test_pool(pool),
            path,
        }
    }
    async fn raw(&self, id: &str, text: &str, ms: i64) {
        sqlx::query(
            "INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,'self',?,?)",
        )
        .bind(id)
        .bind(text)
        .bind(ms)
        .execute(self.db.pool())
        .await
        .unwrap();
    }
    async fn semantic(&self, id: &str, kind: &str, meaning: &str) {
        let raw: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?")
            .bind(id)
            .fetch_one(self.db.pool())
            .await
            .unwrap();
        record(
            &self.db,
            SemanticRecord {
                source_id: id.into(),
                provider_identity: json!({"provider":"ENGINEERING_FIXTURE"}),
                wire: wire(id, &raw, kind, meaning),
            },
        )
        .await
        .unwrap();
    }
    async fn query(&self, id: &str) -> ResultSet {
        retrieve(&self.db, request(id)).await.unwrap()
    }
    async fn delete(&self, id: &str) {
        let repo = crate::persistence::SqliteSelfModelRepository::new(self.db.clone());
        repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new(id).unwrap())
            .await
            .unwrap();
    }
    async fn restart(&mut self) {
        self.db.pool().close().await;
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&self.path)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        self.db = SharedSqlitePool::from_test_pool(pool);
    }
    async fn close(self) {
        self.db.pool().close().await;
        drop(self.db);
        for attempt in 0..30 {
            match std::fs::remove_file(&self.path) {
                Ok(()) => return,
                Err(e) if e.raw_os_error() == Some(32) && attempt < 29 => {
                    std::thread::sleep(std::time::Duration::from_millis(10))
                }
                Err(e) => panic!("Disposable DB cleanup failed: {e}"),
            }
        }
    }
}
fn wire(id: &str, raw: &str, kind: &str, meaning: &str) -> Value {
    json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[{"id":"m1","kind":kind,"perspective":"user","modality":"reported","meaning":meaning,"support":{"sourceTurnId":id,"excerpt":raw}}],"unknowns":[]})
}

// Task053 research bridge: the snapshots are produced through the same native
// source, semantic, correction and deletion operations as the application.
// This test is the only writer; the browser reads its synthetic JSON receipt.
async fn task053_snapshot(db: &SharedSqlitePool, ids: &[String]) -> Value {
    let materials = living_materials(db).await.unwrap();
    let live: std::collections::HashSet<String> = materials.iter()
        .filter_map(|m| m["source"]["id"].as_str().map(str::to_owned)).collect();
    let mut active = Vec::new();
    for id in ids {
        if live.contains(id) && load_source(db,id).await.unwrap().is_some() { active.push(id.clone()); }
    }
    let mut c = db.acquire_verified_connection().await.unwrap();
    let mut tx = (**c.connection()).begin().await.unwrap();
    let mut records = serde_json::Map::new();
    for id in active {
        records.insert(id.clone(), serde_json::to_value(history(&mut tx,&id).await.unwrap()).unwrap());
    }
    let mut states = serde_json::Map::new();
    for id in ids {
        let state:Option<String> = sqlx::query_scalar("SELECT state FROM history_semantics WHERE source_id=?")
            .bind(id).fetch_optional(&mut *tx).await.unwrap();
        states.insert(id.clone(), serde_json::json!(state.unwrap_or_else(||"MISSING".into())));
    }
    tx.commit().await.unwrap();
    serde_json::json!({"records":records,"states":states})
}

#[test]
fn task053_native_source_lifecycle_research_receipt() {
    run(async {
        let f=Fixture::version(14).await;
        let repo=crate::persistence::SqliteSelfModelRepository::new(f.db.clone());
        let data:Value=serde_json::from_str(include_str!("../../experiments/mind-mirror-philosophy-v0/lab_fixtures.json")).unwrap();
        let mut ids=Vec::<String>::new();
        for r in data["records"].as_array().unwrap() {
            let id=r["id"].as_str().unwrap(); let raw=r["raw"].as_str().unwrap();
            let turn=crate::domain::RawUserTurn::new(
                crate::domain::RawUserTurnId::new(id).unwrap(),
                crate::domain::SelfSubjectId::new("self").unwrap(),raw,r["submittedAtMs"].as_i64().unwrap()).unwrap();
            repo.create_raw_user_turn_atomic(&turn,None).await.unwrap();
            let item=serde_json::json!({"id":"item-1","kind":r["itemKind"],"perspective":r["perspective"],
                "modality":r["wireModality"],"meaning":r["meaning"],
                "support":{"sourceTurnId":id,"excerpt":raw}});
            record(&f.db,SemanticRecord{source_id:id.into(),provider_identity:serde_json::json!({"provider":"TASK053_SYNTHETIC"}),
                wire:serde_json::json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[item],"unknowns":[]})}).await.unwrap();
            ids.push(id.into());
        }
        assert_eq!(load_source(&f.db,"task053-r2").await.unwrap().unwrap()["id"],"task053-r2");
        let mut stages=serde_json::Map::new();
        stages.insert("before".into(),task053_snapshot(&f.db,&ids).await);

        let new=crate::domain::RawUserTurn::new(crate::domain::RawUserTurnId::new("task053-new").unwrap(),
            crate::domain::SelfSubjectId::new("self").unwrap(),"A new synthetic source",1760000000000).unwrap();
        repo.create_raw_user_turn_atomic(&new,None).await.unwrap();
        assert!(load_source(&f.db,"task053-new").await.unwrap().is_some());
        ids.push("task053-new".into());
        stages.insert("afterCreate".into(),task053_snapshot(&f.db,&ids).await);

        let correction=crate::domain::RawUserTurn::new(crate::domain::RawUserTurnId::new("task053-correct-r2").unwrap(),
            crate::domain::SelfSubjectId::new("self").unwrap(),"I correct the synthetic previous source",1760000000001).unwrap();
        repo.create_raw_user_turn_atomic(&correction,None).await.unwrap();
        correct(&f.db,CorrectionRequest{source_id:"task053-r2".into(),correction_source_id:"task053-correct-r2".into(),target_kind:"SOURCE".into()}).await.unwrap();
        assert!(load_source(&f.db,"task053-r2").await.unwrap().is_none());
        stages.insert("afterCorrect".into(),task053_snapshot(&f.db,&ids).await);

        repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new("task053-r4").unwrap()).await.unwrap();
        assert!(load_source(&f.db,"task053-r4").await.unwrap().is_none());
        stages.insert("afterDelete".into(),task053_snapshot(&f.db,&ids).await);

        let revocation=crate::domain::RawUserTurn::new(crate::domain::RawUserTurnId::new("task053-revoke-r6").unwrap(),
            crate::domain::SelfSubjectId::new("self").unwrap(),"I withdraw the synthetic interpretation",1760000000002).unwrap();
        repo.create_raw_user_turn_atomic(&revocation,None).await.unwrap();
        correct(&f.db,CorrectionRequest{source_id:"task053-r6".into(),correction_source_id:"task053-revoke-r6".into(),target_kind:"INTERPRETATION".into()}).await.unwrap();
        assert!(load_source(&f.db,"task053-r6").await.unwrap().is_none());
        stages.insert("afterRevoke".into(),task053_snapshot(&f.db,&ids).await);

        let r8=&data["records"].as_array().unwrap()[7];
        let raw=r8["raw"].as_str().unwrap();
        record(&f.db,SemanticRecord{source_id:"task053-r8".into(),provider_identity:serde_json::json!({"provider":"TASK053_SYNTHETIC_REPLACEMENT"}),
            wire:serde_json::json!({"sourceTurnId":"task053-r8","recommendedInteractionAction":"NO_QUESTION","unknowns":[],
                "items":[{"id":"item-1","kind":"opinion","perspective":"user","modality":"reported",
                "meaning":"Updated synthetic interpretation awaiting annotation review","support":{"sourceTurnId":"task053-r8","excerpt":raw}}]})}).await.unwrap();
        stages.insert("afterReplace".into(),task053_snapshot(&f.db,&ids).await);
        assert_eq!(stages["afterReplace"]["records"]["task053-r8"]["semanticRevision"],2);
        let integrity:String=sqlx::query_scalar("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap();
        assert_eq!(integrity,"ok");
        let fk:i64=sqlx::query_scalar("SELECT count(*) FROM pragma_foreign_key_check").fetch_one(f.db.pool()).await.unwrap();
        assert_eq!(fk,0);

        if let Ok(raw_path)=std::env::var("NOUS_TASK053_NATIVE_OUT") {
            let project=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize().unwrap();
            let root=project.join("experiments/mind-mirror-philosophy-v0/work/task053");
            std::fs::create_dir_all(&root).unwrap();
            let root=root.canonicalize().unwrap();
            let path=std::path::PathBuf::from(raw_path);
            assert_eq!(path.file_name().unwrap(),"native-snapshots.json");
            assert_eq!(path.parent().unwrap().canonicalize().unwrap(),root);
            assert!(root.starts_with(project));
            if path.exists() {assert!(!path.symlink_metadata().unwrap().file_type().is_symlink());}
            std::fs::write(path,serde_json::to_vec_pretty(&serde_json::json!({"fixture":"task053-synthetic-only","schema":14,"stages":stages})).unwrap()).unwrap();
        }
        drop(repo);
        f.close().await;
    });
}
#[test]
fn task054_live_native_source_invalidation_and_restart() {
    run(async {
        let mut f=Fixture::version(14).await;
        let initial=crate::mind_mirror_research::load(&f.db).await.unwrap();
        assert!(initial["sources"].as_array().unwrap().is_empty());
        crate::mind_mirror_research::seed(&f.db).await.unwrap();
        assert_eq!(crate::mind_mirror_research::load(&f.db).await.unwrap()["sources"].as_array().unwrap().len(),8);
        assert!(crate::mind_mirror_research::seed(&f.db).await.is_err());
        crate::mind_mirror_research::change(&f.db,"correct").await.unwrap();
        assert!(!crate::mind_mirror_research::load(&f.db).await.unwrap()["sources"].as_array().unwrap().iter().any(|s|s["id"]=="task053-r2"));
        f.restart().await;
        assert!(!crate::mind_mirror_research::load(&f.db).await.unwrap()["sources"].as_array().unwrap().iter().any(|s|s["id"]=="task053-r2"));
        crate::mind_mirror_research::change(&f.db,"delete").await.unwrap();
        crate::mind_mirror_research::change(&f.db,"revoke").await.unwrap();
        crate::mind_mirror_research::change(&f.db,"replace").await.unwrap();
        let sources=crate::mind_mirror_research::load(&f.db).await.unwrap()["sources"].as_array().unwrap().clone();
        for id in ["task053-r2","task053-r4","task053-r6","task053-r8"] { assert!(!sources.iter().any(|s|s["id"]==id)); }
        assert!(crate::mind_mirror_research::change(&f.db,"unknown").await.is_err());
        let model_revision:i64=sqlx::query_scalar("SELECT revision FROM self_model_revision_workspace WHERE id=1").fetch_one(f.db.pool()).await.unwrap();
        let model_document:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace WHERE id=1").fetch_one(f.db.pool()).await.unwrap();
        assert_eq!(model_revision,0);
        assert!(serde_json::from_str::<Value>(&model_document).unwrap()["versions"].as_array().unwrap().is_empty());
        let integrity:String=sqlx::query_scalar("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap();assert_eq!(integrity,"ok");
        f.close().await;
    });
}
#[test]
fn task055_native_retrieval_relations_invalidate_after_formal_changes(){run(async {
 let mut f=Fixture::version(14).await;
 crate::mind_mirror_research::seed(&f.db).await.unwrap();
 let started=std::time::Instant::now();
 let before=crate::native_relations::discover(&f.db).await.unwrap();
 let counts=before["candidates"].as_array().unwrap().iter().fold(std::collections::BTreeMap::<String,usize>::new(),|mut m,c|{*m.entry(c["kind"].as_str().unwrap().into()).or_default()+=1;m});
 println!("Task055 synthetic retrieval: {} propositions, {:?}, {} ms; diagnostics: {}",before["propositions"].as_array().unwrap().len(),counts,started.elapsed().as_millis(),before["diagnostics"]);
 assert!(!before["candidates"].as_array().unwrap().is_empty(),"FTS/structured retrieval must not reject every pair");
 assert!(before["candidates"].as_array().unwrap().iter().any(|c|c["kind"]=="EXPLICIT_REVISION"),"known scoped revision must survive retrieval and reasoning");
 for op in ["correct","delete","revoke","replace"]{crate::mind_mirror_research::change(&f.db,op).await.unwrap();}
 f.restart().await;
 let after=crate::native_relations::discover(&f.db).await.unwrap();
 for c in after["candidates"].as_array().unwrap(){for p in c["sources"].as_array().unwrap(){assert!(!["task053-r2","task053-r4","task053-r6"].contains(&p["sourceId"].as_str().unwrap()));if p["sourceId"]=="task053-r8"{assert_eq!(p["revision"],2);assert!(p["propositionKey"].is_null());}}}
 assert_eq!(after["selfModelWrites"],false);
 let model_revision:i64=sqlx::query_scalar("SELECT revision FROM self_model_revision_workspace WHERE id=1").fetch_one(f.db.pool()).await.unwrap();assert_eq!(model_revision,0);
 let integrity:String=sqlx::query_scalar("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap();assert_eq!(integrity,"ok");
 let fk:i64=sqlx::query_scalar("SELECT count(*) FROM pragma_foreign_key_check").fetch_one(f.db.pool()).await.unwrap();assert_eq!(fk,0);
 println!("Task055 after four formal mutations and restart: {} candidates; SM revision 0; integrity ok; FK 0",after["candidates"].as_array().unwrap().len());
 f.close().await;
});}
#[test]
fn task055_retrieval_gaps_and_missing_representation_are_distinct(){run(async {
 let f=Fixture::version(14).await;
 assert!(crate::native_relations::discover(&f.db).await.unwrap()["candidates"].as_array().unwrap().is_empty());
 f.raw("ordinary","I value time for reflection.",1).await;
 f.semantic("ordinary","opinion","I value time for reflection.").await;
 let isolated=crate::native_relations::discover(&f.db).await.unwrap();
 assert_eq!(isolated["diagnostics"][0]["stage"],"RETRIEVAL_FAILURE");
 assert!(isolated["propositions"][0]["propositionKey"].is_null());
 f.raw("related","I protect time for reflection.",2).await;
 f.semantic("related","opinion","I protect time for reflection.").await;
 let recalled=crate::native_relations::discover(&f.db).await.unwrap();
 assert!(!recalled["candidates"].as_array().unwrap().is_empty());
 for c in recalled["candidates"].as_array().unwrap(){assert_eq!(c["kind"],"NO_RELIABLE_RELATION");assert_eq!(c["stage"],"PROPOSITION_REPRESENTATION_FAILURE");}
 println!("Task055 new natural family: recall succeeds for reflection pair; proposition identity remains UNKNOWN (not same belief). Single source: retrieval gap, not a reasoning error.");
 f.close().await;
});}
fn request(id: &str) -> Request {
    Request {
        current_experience_id: id.into(),
        history_allowed: true,
        excluded_sources: vec![],
        excluded_topics: vec![],
        from_ms: None,
        to_ms: None,
        selection_feedback_id: None,
        explicit_reference: None,
        top_k: Some(6),
    }
}

#[test]
fn living_materials_are_read_only_and_exclude_corrected_deleted_or_stale_sources() {
    run(async {
        let f=Fixture::version(13).await;
        f.raw("thought","I think I need time.",1).await;
        f.semantic("thought","thought","I need time").await;
        let first=living_materials(&f.db).await.unwrap();
        assert_eq!(first.len(),1);assert_eq!(first[0]["source"]["id"],"thought");
        f.raw("revision","I meant time for this project only.",2).await;
        correct(&f.db,CorrectionRequest{source_id:"thought".into(),correction_source_id:"revision".into(),target_kind:"SOURCE".into()}).await.unwrap();
        assert!(living_materials(&f.db).await.unwrap().is_empty());
        f.raw("opinion","I think this plan is useful.",3).await;
        f.semantic("opinion","opinion","This plan is useful").await;
        assert_eq!(living_materials(&f.db).await.unwrap().len(),1);
        f.delete("opinion").await;
        assert!(living_materials(&f.db).await.unwrap().is_empty());
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM evidence_links").fetch_one(f.db.pool()).await.unwrap(),0);
        f.close().await;
    });
}
fn ids(r: &ResultSet) -> Vec<&str> {
    r.results
        .iter()
        .map(|h| h.source["raw"]["id"].as_str().unwrap())
        .collect()
}

#[test]
fn created_raw_source_enters_transactional_queue_and_retrieval() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I cancelled a running plan", 1).await;
        f.raw("now", "I cancelled my running plan", 2).await;
        assert_eq!(ids(&f.query("now").await), vec!["past"]);
        f.close().await;
    });
}
#[test]
fn structured_meaning_bridges_no_shared_raw_words() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I stayed inside all afternoon", 1).await;
        f.semantic(
            "past",
            "reflection",
            "abandoned exercise after schedule change",
        )
        .await;
        f.raw("now", "日程一变，今天也没去锻炼", 2).await;
        f.semantic(
            "now",
            "reflection",
            "abandoned exercise after schedule change",
        )
        .await;
        let r = f.query("now").await;
        assert_eq!(ids(&r), vec!["past"]);
        assert!(r.results[0]
            .signals
            .iter()
            .any(|s| s.starts_with("STRUCTURED_OVERLAP")));
        f.close().await;
    });
}
#[test]
fn older_relevant_beats_recent_irrelevant() {
    run(async {
        let f = Fixture::new().await;
        f.raw("old", "I declined a high pressure work opportunity", 1)
            .await;
        f.raw("recent", "The orange tree is flowering", 900).await;
        f.raw(
            "now",
            "I declined another high pressure work opportunity",
            1000,
        )
        .await;
        assert_eq!(ids(&f.query("now").await)[0], "old");
        f.close().await;
    });
}
#[test]
fn context_difference_is_retained_as_candidate_not_pattern() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I accepted a work opportunity while healthy", 1)
            .await;
        f.semantic("past", "decision", "accepted opportunity while healthy")
            .await;
        f.raw(
            "now",
            "I declined a work opportunity because I am recovering",
            2,
        )
        .await;
        f.semantic("now", "decision", "declined opportunity during recovery")
            .await;
        let r = f.query("now").await;
        assert_eq!(r.results[0].lane, "CONTRAST_OPPORTUNITY");
        assert!(r.results[0].source["raw"]["text"]
            .as_str()
            .unwrap()
            .contains("healthy"));
        assert_eq!(r.trace["evidenceRole"], "UNASSESSED");
        f.close().await;
    });
}
#[test]
fn contrast_lane_survives_similar_history_crowding() {
    run(async {
        let f = Fixture::new().await;
        for i in 0..12 {
            let id = format!("sim{i}");
            f.raw(&id, "I declined a high pressure work opportunity", i)
                .await;
            f.semantic(&id, "decision", "declined high pressure work opportunity")
                .await;
        }
        f.raw("contrast", "I accepted a demanding job offer", 1)
            .await;
        f.semantic("contrast", "decision", "accepted work opportunity")
            .await;
        f.raw("now", "I declined a high pressure work opportunity", 99)
            .await;
        f.semantic("now", "decision", "declined high pressure work opportunity")
            .await;
        let r = f.query("now").await;
        assert_eq!(r.results.len(), 6);
        assert!(ids(&r).contains(&"contrast"));
        f.close().await;
    });
}
#[test]
fn explicit_previous_year_reference_boosts_relevant_capture_window() {
    run(async {
        let f = Fixture::new().await;
        f.raw("z-year", "I declined a work opportunity", 0).await;
        f.raw("a-recent", "I declined a work opportunity", 360 * 86400000)
            .await;
        f.raw(
            "now",
            "Last year I declined a work opportunity; this reminds me of it",
            365 * 86400000,
        )
        .await;
        let r = f.query("now").await;
        assert_eq!(ids(&r)[0], "z-year");
        assert!(r.results[0]
            .signals
            .contains(&"PREVIOUS_YEAR_CAPTURE_WINDOW_NOT_EVENT_DATE".into()));
        f.close().await;
    });
}
#[test]
fn caller_invented_explicit_reference_is_not_used() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "running plan", 1).await;
        f.raw("now", "running plan", 2).await;
        let mut q = request("now");
        q.explicit_reference = Some("unspoken past".into());
        let r = retrieve(&f.db, q).await.unwrap();
        assert!(!r.results[0]
            .signals
            .contains(&"EXPLICIT_HISTORICAL_INTENT".into()));
        f.close().await;
    });
}
#[test]
fn scope_restriction_filters_work_before_materializing_raw() {
    run(async {
        let f = Fixture::new().await;
        f.raw("work", "I declined work to get enough sleep", 1)
            .await;
        f.raw("sleep", "I changed my sleep schedule", 2).await;
        f.raw("now", "睡眠安排又变了，别翻以前工作上的事。", 3)
            .await;
        let r = f.query("now").await;
        assert!(!ids(&r).contains(&"work"));
        assert!(ids(&r).contains(&"sleep"));
        f.close().await;
    });
}
#[test]
fn explicit_excluded_source_and_time_scope_are_respected() {
    run(async {
        let f = Fixture::new().await;
        f.raw("a", "running plan", 1).await;
        f.raw("b", "running plan", 2).await;
        f.raw("c", "running plan", 3).await;
        f.raw("now", "running plan", 4).await;
        let mut q = request("now");
        q.excluded_sources = vec!["b".into()];
        q.from_ms = Some(2);
        let r = retrieve(&f.db, q).await.unwrap();
        assert_eq!(ids(&r), vec!["c"]);
        f.close().await;
    });
}
#[test]
fn no_history_permission_skips_index_and_payload() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "running plan", 1).await;
        f.raw("now", "running plan", 2).await;
        let mut q = request("now");
        q.history_allowed = false;
        let r = retrieve(&f.db, q).await.unwrap();
        assert_eq!(r.status, "HISTORY_NOT_ALLOWED");
        assert!(r.current.is_none());
        assert!(r.results.is_empty());
        f.close().await;
    });
}
#[test]
fn semantic_update_transactionally_replaces_old_features() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I stayed home", 1).await;
        f.semantic("past", "thought", "running exercise").await;
        f.semantic("past", "thought", "exam school").await;
        f.raw("now", "running exercise", 2).await;
        assert!(f.query("now").await.results.is_empty());
        f.raw("study", "exam school", 3).await;
        assert_eq!(ids(&f.query("study").await), vec!["past"]);
        f.close().await;
    });
}
#[test]
fn stale_interpretation_does_not_return_as_normal_evidence() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I stayed inside", 1).await;
        f.semantic("past", "thought", "running exercise").await;
        let mut c = f.db.acquire_verified_connection().await.unwrap();
        let mut tx = (**c.connection())
            .begin_with("BEGIN IMMEDIATE")
            .await
            .unwrap();
        reconcile_graph(&mut tx,&json!({"nodes":[{"kind":"SEMANTIC_PROPOSAL","validity":"STALE","payload":{"sourceId":"past"}}]})).await.unwrap();
        tx.commit().await.unwrap();
        drop(c);
        f.raw("now", "running exercise", 2).await;
        assert!(f.query("now").await.results.is_empty());
        assert!(record(
            &f.db,
            SemanticRecord {
                source_id: "past".into(),
                wire: wire("past", "I stayed inside", "thought", "running exercise"),
                provider_identity: json!({})
            }
        )
        .await
        .is_err());
        f.close().await;
    });
}
#[test]
fn raw_correction_quarantines_index_without_destroying_original() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "running exercise", 1).await;
        let mut c = f.db.acquire_verified_connection().await.unwrap();
        let mut tx = (**c.connection())
            .begin_with("BEGIN IMMEDIATE")
            .await
            .unwrap();
        reconcile_graph(&mut tx,&json!({"nodes":[{"kind":"RAW_SOURCE","validity":"STALE","payload":{"raw":{"id":"past"}}}]})).await.unwrap();
        tx.commit().await.unwrap();
        drop(c);
        f.raw("now", "running exercise", 2).await;
        assert!(f.query("now").await.results.is_empty());
        let text: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id='past'")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(text, "running exercise");
        f.close().await;
    });
}
#[test]
fn deleted_source_clears_fts_features_semantics_and_queue() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "uniquesecret running exercise", 1).await;
        f.semantic("past", "thought", "uniquesecret running exercise")
            .await;
        f.delete("past").await;
        f.raw("now", "uniquesecret running exercise", 2).await;
        let r = f.query("now").await;
        assert!(r.results.is_empty());
        for table in [
            "history_documents",
            "history_semantics",
            "history_features",
            "history_index_queue",
        ] {
            let n: i64 = sqlx::query_scalar(&format!(
                "SELECT count(*) FROM {table} WHERE source_id='past'"
            ))
            .fetch_one(f.db.pool())
            .await
            .unwrap();
            assert_eq!(n, 0);
        }
        f.close().await;
    });
}
#[test]
fn deleted_text_is_absent_from_export() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "secretdelete exercise", 1).await;
        f.semantic("past", "reflection", "secretdelete exercise")
            .await;
        f.delete("past").await;
        let mut c = f.db.acquire_verified_connection().await.unwrap();
        let mut tx = (**c.connection()).begin().await.unwrap();
        let x = export(&mut tx).await.unwrap().unwrap();
        assert!(!x.to_string().contains("secretdelete"));
        tx.commit().await.unwrap();
        drop(c);
        f.close().await;
    });
}
#[test]
fn no_reasonable_history_returns_no_relevant_history() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "The mango tree flowered", 1).await;
        f.raw("now", "I declined a work opportunity", 2).await;
        assert_eq!(f.query("now").await.status, "NO_RELEVANT_HISTORY");
        f.close().await;
    });
}
#[test]
fn system_candidates_and_self_model_are_not_search_sources() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "The mango tree flowered", 1).await;
        f.raw("now", "stable personality pattern", 2).await;
        let r = f.query("now").await;
        assert!(r.results.is_empty());
        assert_eq!(r.trace["selfModelUsed"], false);
        let before: String = sqlx::query_scalar("SELECT document FROM candidate_review_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        f.query("now").await;
        let after: String = sqlx::query_scalar("SELECT document FROM candidate_review_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(before, after);
        f.close().await;
    });
}
#[test]
fn restarted_index_and_semantic_provenance_remain_consistent() {
    run(async {
        let mut f = Fixture::new().await;
        f.raw("past", "I stayed indoors", 1).await;
        f.semantic("past", "reflection", "exercise schedule changed")
            .await;
        f.raw("now", "exercise schedule changed", 2).await;
        let r = f.query("now").await;
        f.restart().await;
        let next = f.query("now").await;
        assert_eq!(ids(&r), ids(&next));
        assert_eq!(r.results[0].semantic, next.results[0].semantic);
        f.close().await;
    });
}
#[test]
fn invalid_schema_and_action_do_not_enter_semantic_index() {
    run(async {
        let f = Fixture::new().await;
        f.raw("now", "I ran outside", 2).await;
        for v in [
            json!({"sourceTurnId":"now","unexpected":true}),
            json!({"sourceTurnId":"now","recommendedInteractionAction":"NO_QUESTION","clarification":{}}),
            wire("now", "unspoken cause", "reason", "fear"),
        ] {
            assert!(record(
                &f.db,
                SemanticRecord {
                    source_id: "now".into(),
                    wire: v,
                    provider_identity: json!({})
                }
            )
            .await
            .is_err());
        }
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM history_semantics")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(n, 0);
        assert_eq!(f.query("now").await.index_state, "READY");
        f.close().await;
    });
}
#[test]
fn provider_failure_leaves_raw_saved_and_indexable() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "running exercise", 1).await;
        f.raw("now", "running exercise", 2).await;
        assert_eq!(ids(&f.query("now").await), vec!["past"]);
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(n, 2);
        f.close().await;
    });
}
#[test]
fn punctuation_and_cjk_are_safe_without_fts_query_injection() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "今天跑步了", 1).await;
        f.raw("now", "跑步 \" OR NOT NEAR ( * ", 2).await;
        assert_eq!(ids(&f.query("now").await), vec!["past"]);
        f.close().await;
    });
}
#[test]
fn saved_correction_invalidates_interpretation_before_any_candidate_exists() {
    run(async {
        let mut f = Fixture::new().await;
        f.raw("past", "I stayed inside", 1).await;
        f.semantic("past", "thought", "exercise schedule").await;
        f.raw(
            "correction",
            "That interpretation is wrong; I was studying",
            2,
        )
        .await;
        correct(
            &f.db,
            CorrectionRequest {
                source_id: "past".into(),
                correction_source_id: "correction".into(),
                target_kind: "INTERPRETATION".into(),
            },
        )
        .await
        .unwrap();
        f.restart().await;
        f.raw("now", "exercise schedule", 3).await;
        assert!(f.query("now").await.results.is_empty());
        let n: i64 =
            sqlx::query_scalar("SELECT count(*) FROM history_corrections WHERE target_id='past'")
                .fetch_one(f.db.pool())
                .await
                .unwrap();
        assert_eq!(n, 1);
        f.close().await;
    });
}
#[test]
fn correction_requires_real_saved_user_words_not_provider_permission() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "exercise schedule", 1).await;
        assert!(correct(
            &f.db,
            CorrectionRequest {
                source_id: "past".into(),
                correction_source_id: "invented".into(),
                target_kind: "SOURCE".into()
            }
        )
        .await
        .is_err());
        f.raw("now", "exercise schedule", 3).await;
        assert_eq!(ids(&f.query("now").await), vec!["past"]);
        f.close().await;
    });
}
#[test]
fn export_and_backup_include_valid_provenance_and_derived_index() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I stayed inside", 1).await;
        f.semantic("past", "reflection", "exercise schedule changed")
            .await;
        f.raw("now", "exercise schedule changed", 2).await;
        f.query("now").await;
        let repo = crate::persistence::SqliteSelfModelRepository::new(f.db.clone());
        let exported = f.path.with_extension("export.json");
        crate::application::export_user_data_to_path(&repo, &exported, 99)
            .await
            .unwrap();
        let j: Value = serde_json::from_slice(&std::fs::read(&exported).unwrap()).unwrap();
        std::fs::remove_file(exported).unwrap();
        assert_eq!(j["sourceSchemaVersion"], 10);
        assert_eq!(j["formatVersion"], 6);
        assert_eq!(
            j["historicalRetrieval"]["indexRebuildRequiredOnImport"],
            true
        );
        assert_eq!(
            j["historicalRetrieval"]["proposals"][0]["authority"],
            "UNCONFIRMED"
        );
        let backup = f.path.with_extension("backup.sqlite");
        crate::application::create_database_backup_to_path(&repo, &backup)
            .await
            .unwrap();
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&backup)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let n: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM history_fts WHERE history_fts MATCH 'exercise'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(n, 2);
        pool.close().await;
        drop(pool);
        for _ in 0..30 {
            if std::fs::remove_file(&backup).is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!backup.exists());
        drop(repo);
        f.close().await;
    });
}
#[test]
fn migration9_to10_preserves_raw_and_all_prior_workspace_history() {
    run(async {
        let f = Fixture::version(9).await;
        f.raw("past", "A lived experience", 1).await;
        let cr: String = sqlx::query_scalar("SELECT document FROM candidate_review_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        let sm: String = sqlx::query_scalar("SELECT document FROM self_model_revision_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        sqlx::raw_sql(crate::migrations()[9].sql)
            .execute(f.db.pool())
            .await
            .unwrap();
        // Actual 9->10 migration leaves established objects and history untouched.
        assert_eq!(
            sqlx::query_scalar::<_, String>("SELECT document FROM candidate_review_workspace")
                .fetch_one(f.db.pool())
                .await
                .unwrap(),
            cr
        );
        assert_eq!(
            sqlx::query_scalar::<_, String>("SELECT document FROM self_model_revision_workspace")
                .fetch_one(f.db.pool())
                .await
                .unwrap(),
            sm
        );
        assert_eq!(
            sqlx::query_scalar::<_, String>("SELECT text FROM raw_user_turns WHERE id='past'")
                .fetch_one(f.db.pool())
                .await
                .unwrap(),
            "A lived experience"
        );
        f.close().await;
    });
}
#[test]
fn queued_index_is_not_misreported_as_no_history() {
    run(async {
        let f = Fixture::new().await;
        for i in 0..600 {
            f.raw(&format!("a{i:04}"), "mango tree", i).await;
        }
        f.raw("now", "unrelated galaxies", 1000).await;
        let r = f.query("now").await;
        assert_eq!(r.status, "INDEX_BUILDING");
        assert!(r.pending > 0);
        assert_eq!(pump(&f.db).await.unwrap(), 0);
        assert_eq!(f.query("now").await.status, "NO_RELEVANT_HISTORY");
        f.close().await;
    });
}
#[test]
fn isolated_100_1k_10k_performance_sanity() {
    run(async {
        let mut measurements = vec![];
        for n in [100, 1000, 10000] {
            let f = Fixture::new().await;
            let start = Instant::now();
            let mut tx = f.db.pool().begin().await.unwrap();
            for i in 0..n {
                let text = if i % 40 == 0 {
                    "I declined a work opportunity under pressure".to_string()
                } else {
                    format!("ordinary fragment fruit{i} marker{i}")
                };
                sqlx::query("INSERT INTO raw_user_turns VALUES(?,'self',?,?)")
                    .bind(format!("source{i:05}"))
                    .bind(text)
                    .bind(i as i64)
                    .execute(&mut *tx)
                    .await
                    .unwrap();
            }
            tx.commit().await.unwrap();
            f.raw(
                "now",
                "I declined another work opportunity under pressure",
                n as i64 + 1,
            )
            .await;
            while pump(&f.db).await.unwrap() > 0 {}
            let build = start.elapsed().as_secs_f64() * 1000.0;
            let start = Instant::now();
            let r = f.query("now").await;
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            assert!(r.results.len() <= 6);
            assert!(!r.results.is_empty());
            assert!(r.trace["materializedCandidates"].as_u64().unwrap() <= 112);
            assert!(ms < 10000.0, "bounded indexed query exceeded 10s: {ms}");
            measurements.push(json!({"records":n,"buildIncludingInsertMs":build,"queryMs":ms,"candidates":r.trace["materializedCandidates"],"returned":r.results.len()}));
            f.close().await;
        }
        println!("TASK027_PERFORMANCE={}", json!(measurements));
    });
}

#[test]
fn global_history_stop_is_not_narrowed_by_a_topic_elsewhere_in_the_turn() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "I changed my work plan", 1).await;
        f.raw("now", "工作计划又变了，但别翻以前。", 2).await;
        let r = f.query("now").await;
        assert_eq!(r.status, "HISTORY_NOT_ALLOWED");
        assert!(r.results.is_empty());
        f.close().await;
    });
}
#[test]
fn exact_user_source_reference_recalls_history_without_shared_vocabulary() {
    run(async {
        let f = Fixture::new().await;
        f.raw("pastid", "The copper coin rolled underneath the cabinet", 1)
            .await;
        f.raw("now", "This reminds me of pastid", 2).await;
        let mut q = request("now");
        q.explicit_reference = Some("pastid".into());
        let r = retrieve(&f.db, q).await.unwrap();
        assert_eq!(ids(&r), vec!["pastid"]);
        assert!(r.results[0]
            .signals
            .contains(&"EXPLICIT_SOURCE_REFERENCE".into()));
        f.close().await;
    });
}
#[test]
fn restriction_filters_before_generation_lane_limits() {
    run(async {
        let f = Fixture::new().await;
        for i in 0..150 {
            f.raw(&format!("a{i:03}"), "work running plan", i).await;
        }
        f.raw("z-allowed", "running plan for a school course", 151)
            .await;
        f.raw("now", "running plan", 152).await;
        let mut q = request("now");
        q.excluded_topics = vec!["work".into()];
        let r = retrieve(&f.db, q).await.unwrap();
        assert_eq!(ids(&r), vec!["z-allowed"]);
        f.close().await;
    });
}
#[test]
fn candidate_generation_uses_fts_and_covering_feature_indexes() {
    run(async {
        let f = Fixture::new().await;
        let fts = sqlx::query(
            "EXPLAIN QUERY PLAN SELECT rowid FROM history_fts WHERE history_fts MATCH 'running'",
        )
        .fetch_all(f.db.pool())
        .await
        .unwrap();
        assert!(fts
            .iter()
            .any(|r| r.get::<String, _>("detail").contains("VIRTUAL TABLE INDEX")));
        let features=sqlx::query("EXPLAIN QUERY PLAN SELECT source_id FROM history_features WHERE kind='TOPIC' AND term='work'").fetch_all(f.db.pool()).await.unwrap();
        assert!(features
            .iter()
            .any(|r| r.get::<String, _>("detail").contains("COVERING INDEX")));
        f.close().await;
    });
}
#[test]
fn deletion_compacts_live_fts_dictionary_not_just_search_tombstones() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "uniquesecretmarker", 1).await;
        f.raw("other", "running plan", 2).await;
        while pump(&f.db).await.unwrap() > 0 {}
        f.delete("past").await;
        let blocks: Vec<Vec<u8>> = sqlx::query_scalar("SELECT block FROM history_fts_data")
            .fetch_all(f.db.pool())
            .await
            .unwrap();
        assert!(!blocks.iter().any(|b| b
            .windows(b"uniquesecretmarker".len())
            .any(|w| w == b"uniquesecretmarker")));
        f.close().await;
    });
}
#[test]
fn correction_source_provenance_cannot_be_relabelled_as_independent_volunteered_evidence() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "exercise plan", 1).await;
        f.raw(
            "correct",
            "That is wrong; I changed course plans instead",
            2,
        )
        .await;
        correct(
            &f.db,
            CorrectionRequest {
                source_id: "past".into(),
                correction_source_id: "correct".into(),
                target_kind: "SOURCE".into(),
            },
        )
        .await
        .unwrap();
        let mut c = f.db.acquire_verified_connection().await.unwrap();
        let mut tx = (**c.connection()).begin().await.unwrap();
        assert!(check_source_origin(&mut tx, "correct", "USER_VOLUNTEERED")
            .await
            .is_err());
        let h = history(&mut tx, "correct").await.unwrap();
        assert_eq!(h.source["origin"], "USER_CORRECTED_INTERPRETATION");
        tx.commit().await.unwrap();
        drop(c);
        f.close().await;
    });
}
#[test]
fn current_turn_freshness_loads_one_owned_source_and_rejects_deleted_or_corrected_source() {
    run(async {
        let f = Fixture::new().await;
        f.raw("past", "private past words", 1).await;
        f.raw("now", "my current words", 2).await;
        let current = load_source(&f.db, "now").await.unwrap().unwrap();
        assert_eq!(current["text"], "my current words");
        assert!(!current.to_string().contains("private past words"));
        f.raw("fix", "That account was wrong", 3).await;
        correct(
            &f.db,
            CorrectionRequest {
                source_id: "now".into(),
                correction_source_id: "fix".into(),
                target_kind: "SOURCE".into(),
            },
        )
        .await
        .unwrap();
        assert!(load_source(&f.db, "now").await.unwrap().is_none());
        f.delete("past").await;
        assert!(load_source(&f.db, "past").await.unwrap().is_none());
        f.close().await;
    });
}

#[test]
fn living_materials_do_not_truncate_after_two_hundred_sources(){run(async {
    let f=Fixture::version(14).await;
    for i in 0..205 {let id=format!("many-{i}");f.raw(&id,"I think I need time.",i).await;f.semantic(&id,"thought","I need time").await;}
    assert_eq!(living_materials(&f.db).await.unwrap().len(),205);
    f.close().await;
});}
#[test]
fn relation_and_belief_grounding_are_native_write_boundaries(){
    let mut wire=json!({"sourceTurnId":"s","recommendedInteractionAction":"NO_QUESTION","items":[{"id":"a","kind":"opinion","perspective":"user","modality":"reported","meaning":"A","support":{"sourceTurnId":"s","excerpt":"A"}},{"id":"b","kind":"opinion","perspective":"user","modality":"reported","meaning":"B","support":{"sourceTurnId":"s","excerpt":"B"}}],"reportedRelations":[{"fromItemId":"a","toItemId":"b","kind":"reportedChange","support":{"sourceTurnId":"s","excerpt":"A to B"}}]});
    assert!(validate_wire(&wire,"s","A to B").is_ok());
    wire["reportedRelations"][0]["toItemId"]=json!("missing");assert!(validate_wire(&wire,"s","A to B").is_err());
    wire["reportedRelations"]=json!([]);wire["items"][0]["kind"]=json!("explicitBelief");assert!(validate_wire(&wire,"s","A to B").is_err());
}

#[test]
fn task040_reported_relations_persist_and_restart_with_source_state() {run(async {
    let mut f=Fixture::version(14).await;
    let raw="A to B";
    f.raw("s",raw,1).await;
    let wire=json!({"sourceTurnId":"s","recommendedInteractionAction":"NO_QUESTION","items":[
        {"id":"a","kind":"opinion","perspective":"user","modality":"reported","meaning":"A","support":{"sourceTurnId":"s","excerpt":"A"}},
        {"id":"b","kind":"opinion","perspective":"user","modality":"reported","meaning":"B","support":{"sourceTurnId":"s","excerpt":"B"}}
    ],"reportedRelations":[{"fromItemId":"a","toItemId":"b","kind":"reportedChange","support":{"sourceTurnId":"s","excerpt":raw}}]});
    record(&f.db,SemanticRecord{source_id:"s".into(),wire:wire.clone(),provider_identity:json!({"provider":"TASK040_SYNTHETIC"})}).await.unwrap();
    f.restart().await;
    let rows=living_materials(&f.db).await.unwrap();
    assert_eq!(rows[0]["state"],"CURRENT");assert_eq!(rows[0]["wire"],wire);
    let mut bad=wire.clone();bad["reportedRelations"][0]["support"]["excerpt"]=json!("Absent quote");
    assert!(validate_wire(&bad,"s",raw).is_err());
    assert_eq!(living_materials(&f.db).await.unwrap()[0]["wire"],wire);
    f.close().await;
});}

include!("model_formation_tests.rs");

include!("model_reliability_tests.rs");

include!("semantic_boundary_tests.rs");

include!("task047_formation_tests.rs");
include!("task050_evidence_tests.rs");
include!("native_grounding_tests.rs");
include!("concept_memory_tests.rs");
include!("grounded_reflection_tests.rs");


#[test]
fn task104_reversed_stance_never_enters_the_semantic_store() {
    run(async {
        let f = Fixture::new().await;
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../../tests/fixtures/task104-stance-replay.json"
        )).unwrap();
        let rejected = &cases[0];
        let raw = rejected["raw"].as_str().unwrap();
        f.raw("turn", raw, 1).await;
        let result = record(&f.db, SemanticRecord {
            source_id: "turn".into(),
            wire: rejected["wire"].clone(),
            provider_identity: serde_json::json!({"test": true}),
        }).await;
        assert!(format!("{:?}", result.unwrap_err()).contains("SAFETY_SOURCE_STANCE_CONFLICT"));
        let records: i64 = sqlx::query_scalar("SELECT count(*) FROM history_semantics")
            .fetch_one(f.db.pool()).await.unwrap();
        assert_eq!(records, 0);
        let original: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id='turn'")
            .fetch_one(f.db.pool()).await.unwrap();
        assert_eq!(original, raw);
    });
}
