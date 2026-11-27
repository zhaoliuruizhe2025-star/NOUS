// Task026 tests use only disposable file-backed databases; no model invocation.
use super::*;
use serde_json::json;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::{future::Future, path::PathBuf};
struct Fixture {
    path: PathBuf,
    db: SharedSqlitePool,
    candidate: String,
}
fn run(f: impl Future<Output = ()>) {
    tauri::async_runtime::block_on(f);
}
#[test]
fn deferred_revision_can_be_manually_resumed_without_authorizing() {
    run(async {
        let mut f = Fixture::new(true).await;
        let p = f.proposal().await;
        let d = f.decision(&p, "DEFER_REVISION", None).await.unwrap();
        f.restart().await;
        let d = f
            .op(json!({"type":"resumeProposal","proposalId":d.proposals[0].id,"proposalVersion":1}))
            .await
            .unwrap();
        assert_eq!(d.proposals[0].status, "PENDING");
        assert!(d.versions.is_empty());
        assert_eq!(d.authorizations.len(), 1);
        assert_eq!(d.events.last().unwrap().event_type, "USER_RESUMED_REVISION");
    });
}
#[test]
fn temporal_scope_requires_source_linked_reported_dates() {
    run(async {
        let f = Fixture::new(true).await;
        let cr = candidate_review::load(&f.db).await.unwrap();
        let mut j = serde_json::to_value(cr).unwrap();
        let set = j["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|n| n["kind"] == "EVIDENCE_SET")
            .unwrap();
        set["payload"]["entries"][0]["source"]["reportedTime"]["excerpt"] =
            json!("unreported date");
        let altered: candidate_review::Workspace = serde_json::from_value(j).unwrap();
        assert!(basis(&altered, &f.candidate, 2).is_err());
    });
}
#[test]
fn deleted_source_scopes_cannot_retain_unique_context_payload() {
    run(async {
        let f = Fixture::with_sources(true, true).await;
        let mut d = f.authorized().await;
        d.versions[0].scope = "被删除来源的独有具体细节".into();
        d.proposals[0].scope = "被删除来源的独有具体细节".into();
        let mut c = f.db.acquire_verified_connection().await.unwrap();
        let mut tx = (**c.connection())
            .begin_with("BEGIN IMMEDIATE")
            .await
            .unwrap();
        store(&mut tx, &d).await.unwrap();
        tx.commit().await.unwrap();
        drop(c);
        f.delete("prior").await;
        let d = load(&f.db).await.unwrap();
        assert!(!serde_json::to_string(&d)
            .unwrap()
            .contains("被删除来源的独有具体细节"));
        assert_eq!(
            d.versions[0].scope,
            "CONTEXT_OF_SURVIVING_CITED_EXPERIENCES"
        );
        assert_eq!(d.versions[0].lifecycle_status, "ACTIVE");
    });
}
#[test]
fn schema8_to9_upgrade_does_not_rewrite_candidate_history() {
    run(async {
        let f = Fixture::new(true).await;
        let prior: String = sqlx::query_scalar("SELECT document FROM candidate_review_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        sqlx::raw_sql("DROP TABLE self_model_revision_workspace; UPDATE app_metadata SET value='8' WHERE key='schema_version';").execute(f.db.pool()).await.unwrap();
        sqlx::raw_sql(crate::migrations()[8].sql)
            .execute(f.db.pool())
            .await
            .unwrap();
        let after: String = sqlx::query_scalar("SELECT document FROM candidate_review_workspace")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(prior, after);
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
// A third engineering episode enters through exactly the same native publication
// and provenance checks as the original fixture. Never inject Self Model evidence.
fn add_third_source(req: &mut Value) {
    let nodes = req["operation"]["nodes"].as_array_mut().unwrap();
    let mut raw = nodes
        .iter()
        .find(|n| n["kind"] == "RAW_SOURCE" && n["payload"]["raw"]["id"] == "prior")
        .unwrap()
        .clone();
    raw["id"] = json!("engineering:third:raw");
    raw["payload"]["raw"]["id"] = json!("third");
    raw["payload"]["raw"]["text"] = json!("2026-09-20，公园临时关闭，那天我也取消了跑步。");
    raw["payload"]["episodeId"] = json!("third-independent-park-closure");
    raw["payload"]["reportedTime"] = json!({"isoDate":"2026-09-20","excerpt":"2026-09-20"});
    let mut sem = nodes
        .iter()
        .find(|n| n["kind"] == "SEMANTIC_PROPOSAL" && n["payload"]["sourceId"] == "prior")
        .unwrap()
        .clone();
    sem["id"] = json!("engineering:third:semantic");
    sem["dependencies"] = json!(["engineering:third:raw"]);
    sem["payload"]["sourceId"] = json!("third");
    sem["payload"]["wire"]["sourceTurnId"] = json!("third");
    sem["payload"]["wire"]["items"][0]["meaning"] = raw["payload"]["raw"]["text"].clone();
    sem["payload"]["wire"]["items"][0]["support"] =
        json!({"sourceTurnId":"third","excerpt":raw["payload"]["raw"]["text"]});
    let mut source = nodes.iter().find(|n| n["kind"] == "EVIDENCE_SET").unwrap()["payload"]
        ["entries"][1]["source"]
        .clone();
    source["sourceId"] = json!("third");
    source["raw"] = raw["payload"]["raw"].clone();
    source["episodeId"] = raw["payload"]["episodeId"].clone();
    source["reportedTime"] = raw["payload"]["reportedTime"].clone();
    source["semanticNodeId"] = sem["id"].clone();
    source["items"] = sem["payload"]["wire"]["items"].clone();
    let mut connection = nodes
        .iter()
        .find(|n| n["kind"] == "CONNECTION")
        .unwrap()
        .clone();
    connection["id"] = json!("engineering:third:connection");
    connection["payload"]["id"] = connection["id"].clone();
    connection["payload"]["historicalSourceId"] = json!("third");
    connection["payload"]["source"] = source.clone();
    let current_sem = nodes
        .iter()
        .find(|n| n["kind"] == "SEMANTIC_PROPOSAL" && n["payload"]["sourceId"] == "current")
        .unwrap()["id"]
        .clone();
    connection["dependencies"] = json!([current_sem, sem["id"]]);
    let gi = nodes.iter().position(|n| n["kind"] == "GROUNDING").unwrap();
    nodes.splice(gi..gi, [raw, sem]);
    let ei = nodes
        .iter()
        .position(|n| n["kind"] == "EVIDENCE_SET")
        .unwrap();
    nodes.insert(ei, connection);
    for n in nodes.iter_mut() {
        if n["kind"] == "GROUNDING" {
            n["dependencies"]
                .as_array_mut()
                .unwrap()
                .push(json!("engineering:third:semantic"));
            let mut comp = n["payload"]["comparisons"][1].clone();
            comp["sourceId"] = json!("third");
            n["payload"]["comparisons"]
                .as_array_mut()
                .unwrap()
                .push(comp);
        }
        if n["kind"] == "EVIDENCE_SET" {
            let mut e = n["payload"]["entries"][1].clone();
            e["source"] = source.clone();
            n["payload"]["entries"].as_array_mut().unwrap().push(e);
            n["payload"]["examinedSourceIds"]
                .as_array_mut()
                .unwrap()
                .push(json!("third"));
            n["dependencies"]
                .as_array_mut()
                .unwrap()
                .push(json!("engineering:third:connection"));
        }
        if n["kind"] == "REASONING_PROPOSAL" {
            n["payload"]["eligibleSupportingSourceIds"]
                .as_array_mut()
                .unwrap()
                .push(json!("third"));
            n["payload"]["temporalOrder"]
                .as_array_mut()
                .unwrap()
                .insert(1, json!({"sourceId":"third","reportedDate":"2026-09-20"}));
        }
        if n["kind"] == "CANDIDATE" {
            n["payload"]["supportingEvidence"]
                .as_array_mut()
                .unwrap()
                .push(json!("third"));
            n["payload"]["scope"]["selectedSourceIds"]
                .as_array_mut()
                .unwrap()
                .push(json!("third"));
            n["payload"]["scope"]["reportedDates"]
                .as_array_mut()
                .unwrap()
                .insert(1, json!({"sourceId":"third","reportedDate":"2026-09-20"}));
        }
    }
}
impl Fixture {
    async fn new(accepted: bool) -> Self {
        Self::with_sources(accepted, false).await
    }
    async fn with_sources(accepted: bool, third: bool) -> Self {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task026-tests");
        std::fs::create_dir_all(&dir).unwrap();
        static NEXT_FIXTURE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let instance = NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!(
            "self-model-{}-{}-{instance}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db = Self::open(&path).await;
        for m in crate::migrations().into_iter().take(9) {
            sqlx::raw_sql(m.sql).execute(db.pool()).await.unwrap();
        }
        sqlx::query(
            "CREATE TABLE _sqlx_migrations(version INTEGER PRIMARY KEY,success BOOLEAN NOT NULL)",
        )
        .execute(db.pool())
        .await
        .unwrap();
        for v in 1..=9 {
            sqlx::query("INSERT INTO _sqlx_migrations VALUES (?,true)")
                .bind(v)
                .execute(db.pool())
                .await
                .unwrap();
        }
        Self::seed(path, db, accepted, third).await
    }
    async fn seed(path: PathBuf, db: SharedSqlitePool, accepted: bool, third: bool) -> Self {
        sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES ('owner','Disposable fixture',1)").execute(db.pool()).await.unwrap();
        let mut req: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/task025-foundation-publication.json"
        ))
        .unwrap();
        if third {
            add_third_source(&mut req);
        }
        for n in req["operation"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| n["kind"] == "RAW_SOURCE")
        {
            let r = &n["payload"]["raw"];
            sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES (?,'owner',?,?)").bind(r["id"].as_str().unwrap()).bind(r["text"].as_str().unwrap()).bind(r["submittedAtMs"].as_i64().unwrap()).execute(db.pool()).await.unwrap();
        }
        candidate_review::apply(&db, serde_json::from_value(req.clone()).unwrap(), 10)
            .await
            .unwrap();
        let candidate = req["operation"]["candidateNodeId"]
            .as_str()
            .unwrap()
            .to_string();
        let f = Self {
            path,
            db,
            candidate,
        };
        if accepted {
            f.review("ACCEPT").await;
        }
        f
    }
    async fn open(path: &std::path::Path) -> SharedSqlitePool {
        SharedSqlitePool::from_test_pool(
            SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(
                    SqliteConnectOptions::new()
                        .filename(path)
                        .create_if_missing(true)
                        .foreign_keys(true),
                )
                .await
                .unwrap(),
        )
    }
    async fn restart(&mut self) {
        self.db.pool().close().await;
        self.db = Self::open(&self.path).await;
    }
    async fn review(&self, action: &str) {
        let cr = serde_json::to_value(candidate_review::load(&self.db).await.unwrap()).unwrap();
        candidate_review::apply(&self.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":self.candidate,"version":cr["versions"].as_array().unwrap().last().unwrap()["version"],"action":action}})).unwrap(),20).await.unwrap();
    }
    async fn op(&self, operation: Value) -> Result<Workspace, PersistenceError> {
        let d = load(&self.db).await?;
        apply(
            &self.db,
            serde_json::from_value(json!({"expectedRevision":d.revision,"operation":operation}))
                .unwrap(),
            30,
        )
        .await
    }
    async fn proposal(&self) -> Workspace {
        self.op(json!({"type":"proposeCandidate","candidateId":self.candidate,"candidateVersion":2,"revisionType":"ADD"})).await.unwrap()
    }
    async fn decision(
        &self,
        d: &Workspace,
        action: &str,
        edited: Option<&str>,
    ) -> Result<Workspace, PersistenceError> {
        let p = d.proposals.last().unwrap();
        let mut op =
            json!({"type":"decide","proposalId":p.id,"proposalVersion":p.version,"action":action});
        if let Some(s) = edited {
            op["editedText"] = json!(s);
        }
        self.op(op).await
    }
    async fn authorized(&self) -> Workspace {
        let d = self.proposal().await;
        self.decision(&d, "AUTHORIZE", None).await.unwrap()
    }
    async fn direct(&self, d: &Workspace, kind: &str, statement: &str, scope: &str) -> Workspace {
        let v = d.versions.last().unwrap();
        self.op(json!({"type":"proposeDirect","entryId":v.entry_id,"entryVersion":v.version,"revisionType":kind,"statement":statement,"scope":scope,"temporalScope":{"from":"2026-10-04","through":"2026-10-04"}})).await.unwrap()
    }
    async fn delete(&self, sid: &str) {
        crate::persistence::SqliteSelfModelRepository::new(self.db.clone())
            .delete_raw_user_turn(&crate::domain::RawUserTurnId::new(sid).unwrap())
            .await
            .unwrap();
    }
    async fn correct_source(&self) {
        let cr = serde_json::to_value(candidate_review::load(&self.db).await.unwrap()).unwrap();
        candidate_review::apply(&self.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"correctSource","sourceId":"prior","details":"那天后来还是在家锻炼了。"}})).unwrap(),40).await.unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[test]
fn accept_does_not_write_self_model() {
    run(async {
        let f = Fixture::new(true).await;
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn eligible_candidate_creates_proposal_not_entry() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        assert_eq!(d.proposals.len(), 1);
        assert!(d.versions.is_empty());
        assert_eq!(
            d.proposals[0].assessment,
            "CONTEXT_SPECIFIC_CHANGE_NOT_ESTABLISHED"
        );
    });
}
#[test]
fn pending_candidate_is_ineligible() {
    run(async {
        let f = Fixture::new(false).await;
        assert!(f.op(json!({"type":"proposeCandidate","candidateId":f.candidate,"candidateVersion":1,"revisionType":"ADD"})).await.is_err());
    });
}
#[test]
fn rejected_candidate_is_ineligible() {
    run(async {
        let f = Fixture::new(true).await;
        f.review("REJECT").await;
        assert!(f.op(json!({"type":"proposeCandidate","candidateId":f.candidate,"candidateVersion":3,"revisionType":"ADD"})).await.is_err());
    });
}
#[test]
fn authorize_creates_durable_entry_and_no_extra_evidence() {
    run(async {
        let mut f = Fixture::new(true).await;
        let d = f.authorized().await;
        assert_eq!(d.versions[0].evidence.len(), 2);
        assert!(d.authored_sources.is_empty());
        assert!(!d.authorizations[0].independent_evidence);
        f.restart().await;
        assert_eq!(
            load(&f.db).await.unwrap().versions[0].lifecycle_status,
            "ACTIVE"
        );
    });
}
#[test]
fn edit_authorization_is_separate_user_source() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        let d = f
            .decision(
                &d,
                "EDIT_AND_AUTHORIZE",
                Some("我在锻炼路线变动时，最近确实容易停下来。"),
            )
            .await
            .unwrap();
        assert_eq!(
            d.authored_sources[0].origin,
            "USER_AUTHORED_SELF_DESCRIPTION"
        );
        assert_eq!(
            d.versions[0].authored_source_refs[0],
            d.authored_sources[0].id
        );
        assert_eq!(d.versions[0].evidence.len(), 2);
        assert!(!d.authorizations[0].independent_evidence);
    });
}
#[test]
fn plain_authorization_rejects_edited_text() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        assert!(f
            .decision(&d, "AUTHORIZE", Some("silent edit"))
            .await
            .is_err());
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn blank_edit_is_rejected() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        assert!(f
            .decision(&d, "EDIT_AND_AUTHORIZE", Some(" "))
            .await
            .is_err());
    });
}
#[test]
fn rejected_revision_retains_authorization_history_without_mutation() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        let d = f.decision(&d, "REJECT_REVISION", None).await.unwrap();
        assert!(d.versions.is_empty());
        assert_eq!(d.proposals[0].status, "REJECTED");
        assert_eq!(d.authorizations[0].action, "REJECT_REVISION");
    });
}
#[test]
fn deferred_revision_does_not_mutate_or_reprompt() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        let d = f.decision(&d, "DEFER_REVISION", None).await.unwrap();
        assert!(d.versions.is_empty());
        assert_eq!(d.proposals[0].status, "DEFERRED");
        assert!(f.op(json!({"type":"proposeCandidate","candidateId":f.candidate,"candidateVersion":2,"revisionType":"ADD"})).await.is_err());
    });
}
#[test]
fn narrow_preserves_old_content_and_links_versions() {
    run(async {
        let f = Fixture::new(true).await;
        let old = f.authorized().await;
        let p = f
            .direct(
                &old,
                "NARROW",
                "只在户外跑步路线改变时，我容易暂停。",
                "户外跑步路线变化",
            )
            .await;
        let d = f.decision(&p, "AUTHORIZE", None).await.unwrap();
        assert_eq!(d.versions.len(), 2);
        assert_eq!(d.versions[0].statement, old.versions[0].statement);
        assert_eq!(d.versions[0].lifecycle_status, "SUPERSEDED");
        assert_eq!(d.relations[0].kind, "NARROWS");
    });
}
#[test]
fn supersede_keeps_temporal_history_on_restart() {
    run(async {
        let mut f = Fixture::new(true).await;
        let d = f.authorized().await;
        let p = f
            .direct(
                &d,
                "SUPERSEDE",
                "现在路线变化时，我会改成在家锻炼。",
                "锻炼路线变化",
            )
            .await;
        let d = f.decision(&p, "AUTHORIZE", None).await.unwrap();
        assert_eq!(d.relations[0].kind, "SUPERSEDES");
        let old = d.versions[0].statement.clone();
        f.restart().await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].statement, old);
        assert_eq!(d.versions[1].lifecycle_status, "ACTIVE");
    });
}
#[test]
fn retire_keeps_past_not_new_active_truth() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.authorized().await;
        let p = f
            .direct(&d, "RETIRE", "这以前成立，现在不适合描述我。", "锻炼计划")
            .await;
        let d = f.decision(&p, "AUTHORIZE", None).await.unwrap();
        assert_eq!(d.versions[0].lifecycle_status, "HISTORICAL");
        assert_eq!(d.versions[1].lifecycle_status, "RETIRED");
        assert!(d.authored_sources.is_empty());
    });
}
#[test]
fn direct_correction_withdraws_old_reliance_before_authorization() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.authorized().await;
        let p = f
            .direct(&d, "CORRECT", "不是停下来，是换个时间跑。", "锻炼安排")
            .await;
        assert_eq!(p.versions[0].lifecycle_status, "REVIEW_REQUIRED");
        assert_eq!(
            p.events.last().unwrap().event_type,
            "SELF_MODEL_CORRECTION_EVENT"
        );
        let d = f.decision(&p, "AUTHORIZE", None).await.unwrap();
        assert_eq!(d.versions[0].lifecycle_status, "INVALIDATED");
        assert_eq!(d.relations[0].kind, "CORRECTS");
        assert_eq!(
            d.authored_sources[0].text.as_deref(),
            Some("不是停下来，是换个时间跑。")
        );
    });
}
#[test]
fn source_correction_propagates_durably() {
    run(async {
        let mut f = Fixture::new(true).await;
        f.authorized().await;
        f.correct_source().await;
        f.restart().await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].lifecycle_status, "REVIEW_REQUIRED");
        assert!(
            !d.versions[0]
                .evidence
                .iter()
                .find(|e| e.source_id == "prior")
                .unwrap()
                .valid
        );
    });
}
#[test]
fn candidate_correction_propagates_durably() {
    run(async {
        let f = Fixture::new(true).await;
        f.authorized().await;
        let cr = serde_json::to_value(candidate_review::load(&f.db).await.unwrap()).unwrap();
        candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":cr["revision"],"operation":{"type":"review","candidateId":f.candidate,"version":2,"action":"CORRECT","details":"这个理解不符合我。"}})).unwrap(),40).await.unwrap();
        assert_eq!(
            load(&f.db).await.unwrap().versions[0].lifecycle_status,
            "REVIEW_REQUIRED"
        );
    });
}
#[test]
fn deletion_without_sufficient_remaining_support_requires_review() {
    run(async {
        let f = Fixture::new(true).await;
        f.authorized().await;
        f.delete("prior").await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].evidence.len(), 1);
        assert_eq!(d.versions[0].lifecycle_status, "REVIEW_REQUIRED");
        assert!(d.authored_sources.is_empty());
    });
}
#[test]
fn deletion_of_statement_source_erases_reconstructable_text() {
    run(async {
        let f = Fixture::new(true).await;
        let before = f.authorized().await;
        let words = before.versions[0].statement.clone().unwrap();
        f.delete("current").await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].lifecycle_status, "INVALIDATED");
        assert!(d.versions[0].statement.is_none());
        assert!(!serde_json::to_string(&d).unwrap().contains(&words));
    });
}
#[test]
fn authorization_cannot_replace_deleted_evidence() {
    run(async {
        let f = Fixture::new(true).await;
        f.authorized().await;
        f.delete("prior").await;
        f.delete("current").await;
        let d = load(&f.db).await.unwrap();
        assert!(d.versions[0].evidence.is_empty());
        assert_ne!(d.versions[0].lifecycle_status, "ACTIVE");
        assert!(!d.authorizations[0].independent_evidence);
    });
}
#[test]
fn user_authored_description_survives_independent_source_deletion() {
    run(async {
        let f = Fixture::new(true).await;
        let p = f.proposal().await;
        f.decision(
            &p,
            "EDIT_AND_AUTHORIZE",
            Some("我现在想尝试遇到改道就去室内锻炼。"),
        )
        .await
        .unwrap();
        f.delete("prior").await;
        f.delete("current").await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].lifecycle_status, "ACTIVE");
        assert!(d.versions[0].evidence.is_empty());
        assert_eq!(
            d.authored_sources[0].text.as_deref(),
            Some("我现在想尝试遇到改道就去室内锻炼。")
        );
    });
}
#[test]
fn deleting_nonunique_support_preserves_sufficient_remaining_sources() {
    run(async {
        let f = Fixture::with_sources(true, true).await;
        let d = f.authorized().await;
        assert_eq!(d.versions[0].evidence.len(), 3);
        f.delete("prior").await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions[0].evidence.len(), 2);
        assert_eq!(d.versions[0].lifecycle_status, "ACTIVE");
    });
}
#[test]
fn stale_proposal_cannot_be_authorized_after_correction() {
    run(async {
        let f = Fixture::new(true).await;
        let p = f.proposal().await;
        f.correct_source().await;
        assert!(f.decision(&p, "AUTHORIZE", None).await.is_err());
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn transaction_failure_leaves_no_half_authorization() {
    run(async {
        let f = Fixture::new(true).await;
        let p = f.proposal().await;
        sqlx::raw_sql("CREATE TRIGGER reject_revision BEFORE UPDATE ON self_model_revision_workspace BEGIN SELECT RAISE(ABORT,'test failure'); END;").execute(f.db.pool()).await.unwrap();
        assert!(f
            .decision(&p, "EDIT_AND_AUTHORIZE", Some("新的用户描述"))
            .await
            .is_err());
        let d = load(&f.db).await.unwrap();
        assert!(d.authorizations.is_empty());
        assert!(d.authored_sources.is_empty());
        assert!(d.versions.is_empty());
        assert_eq!(d.proposals[0].status, "PENDING");
    });
}
#[test]
fn concurrent_authorization_is_cas_protected() {
    run(async {
        let f = Fixture::new(true).await;
        let p = f.proposal().await;
        let req = json!({"expectedRevision":p.revision,"operation":{"type":"decide","proposalId":p.proposals[0].id,"proposalVersion":1,"action":"AUTHORIZE"}});
        apply(&f.db, serde_json::from_value(req.clone()).unwrap(), 40)
            .await
            .unwrap();
        assert!(apply(&f.db, serde_json::from_value(req).unwrap(), 41)
            .await
            .is_err());
        assert_eq!(load(&f.db).await.unwrap().versions.len(), 1);
    });
}
#[test]
fn export_and_backup_include_legal_history() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.authorized().await;
        let p = f
            .direct(
                &d,
                "NARROW",
                "只在跑步路线临时变动时成立。",
                "跑步路线临时变化",
            )
            .await;
        f.decision(&p, "AUTHORIZE", None).await.unwrap();
        let repo = crate::persistence::SqliteSelfModelRepository::new(f.db.clone());
        let export = f.path.with_extension("json");
        let backup = f.path.with_extension("backup.sqlite");
        crate::application::export_user_data_to_path(&repo, &export, 99)
            .await
            .unwrap();
        let j: Value = serde_json::from_slice(&std::fs::read(&export).unwrap()).unwrap();
        assert_eq!(j["formatVersion"], 5);
        assert_eq!(j["sourceSchemaVersion"], 9);
        assert_eq!(j["selfModel"]["versions"].as_array().unwrap().len(), 2);
        crate::application::create_database_backup_to_path(&repo, &backup)
            .await
            .unwrap();
        let b = Fixture::open(&backup).await;
        assert_eq!(load(&b).await.unwrap().relations[0].kind, "NARROWS");
        b.pool().close().await;
        let _ = std::fs::remove_file(backup);
        let _ = std::fs::remove_file(export);
    });
}
#[test]
fn no_candidate_has_no_forced_proposal() {
    run(async {
        let f = Fixture::new(false).await;
        let d = load(&f.db).await.unwrap();
        assert!(d.proposals.is_empty());
        assert!(d.versions.is_empty());
    });
}
#[test]
fn isolated_state_is_not_a_long_term_proposition() {
    run(async {
        let f = Fixture::new(true).await;
        let cr = candidate_review::load(&f.db).await.unwrap();
        let mut j = serde_json::to_value(cr).unwrap();
        let nodes = j["nodes"].as_array_mut().unwrap();
        let set = nodes
            .iter_mut()
            .find(|n| n["kind"] == "EVIDENCE_SET")
            .unwrap();
        set["payload"]["entries"][0]["source"]["items"][0]["kind"] = json!("experiencedState");
        let altered: candidate_review::Workspace = serde_json::from_value(j).unwrap();
        assert!(basis(&altered, &f.candidate, 2).is_err());
    });
}
#[test]
fn context_difference_does_not_become_temporal_change() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.proposal().await;
        assert!(d.proposals[0].assessment.contains("CHANGE_NOT_ESTABLISHED"));
        assert_eq!(d.proposals[0].revision_type, "ADD");
    });
}
#[test]
fn self_model_cannot_be_submitted_as_raw_evidence() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.authorized().await;
        assert!(f.op(json!({"type":"proposeCandidate","candidateId":d.versions[0].entry_id,"candidateVersion":1,"revisionType":"ADD"})).await.is_err());
    });
}
#[test]
fn migration_is_additive_and_preserves_prior_records() {
    run(async {
        let f = Fixture::new(true).await;
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(count, 2);
        let cr = candidate_review::load(&f.db).await.unwrap();
        assert_eq!(
            serde_json::to_value(cr).unwrap()["versions"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(load(&f.db).await.unwrap().revision, 0);
    });
}
#[test]
fn invalid_self_model_store_rolls_back_source_deletion() {
    run(async {
        let f = Fixture::new(true).await;
        f.authorized().await;
        sqlx::query("UPDATE self_model_revision_workspace SET document='{}'")
            .execute(f.db.pool())
            .await
            .unwrap();
        let repo = crate::persistence::SqliteSelfModelRepository::new(f.db.clone());
        assert!(repo
            .delete_raw_user_turn(&crate::domain::RawUserTurnId::new("prior").unwrap())
            .await
            .is_err());
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id='prior'")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(count, 1);
    });
}
#[test]
fn invalid_date_cannot_panic_or_create_revision() {
    run(async {
        let f = Fixture::new(true).await;
        let d = f.authorized().await;
        let v = &d.versions[0];
        assert!(f.op(json!({"type":"proposeDirect","entryId":v.entry_id,"entryVersion":1,"revisionType":"CORRECT","statement":"修正","scope":"锻炼","temporalScope":{"from":"2026-02-30","through":"2026-10-04"}})).await.is_err());
        assert!(!date("2026-01-é"));
    });
}
#[test]
fn direct_corrected_user_description_remains_active_after_restart() {
    run(async {
        let mut f = Fixture::new(true).await;
        let d = f.authorized().await;
        f.correct_source().await;
        let d = load(&f.db).await.unwrap_or(d);
        let p = f
            .direct(
                &d,
                "CORRECT",
                "我一直会调整锻炼时间，不是取消。",
                "锻炼时间安排",
            )
            .await;
        f.decision(&p, "AUTHORIZE", None).await.unwrap();
        f.restart().await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.versions.last().unwrap().lifecycle_status, "ACTIVE");
        assert_eq!(d.authored_sources.len(), 1);
    });
}
#[test]
fn pending_proposal_deletion_is_scrubbed_even_without_entry() {
    run(async {
        let f = Fixture::new(true).await;
        f.proposal().await;
        f.delete("prior").await;
        let d = load(&f.db).await.unwrap();
        assert_eq!(d.proposals[0].status, "INVALIDATED");
        assert_eq!(d.proposals[0].evidence.len(), 1);
        assert!(!serde_json::to_string(&d)
            .unwrap()
            .contains("跑步的路线封了"));
    });
}
#[test]
fn authored_source_deletion_clears_description_and_all_derivatives() {
    run(async {
        let f = Fixture::new(true).await;
        let p = f.proposal().await;
        let d = f
            .decision(
                &p,
                "EDIT_AND_AUTHORIZE",
                Some("独立自述：最近我不再取消锻炼。"),
            )
            .await
            .unwrap();
        let d = f
            .op(json!({"type":"deleteAuthoredSource","sourceId":d.authored_sources[0].id}))
            .await
            .unwrap();
        assert!(d.authored_sources[0].text.is_none());
        assert!(d.authorizations[0].user_authored_text.is_none());
        assert_eq!(d.versions[0].lifecycle_status, "INVALIDATED");
        assert!(!serde_json::to_string(&d).unwrap().contains("独立自述："));
    });
}

include!("self_model_synthesis_tests.rs");

#[path = "task080_compatibility_tests.rs"]
mod task080_compatibility;
