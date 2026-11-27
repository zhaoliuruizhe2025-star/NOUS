use super::*;
use crate::persistence::SqliteSelfModelRepository;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::path::PathBuf;

// Task027 integration fixtures upgrade only these disposable Task025 databases.
async fn with_retrieval_schema(f:&Fixture) {
    for i in 8..10 {sqlx::raw_sql(crate::migrations()[i].sql).execute(f.db.pool()).await.unwrap();
        sqlx::query("INSERT INTO _sqlx_migrations VALUES (?,true)").bind((i+1) as i64).execute(f.db.pool()).await.unwrap();}
}
// Task028 shared frontend-generated deterministic fixture, not model output.
fn task028_graph()->Operation { serde_json::from_str(include_str!("../../tests/fixtures/task028-comparison-publication.json")).unwrap() }
async fn task028_fixture()->Fixture {
    let f=Fixture::new().await;with_retrieval_schema(&f).await;
    if let Operation::Publish{nodes,..}=task028_graph(){
        for n in &nodes {
            if n.kind=="RAW_SOURCE" {let p=n.payload.as_ref().unwrap();
                // Replace only fresh disposable fixture rows before any publication;
                // production raw turns remain immutable.
                sqlx::query("DELETE FROM raw_user_turns WHERE id=?").bind(p["raw"]["id"].as_str().unwrap()).execute(f.db.pool()).await.unwrap();
                sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,'owner',?,?)").bind(p["raw"]["id"].as_str().unwrap()).bind(p["raw"]["text"].as_str().unwrap()).bind(p["raw"]["submittedAtMs"].as_i64().unwrap()).execute(f.db.pool()).await.unwrap();}
        }
        for n in &nodes {if n.kind=="SEMANTIC_PROPOSAL"{let p=n.payload.as_ref().unwrap();crate::historical_retrieval::record(&f.db,crate::historical_retrieval::SemanticRecord{source_id:p["sourceId"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();}}
    }
    f
}
async fn task028_publish(f:&Fixture,op:Operation)->Result<Workspace,PersistenceError>{apply(&f.db,Request{expected_revision:0,operation:op},10).await}
#[test]
fn task028_exact_frontend_boundary_persists_proposition_comparison_assessment_and_restart(){run(async{
    let mut f=task028_fixture().await;let doc=task028_publish(&f,task028_graph()).await.unwrap();assert_eq!(doc.versions.len(),1);
    let ground=doc.nodes.iter().find(|n|n.kind=="GROUNDING").unwrap();assert_eq!(ground.payload.as_ref().unwrap()["historyAssessment"]["version"],"HC-v1");
    f.reopen().await;let loaded=load(&f.db).await.unwrap();assert_eq!(serde_json::to_value(&loaded).unwrap(),serde_json::to_value(&doc).unwrap());
    let sm=crate::self_model::load(&f.db).await.unwrap();let v=serde_json::to_value(sm).unwrap();assert!(v["versions"].as_array().unwrap().is_empty());
});}
#[test]
fn task028_native_rejects_forged_dimension_fit(){run(async{
    let f=task028_fixture().await;let mut op=task028_graph();if let Operation::Publish{nodes,..}=&mut op{let n=nodes.iter_mut().find(|n|n.kind=="GROUNDING").unwrap();n.payload.as_mut().unwrap()["historyAssessment"]["comparisons"][1]["dimensions"][0]["fit"]=json!("UNKNOWN");}
    assert!(task028_publish(&f,op).await.is_err());assert!(load(&f.db).await.unwrap().versions.is_empty());
});}
#[test]
fn task028_native_rejects_unknown_reference_and_missing_boundary(){run(async{
    for missing in [false,true]{let f=task028_fixture().await;let mut op=task028_graph();if let Operation::Publish{nodes,..}=&mut op{let n=nodes.iter_mut().find(|n|n.kind=="GROUNDING").unwrap();let p=n.payload.as_mut().unwrap();if missing{p.as_object_mut().unwrap().remove("historyAssessment");}else{p["historyAssessment"]["assessments"][1]["propositionId"]=json!("nonexistent");}}
    assert!(task028_publish(&f,op).await.is_err());}
});}
#[test]
fn task028_native_rejects_index_revision_race_even_if_wire_is_unchanged(){run(async{
    let f=task028_fixture().await;sqlx::query("UPDATE history_semantics SET revision=revision+1 WHERE source_id='past'").execute(f.db.pool()).await.unwrap();
    assert!(task028_publish(&f,task028_graph()).await.is_err());
});}
#[test]
fn task028_native_rejects_stale_interpretation(){run(async{
    let f=task028_fixture().await;sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='past'").execute(f.db.pool()).await.unwrap();
    assert!(task028_publish(&f,task028_graph()).await.is_err());
});}
#[test]
fn task028_source_correction_stales_durable_assessment_after_restart(){run(async{
    let mut f=task028_fixture().await;task028_publish(&f,task028_graph()).await.unwrap();
    apply(&f.db,Request{expected_revision:1,operation:Operation::CorrectSource{source_id:"past".into(),details:"那次选择写错了".into()}},20).await.unwrap();f.reopen().await;
    let doc=load(&f.db).await.unwrap();assert!(doc.nodes.iter().filter(|n|["GROUNDING","CONNECTION","EVIDENCE_SET","REASONING_PROPOSAL","CANDIDATE"].contains(&n.kind.as_str())).all(|n|n.validity=="STALE"));
});}
#[test]
fn task028_source_deletion_purges_comparison_and_all_reconstructable_dependents(){run(async{
    let mut f=task028_fixture().await;task028_publish(&f,task028_graph()).await.unwrap();let repo=SqliteSelfModelRepository::new(f.db.clone());
    repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new("past").unwrap()).await.unwrap();f.reopen().await;
    let doc=load(&f.db).await.unwrap();assert!(doc.nodes.iter().filter(|n|["GROUNDING","CONNECTION","EVIDENCE_SET","REASONING_PROPOSAL","CANDIDATE"].contains(&n.kind.as_str())).all(|n|n.validity=="INVALIDATED"&&n.payload.is_none()));
    assert!(doc.versions[0].content.is_none());
});}
#[test]
fn task028_native_rejects_scope_bypass_without_persisting_partial_graph(){run(async{
    let f=task028_fixture().await;let mut op=task028_graph();if let Operation::Publish{nodes,..}=&mut op {let n=nodes.iter_mut().find(|n|n.kind=="GROUNDING").unwrap();n.payload.as_mut().unwrap()["historyAssessment"]["limits"]["excludedTopics"]=json!(["work"]);}
    assert!(task028_publish(&f,op).await.is_err());let doc=load(&f.db).await.unwrap();assert_eq!(doc.revision,0);assert!(doc.nodes.is_empty());
});}
#[test]
fn task028_native_rejects_freeform_psychological_rationale_and_wrong_condition_link(){run(async{
    for wrong_link in [false,true] {let f=task028_fixture().await;let mut op=task028_graph();if let Operation::Publish{nodes,..}=&mut op {
        if wrong_link {let n=nodes.iter_mut().find(|n|n.kind=="GROUNDING").unwrap();n.payload.as_mut().unwrap()["historyAssessment"]["proposition"]["conditions"][0]["itemId"]=json!("item1");}
        else {for n in nodes {let p=n.payload.as_mut().unwrap();if n.kind=="GROUNDING" {p["historyAssessment"]["assessments"][1]["reason"]=json!("The user fears failure");p["comparisons"][1]["reason"]=json!("The user fears failure");}if n.kind=="EVIDENCE_SET"{p["entries"][1]["rationale"]=json!("The user fears failure");}}}
    }assert!(task028_publish(&f,op).await.is_err());}
});}
#[test]
fn task028_native_rejects_fabricated_lineage(){run(async{
    let f=task028_fixture().await;let mut op=task028_graph();if let Operation::Publish{nodes,..}=&mut op {for n in nodes {let p=n.payload.as_mut().unwrap();if n.kind=="GROUNDING"{p["historyAssessment"]["assessments"][1]["evidenceLineageId"]=json!("episode:extra-vote");}if n.kind=="EVIDENCE_SET"{p["entries"][1]["evidenceLineageId"]=json!("episode:extra-vote");}}}
    assert!(task028_publish(&f,op).await.is_err());
});}
#[test]
fn task028_export_and_backup_include_only_published_comparison_provenance(){run(async{
    let f=task028_fixture().await;let doc=task028_publish(&f,task028_graph()).await.unwrap();let repo=SqliteSelfModelRepository::new(f.db.clone());
    let export=f.path.with_extension("task028-export.json");crate::application::export_user_data_to_path(&repo,&export,30).await.unwrap();
    let value:Value=serde_json::from_slice(&std::fs::read(&export).unwrap()).unwrap();assert_eq!(value["candidateReview"]["nodes"],serde_json::to_value(&doc.nodes).unwrap());
    let backup=f.path.with_extension("task028-backup.sqlite");crate::application::create_database_backup_to_path(&repo,&backup).await.unwrap();let restored=Fixture::open(&backup).await;assert_eq!(serde_json::to_value(load(&restored).await.unwrap()).unwrap(),serde_json::to_value(doc).unwrap());
    restored.pool().close().await;let _=std::fs::remove_file(export);let _=std::fs::remove_file(backup);
});}
#[test]
fn task027_validated_comparison_provenance_survives_prior_semantic_indexing() {
    run(async {
        let f=Fixture::new().await;with_retrieval_schema(&f).await;
        if let Operation::Publish{nodes,..}=graph("a","past") {
            for node in nodes.iter().filter(|n|n.kind=="SEMANTIC_PROPOSAL") {
                let p=node.payload.as_ref().unwrap();crate::historical_retrieval::record(&f.db,crate::historical_retrieval::SemanticRecord{source_id:p["sourceId"].as_str().unwrap().into(),wire:p["wire"].clone(),provider_identity:p["providerIdentity"].clone()}).await.unwrap();
            }
        }
        f.published().await;
        let metadata:String=sqlx::query_scalar("SELECT source_metadata FROM history_semantics WHERE source_id='past'").fetch_one(f.db.pool()).await.unwrap();
        let p:Value=serde_json::from_str(&metadata).unwrap();assert_eq!(p["origin"],"USER_VOLUNTEERED");assert_eq!(p["episodeId"],"episode:past");
    });
}
#[test]
fn task027_native_candidate_source_correction_atomically_quarantines_retrieval() {
    run(async {
        let f=Fixture::new().await;with_retrieval_schema(&f).await;f.published().await;
        let doc=apply(&f.db,Request{expected_revision:1,operation:Operation::CorrectSource{source_id:"past".into(),details:"That account was wrong".into()}},20).await.unwrap();
        assert_eq!(doc.versions[0].validity,"STALE");
        let excluded:i64=sqlx::query_scalar("SELECT excluded FROM history_documents WHERE source_id='past'").fetch_one(f.db.pool()).await.unwrap();assert_eq!(excluded,1);
        let state:String=sqlx::query_scalar("SELECT state FROM history_semantics WHERE source_id='past'").fetch_one(f.db.pool()).await.unwrap();assert_eq!(state,"STALE");
        let r=crate::historical_retrieval::retrieve(&f.db,crate::historical_retrieval::Request{current_experience_id:"now".into(),history_allowed:true,excluded_sources:vec![],excluded_topics:vec![],from_ms:None,to_ms:None,selection_feedback_id:None,explicit_reference:None,top_k:None}).await.unwrap();
        assert!(!r.results.iter().any(|h|h.source["raw"]["id"]=="past"));
    });
}
#[test]
fn task027_rejected_candidate_never_becomes_history_but_raw_experience_survives() {
    run(async {
        let f=Fixture::new().await;f.published().await;
        apply(&f.db,review_request(1,1,"REJECT"),20).await.unwrap();with_retrieval_schema(&f).await;
        let r=crate::historical_retrieval::retrieve(&f.db,crate::historical_retrieval::Request{current_experience_id:"now".into(),history_allowed:true,excluded_sources:vec![],excluded_topics:vec![],from_ms:None,to_ms:None,selection_feedback_id:None,explicit_reference:None,top_k:None}).await.unwrap();
        let h=r.results.iter().find(|h|h.source["raw"]["id"]=="past").unwrap();
        assert_eq!(h.source["origin"],"USER_VOLUNTEERED");assert_eq!(h.source["episodeId"],"episode:past");
        assert!(h.semantic.is_some());assert_eq!(h.source["raw"]["text"],"My exercise plan changed and I stopped.");
        assert!(!r.results.iter().any(|h|h.source["raw"]["id"]=="a:candidate"));
    });
}

struct Fixture {
    path: PathBuf,
    db: SharedSqlitePool,
}
impl Fixture {
    async fn new() -> Self {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task025-tests");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join(format!(
            "review-{}-{}.sqlite",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let db = Self::open(&path).await;
        // Task025 compatibility fixture intentionally remains schema8.
        for migration in crate::migrations().into_iter().take(8) {
            sqlx::raw_sql(migration.sql)
                .execute(db.pool())
                .await
                .unwrap();
        }
        sqlx::query(
            "CREATE TABLE _sqlx_migrations(version INTEGER PRIMARY KEY,success BOOLEAN NOT NULL)",
        )
        .execute(db.pool())
        .await
        .unwrap();
        for version in 1..=8 {
            sqlx::query("INSERT INTO _sqlx_migrations VALUES (?,true)")
                .bind(version)
                .execute(db.pool())
                .await
                .unwrap();
        }
        sqlx::query(
            "INSERT INTO self_subjects (id,display_name,created_at_ms) VALUES ('owner','Test',1)",
        )
        .execute(db.pool())
        .await
        .unwrap();
        for (id, text) in [
            ("now", "I notice I stop when the plan changes."),
            ("past", "My exercise plan changed and I stopped."),
            ("new", "Another exercise plan changed and I stopped."),
        ] {
            sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES (?,'owner',?,1)").bind(id).bind(text).execute(db.pool()).await.unwrap();
        }
        Self { path, db }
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
    async fn reopen(&mut self) {
        self.db.pool().close().await;
        self.db = Self::open(&self.path).await;
    }
    async fn published(&self) -> Workspace {
        apply(
            &self.db,
            Request {
                expected_revision: 0,
                operation: graph("a", "past"),
            },
            10,
        )
        .await
        .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn node(id: String, kind: &str, payload: Value, dependencies: Vec<String>) -> Node {
    Node {
        id,
        kind: kind.into(),
        payload: Some(payload),
        dependencies,
        audit_links: vec![],
        created_at: 10,
        validity: "CURRENT".into(),
        invalidated_by: None,
    }
}
fn graph(prefix: &str, past: &str) -> Operation {
    let mut nodes = vec![];
    let mut entries = vec![];
    let mut semantics = vec![];
    for id in ["now", past] {
        let words = match id {
            "now" => "I notice I stop when the plan changes.",
            "past" => "My exercise plan changed and I stopped.",
            _ => "Another exercise plan changed and I stopped.",
        };
        let raw = json!({"id":id,"text":words,"submittedAtMs":1});
        let episode = format!("episode:{id}");
        let item = json!({"id":"item","kind":if id=="now"{"reflection"}else{"event"},"perspective":"user","modality":"reported","meaning":words,"support":{"sourceTurnId":id,"excerpt":words}});
        let root = format!("{prefix}:raw:{id}");
        let semantic = format!("{prefix}:semantic:{id}");
        nodes.push(node(
            root.clone(),
            "RAW_SOURCE",
            json!({"raw":raw,"origin":"USER_VOLUNTEERED","episodeId":episode}),
            vec![],
        ));
        nodes.push(node(semantic.clone(),"SEMANTIC_PROPOSAL",json!({"sourceId":id,"authority":"UNCONFIRMED","providerIdentity":{"provider":"ENGINEERING_FIXTURE"},"wire":{"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","sufficientForCurrentPurpose":true,"items":[item]}}),vec![root]));
        semantics.push(semantic.clone());
        entries.push(json!({"role":"SUPPORTING","context":"SAME_REVIEWED_CONTEXT","rationale":"User reports stopping after exercise plans change","independentSupportEligible":true,"source":{"sourceId":id,"raw":raw,"origin":"USER_VOLUNTEERED","episodeId":episode,"semanticNodeId":semantic,"providerIdentity":{"provider":"ENGINEERING_FIXTURE"},"items":[item]}}));
    }
    let set = format!("{prefix}:evidence");
    let reason = format!("{prefix}:reason");
    let candidate = format!("{prefix}:candidate");
    nodes.push(node(set.clone(),"EVIDENCE_SET",json!({"id":set,"claim":"I notice I stop when the plan changes.","frame":{"context":"selected exercise plans","scope":"POSSIBLE_RECURRING_PATTERN","explicitlyRequested":true,"historyAllowed":true},"currentSourceId":"now","examinedSourceIds":["now",past],"entries":entries,"authority":"UNCONFIRMED","selectedScopeComplete":true}),semantics));
    nodes.push(node(reason.clone(),"REASONING_PROPOSAL",json!({"id":reason,"authority":"REASONING_PROPOSAL","mechanism":"CONTROLLED_BOUNDED_RECURRENCE_V1","outcome":"CANDIDATE_PROPOSED","evidenceSetId":set,"unknowns":[],"alternatives":[],"eligibleSupportingSourceIds":["now",past],"temporalOrder":[],"temporalOrderComplete":false,"selfModelWriteAuthorized":false}),vec![set]));
    nodes.push(node(candidate.clone(),"CANDIDATE",json!({"candidateId":candidate,"statement":"I notice I stop when the plan changes.","statementKind":"RECURRENT_USER_REPORT_WITHIN_SELECTED_SCOPE","proposer":"SYSTEM","scope":{"kind":"POSSIBLE_RECURRING_PATTERN","context":"selected exercise plans","selectedSourceIds":["now",past],"reportedDates":[]},"supportingEvidence":["now",past],"counterevidence":[],"contextDifferences":[],"unknowns":[],"createdAt":10,"userReviewStatus":"PENDING","epistemicStatus":"TENTATIVE_SELECTED_EXPERIENCES_ONLY","reasoningProposalId":reason,"selfModelWriteAuthorized":false}),vec![reason]));
    Operation::Publish {
        nodes,
        candidate_node_id: candidate,
    }
}
fn review_request(revision: i64, version: i64, action: &str) -> Request {
    Request {
        expected_revision: revision,
        operation: Operation::Review {
            candidate_id: "a:candidate".into(),
            version,
            action: action.into(),
            details: None,
            retained_scope: None,
            changed_interpretation: None,
            correction_target: None,
        },
    }
}
fn run(f: impl std::future::Future<Output = ()>) {
    tauri::async_runtime::block_on(f);
}

#[test]
fn save_reopen_version_history_accept_no_evidence_or_self_model_write() {
    run(async {
        let mut f = Fixture::new().await;
        let original = f.published().await;
        f.reopen().await;
        assert_eq!(load(&f.db).await.unwrap().versions.len(), 1);
        let accepted = apply(&f.db, review_request(1, 1, "ACCEPT"), 20)
            .await
            .unwrap();
        f.reopen().await;
        let restored = load(&f.db).await.unwrap();
        assert_eq!(restored.versions.len(), 2);
        assert_eq!(restored.versions[1].lifecycle, "ACCEPTED");
        assert_eq!(original.versions[0].content, restored.versions[0].content);
        assert_eq!(
            original.versions[0].content.as_ref().unwrap()["supportingEvidence"],
            accepted.versions[1].content.as_ref().unwrap()["supportingEvidence"]
        );
        assert_eq!(restored.reviews[0].evidence_state, "CURRENT_AT_REVIEW");
        assert!(!restored.reviews[0].independent_evidence);
        assert_eq!(
            restored.reviews[0].evidence_node_id.as_deref(),
            Some("a:evidence")
        );
        for table in ["beliefs", "values", "belief_revisions", "value_revisions"] {
            let count: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM \"{table}\""))
                .fetch_one(f.db.pool())
                .await
                .unwrap();
            assert_eq!(count, 0);
        }
    });
}
#[test]
fn partial_keeps_old_version_and_creates_scoped_revision_input() {
    run(async {
        let mut f = Fixture::new().await;
        let first = f.published().await;
        let mut r = review_request(1, 1, "PARTIALLY_ACCEPT");
        if let Operation::Review {
            retained_scope,
            changed_interpretation,
            details,
            ..
        } = &mut r.operation
        {
            *retained_scope = Some("Exercise decisions only".into());
            *changed_interpretation = Some("Time pressure, not rest".into());
            *details = Some("This semester is busy".into());
        }
        let doc = apply(&f.db, r, 20).await.unwrap();
        assert_eq!(doc.versions[0].content, first.versions[0].content);
        assert_eq!(doc.versions[1].lifecycle, "PARTIALLY_SUPERSEDED");
        let input = doc
            .nodes
            .iter()
            .find(|n| Some(&n.id) == doc.versions[1].revision_input_id.as_ref())
            .unwrap();
        assert_eq!(input.kind, "REVISION_INPUT");
        assert_eq!(input.payload.as_ref().unwrap()["state"], "REVIEW_REQUIRED");
        f.reopen().await;
        assert_eq!(
            load(&f.db).await.unwrap().reviews[0].details.as_deref(),
            Some("This semester is busy")
        );
    });
}
#[test]
fn partial_without_scope_does_not_write() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        assert!(apply(&f.db, review_request(1, 1, "PARTIALLY_ACCEPT"), 20)
            .await
            .is_err());
        assert_eq!(load(&f.db).await.unwrap().revision, 1);
    });
}
#[test]
fn reject_persists_and_same_proof_cannot_regenerate_but_new_episode_can() {
    run(async {
        let mut f = Fixture::new().await;
        f.published().await;
        apply(&f.db, review_request(1, 1, "REJECT"), 20)
            .await
            .unwrap();
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert_eq!(doc.versions.last().unwrap().lifecycle, "REJECTED");
        assert_eq!(
            doc.nodes
                .iter()
                .find(|n| n.id == "a:candidate")
                .unwrap()
                .validity,
            "STALE"
        );
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 2,
                operation: graph("renamed", "past")
            },
            30
        )
        .await
        .is_err());
        let next = apply(
            &f.db,
            Request {
                expected_revision: 2,
                operation: graph("new-proof", "new"),
            },
            30,
        )
        .await
        .unwrap();
        assert_eq!(next.versions.last().unwrap().lifecycle, "PENDING");
    });
}
#[test]
fn rejected_evidence_cannot_be_relabelled_as_new_episode() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        apply(&f.db, review_request(1, 1, "REJECT"), 20)
            .await
            .unwrap();
        let mut operation = graph("fake-new", "past");
        if let Operation::Publish { nodes, .. } = &mut operation {
            nodes[0].payload.as_mut().unwrap()["episodeId"] = json!("fake");
        }
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 2,
                operation
            },
            30
        )
        .await
        .is_err());
    });
}
#[test]
fn correction_event_propagates_from_source_and_survives_restart() {
    run(async {
        let mut f = Fixture::new().await;
        f.published().await;
        let mut r = review_request(1, 1, "CORRECT");
        if let Operation::Review {
            details,
            correction_target,
            ..
        } = &mut r.operation
        {
            *details = Some("I did exercise at home".into());
            *correction_target = Some("a:raw:past".into());
        }
        let doc = apply(&f.db, r, 20).await.unwrap();
        for id in [
            "a:raw:past",
            "a:semantic:past",
            "a:evidence",
            "a:reason",
            "a:candidate",
        ] {
            assert_eq!(
                doc.nodes.iter().find(|n| n.id == id).unwrap().validity,
                "STALE"
            );
        }
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert_eq!(doc.reviews[0].event_type, "USER_CORRECTION_EVENT");
        assert_eq!(
            doc.reviews[0].details.as_deref(),
            Some("I did exercise at home")
        );
        assert_eq!(doc.versions.last().unwrap().validity, "STALE");
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 2,
                operation: graph("stale-source", "past")
            },
            30
        )
        .await
        .is_err());
    });
}
#[test]
fn direct_source_correction_invalidates_all_aliases() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        apply(
            &f.db,
            Request {
                expected_revision: 1,
                operation: graph("b", "new"),
            },
            11,
        )
        .await
        .unwrap();
        let doc = apply(
            &f.db,
            Request {
                expected_revision: 2,
                operation: Operation::CorrectSource {
                    source_id: "now".into(),
                    details: "My wording was wrong".into(),
                },
            },
            20,
        )
        .await
        .unwrap();
        assert!(doc.versions.iter().all(|v| v.validity == "STALE"));
        assert_eq!(doc.reviews[0].resulting_state, "REVIEW_REQUIRED");
    });
}
#[test]
fn interpretation_correction_does_not_invalidate_unrelated_source() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        let mut r = review_request(1, 1, "CORRECT");
        if let Operation::Review {
            details,
            correction_target,
            ..
        } = &mut r.operation
        {
            *details = Some("Wrong interpretation".into());
            *correction_target = Some("a:semantic:past".into());
        }
        let doc = apply(&f.db, r, 20).await.unwrap();
        assert_eq!(
            doc.nodes
                .iter()
                .find(|n| n.id == "a:raw:past")
                .unwrap()
                .validity,
            "CURRENT"
        );
        assert_eq!(
            doc.nodes
                .iter()
                .find(|n| n.id == "a:semantic:past")
                .unwrap()
                .validity,
            "STALE"
        );
    });
}
#[test]
fn defer_is_unresolved_not_rejection_or_psychological_inference() {
    run(async {
        let mut f = Fixture::new().await;
        let first = f.published().await;
        apply(&f.db, review_request(1, 1, "DEFER"), 20)
            .await
            .unwrap();
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert_eq!(doc.versions[1].lifecycle, "DEFERRED");
        assert_eq!(doc.versions[1].validity, "CURRENT");
        assert_eq!(
            doc.versions[1].content.as_ref().unwrap()["statement"],
            first.versions[0].content.as_ref().unwrap()["statement"]
        );
        assert!(doc.reviews[0].details.is_none());
        assert!(apply(&f.db, review_request(2, 2, "ACCEPT"), 30)
            .await
            .is_ok());
    });
}
#[test]
fn deletion_scrubs_all_versions_reviews_partial_input_and_raw_copies_atomically() {
    run(async {
        let mut f = Fixture::new().await;
        f.published().await;
        let mut r = review_request(1, 1, "PARTIALLY_ACCEPT");
        if let Operation::Review {
            details,
            retained_scope,
            changed_interpretation,
            ..
        } = &mut r.operation
        {
            *details = Some("My exercise plan changed and I stopped.".into());
            *retained_scope = Some("My exercise plan changed and I stopped.".into());
            *changed_interpretation = Some("My exercise plan changed and I stopped.".into());
        }
        apply(&f.db, r, 20).await.unwrap();
        let repo = SqliteSelfModelRepository::new(f.db.clone());
        repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new("past").unwrap())
            .await
            .unwrap();
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert!(doc
            .versions
            .iter()
            .all(|v| v.content.is_none() && v.validity == "INVALIDATED"));
        assert!(doc.reviews[0].details.is_none());
        assert!(doc.reviews[0].affected_scope.is_none());
        let serialized = serde_json::to_string(&doc).unwrap();
        assert!(!serialized.contains("My exercise plan changed and I stopped.")); // independent current source remains user-owned content
        assert!(doc
            .nodes
            .iter()
            .filter(|n| [
                "EVIDENCE_SET",
                "REASONING_PROPOSAL",
                "CANDIDATE",
                "REVISION_INPUT",
                "REVIEW_EVENT"
            ]
            .contains(&n.kind.as_str()))
            .all(|n| n.payload.is_none()));
        let snapshot = SqliteSelfModelRepository::new(f.db.clone())
            .load_portable_user_data_snapshot()
            .await
            .unwrap();
        assert!(snapshot.candidate_review.is_some());
        assert!(!serde_json::to_string(&snapshot.candidate_review)
            .unwrap()
            .contains("My exercise plan changed and I stopped."));
    });
}
#[test]
fn corrupted_workspace_rolls_back_raw_deletion() {
    run(async {
        let f = Fixture::new().await;
        sqlx::query("UPDATE candidate_review_workspace SET document='{}' WHERE id=1")
            .execute(f.db.pool())
            .await
            .unwrap();
        let repo = SqliteSelfModelRepository::new(f.db.clone());
        assert!(repo
            .delete_raw_user_turn(&crate::domain::RawUserTurnId::new("past").unwrap())
            .await
            .is_err());
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id='past'")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(count, 1);
    });
}
#[test]
fn stale_concurrent_review_cannot_overwrite_committed_state() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        apply(&f.db, review_request(1, 1, "REJECT"), 20)
            .await
            .unwrap();
        assert!(apply(&f.db, review_request(1, 1, "ACCEPT"), 21)
            .await
            .is_err());
        let doc = load(&f.db).await.unwrap();
        assert_eq!(doc.reviews.len(), 1);
        assert_eq!(doc.versions.last().unwrap().lifecycle, "REJECTED");
    });
}
#[test]
fn incorrect_version_even_with_fresh_revision_is_rejected() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        apply(&f.db, review_request(1, 1, "ACCEPT"), 20)
            .await
            .unwrap();
        assert!(apply(&f.db, review_request(2, 1, "REJECT"), 21)
            .await
            .is_err());
    });
}
#[test]
fn missing_or_changed_raw_source_blocks_publication() {
    run(async {
        let f = Fixture::new().await;
        sqlx::query("DELETE FROM raw_user_turns WHERE id='past'")
            .execute(f.db.pool())
            .await
            .unwrap();
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: graph("a", "past")
            },
            10
        )
        .await
        .is_err());
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn external_source_change_is_durably_reconciled_on_load() {
    run(async {
        let mut f = Fixture::new().await;
        f.published().await;
        // Deliberate external corruption in this disposable test database only.
        sqlx::query("DROP TRIGGER raw_user_turns_immutable")
            .execute(f.db.pool())
            .await
            .unwrap();
        sqlx::query("UPDATE raw_user_turns SET text='Changed' WHERE id='past'")
            .execute(f.db.pool())
            .await
            .unwrap();
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert_eq!(doc.versions[0].validity, "STALE");
        f.reopen().await;
        assert_eq!(load(&f.db).await.unwrap().versions[0].validity, "STALE");
    });
}
#[test]
fn publish_does_not_allow_cycles_or_orphan_content() {
    run(async {
        let f = Fixture::new().await;
        let mut op = graph("a", "past");
        if let Operation::Publish { nodes, .. } = &mut op {
            nodes.push(node(
                "orphan".into(),
                "SEMANTIC_PROPOSAL",
                json!({"claim":"a hidden durable conclusion"}),
                vec![],
            ));
        }
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: op
            },
            10
        )
        .await
        .is_err());
        let mut op = graph("a", "past");
        if let Operation::Publish { nodes, .. } = &mut op {
            nodes[0].dependencies.push("a:candidate".into());
        }
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: op
            },
            10
        )
        .await
        .is_err());
    });
}
#[test]
fn acceptance_or_elicited_origin_cannot_be_independent_proof() {
    run(async {
        let f = Fixture::new().await;
        let mut op = graph("a", "past");
        if let Operation::Publish { nodes, .. } = &mut op {
            nodes[0].payload.as_mut().unwrap()["origin"] = json!("USER_ACCEPTED_INTERPRETATION");
            nodes[4].payload.as_mut().unwrap()["entries"][0]["source"]["origin"] =
                json!("USER_ACCEPTED_INTERPRETATION");
        }
        assert!(apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: op
            },
            10
        )
        .await
        .is_err());
    });
}
#[test]
fn correction_requires_words_and_ancestral_target() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        assert!(apply(&f.db, review_request(1, 1, "CORRECT"), 20)
            .await
            .is_err());
        let mut r = review_request(1, 1, "CORRECT");
        if let Operation::Review {
            details,
            correction_target,
            ..
        } = &mut r.operation
        {
            *details = Some("wrong".into());
            *correction_target = Some("absent".into());
        }
        assert!(apply(&f.db, r, 20).await.is_err());
    });
}
#[test]
fn closed_operations_do_not_accept_self_model_mutation() {
    assert!(serde_json::from_value::<Request>(
        json!({"expectedRevision":0,"operation":{"type":"writeSelfModel","value":"x"}})
    )
    .is_err());
    assert!(serde_json::from_value::<Request>(json!({"expectedRevision":0,"operation":{"type":"review","candidateId":"x","version":1,"action":"ACCEPT","selfModelWriteAuthorized":true}})).is_err());
}

#[test]
fn malformed_schema_authority_and_internal_event_ids_fail_publication() {
    run(async {
        let f = Fixture::new().await;
        for fault in ["unknowns", "authority", "reserved"] {
            let mut op = graph("a", "past");
            if let Operation::Publish { nodes, .. } = &mut op {
                if fault == "reserved" {
                    nodes[0].id = "cr:1:7".into();
                } else {
                    let c = nodes.last_mut().unwrap().payload.as_mut().unwrap();
                    if fault == "unknowns" {
                        c["unknowns"] = Value::Null;
                    } else {
                        c["selfModelWriteAuthorized"] = json!(true);
                    }
                }
            }
            assert!(apply(
                &f.db,
                Request {
                    expected_revision: 0,
                    operation: op
                },
                10
            )
            .await
            .is_err());
        }
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn corrupt_validity_history_fails_closed_instead_of_reactivating() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        let mut doc = apply(&f.db, review_request(1, 1, "REJECT"), 20)
            .await
            .unwrap();
        doc.versions[0].validity = "CURRENT".into();
        sqlx::query("UPDATE candidate_review_workspace SET document=? WHERE id=1")
            .bind(serde_json::to_string(&doc).unwrap())
            .execute(f.db.pool())
            .await
            .unwrap();
        assert!(load(&f.db).await.is_err());
    });
}
#[test]
fn missing_candidate_store_does_not_block_independent_raw_capture() {
    run(async {
        let f = Fixture::new().await;
        sqlx::query("DROP TABLE candidate_review_workspace")
            .execute(f.db.pool())
            .await
            .unwrap();
        assert!(load(&f.db).await.is_err());
        let repo = SqliteSelfModelRepository::new(f.db.clone());
        let turn = crate::domain::RawUserTurn::new(
            crate::domain::RawUserTurnId::new("raw-only").unwrap(),
            crate::domain::SelfSubjectId::new("owner").unwrap(),
            "I can still record this.",
            20,
        )
        .unwrap();
        assert!(repo.create_raw_user_turn_atomic(&turn, None).await.is_ok());
        assert!(repo.load_portable_user_data_snapshot().await.is_err());
    });
}
#[test]
fn copied_connection_source_without_matching_dependency_is_rejected() {
    run(async {
        let f = Fixture::new().await;
        let mut request: Request = serde_json::from_str(include_str!(
            "../../tests/fixtures/task025-foundation-publication.json"
        ))
        .unwrap();
        if let Operation::Publish { nodes, .. } = &mut request.operation {
            for n in nodes.iter().filter(|n| n.kind == "RAW_SOURCE") {
                let raw = &n.payload.as_ref().unwrap()["raw"];
                sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES (?,'owner',?,?)").bind(text(raw,"id").unwrap()).bind(text(raw,"text").unwrap()).bind(raw["submittedAtMs"].as_i64().unwrap()).execute(f.db.pool()).await.unwrap();
            }
            nodes
                .iter_mut()
                .find(|n| n.kind == "CONNECTION")
                .unwrap()
                .payload
                .as_mut()
                .unwrap()["source"]["raw"]["text"] = json!("Unlinked private shadow");
        }
        assert!(apply(&f.db, request, 20).await.is_err());
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}
#[test]
fn json_export_and_database_backup_retain_durable_reviews() {
    run(async {
        let f = Fixture::new().await;
        f.published().await;
        apply(&f.db, review_request(1, 1, "REJECT"), 20)
            .await
            .unwrap();
        let repo = SqliteSelfModelRepository::new(f.db.clone());
        let export = f.path.with_extension("export.json");
        crate::application::export_user_data_to_path(&repo, &export, 30)
            .await
            .unwrap();
        let exported = std::fs::read(&export).unwrap();
        let _ = std::fs::remove_file(export);
        let value: Value = serde_json::from_slice(&exported).unwrap();
        assert_eq!(value["formatVersion"], 4);
        assert_eq!(value["sourceSchemaVersion"], 8);
        assert_eq!(
            value["candidateReview"]["reviews"][0]["eventType"],
            "REJECT"
        );
        let backup = f.path.with_extension("backup.sqlite");
        crate::application::create_database_backup_to_path(&repo, &backup)
            .await
            .unwrap();
        let restored = Fixture::open(&backup).await;
        let doc = load(&restored).await.unwrap();
        assert_eq!(doc.versions.last().unwrap().lifecycle, "REJECTED");
        restored.pool().close().await;
        let _ = std::fs::remove_file(backup);
    });
}
#[test]
fn actual_task024_frontend_publication_persists_and_reviews_after_restart() {
    run(async {
        let mut f = Fixture::new().await;
        let request: Request = serde_json::from_str(include_str!(
            "../../tests/fixtures/task025-foundation-publication.json"
        ))
        .unwrap();
        if let Operation::Publish { nodes, .. } = &request.operation {
            for n in nodes.iter().filter(|n| n.kind == "RAW_SOURCE") {
                let raw = &n.payload.as_ref().unwrap()["raw"];
                sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES (?,'owner',?,?)").bind(text(raw,"id").unwrap()).bind(text(raw,"text").unwrap()).bind(raw["submittedAtMs"].as_i64().unwrap()).execute(f.db.pool()).await.unwrap();
            }
        }
        let doc = apply(&f.db, request, 10).await.unwrap();
        let id = doc.versions[0].candidate_id.clone();
        f.reopen().await;
        let doc = load(&f.db).await.unwrap();
        assert!(doc.nodes.iter().any(|n| n.kind == "CONNECTION"));
        let reviewed = apply(
            &f.db,
            Request {
                expected_revision: 1,
                operation: Operation::Review {
                    candidate_id: id,
                    version: 1,
                    action: "ACCEPT".into(),
                    details: None,
                    retained_scope: None,
                    changed_interpretation: None,
                    correction_target: None,
                },
            },
            20,
        )
        .await
        .unwrap();
        assert_eq!(reviewed.versions.last().unwrap().lifecycle, "ACCEPTED");
    });
}
#[test]
fn candidate_correction_invalidates_a_later_dependent_candidate_durably() {
    run(async {
        let mut f = Fixture::new().await;
        f.published().await;
        let mut op = graph("b", "new");
        if let Operation::Publish { nodes, .. } = &mut op {
            let candidate = nodes.last_mut().unwrap();
            candidate.dependencies.push("a:candidate".into());
            candidate.payload.as_mut().unwrap()["relatedCandidate"] = json!("a:candidate");
        }
        apply(
            &f.db,
            Request {
                expected_revision: 1,
                operation: op,
            },
            11,
        )
        .await
        .unwrap();
        let mut r = review_request(2, 1, "CORRECT");
        if let Operation::Review { details, .. } = &mut r.operation {
            *details = Some("The understanding is wrong, not the raw reports".into());
        }
        let doc = apply(&f.db, r, 20).await.unwrap();
        assert!(doc.versions.iter().all(|v| v.validity == "STALE"));
        assert!(doc.reviews[0]
            .affected_nodes
            .contains(&"b:candidate".into()));
        f.reopen().await;
        assert_eq!(
            load(&f.db)
                .await
                .unwrap()
                .nodes
                .iter()
                .find(|n| n.id == "b:candidate")
                .unwrap()
                .validity,
            "STALE"
        );
    });
}
#[test]
fn schema7_upgrade_is_additive_preserves_sources_and_initializes_empty_workspace() {
    run(async {
        let f = Fixture::new().await;
        // Disposable schema7 fixture with user records, upgrade using the registered SQL.
        sqlx::query("DROP TABLE candidate_review_workspace")
            .execute(f.db.pool())
            .await
            .unwrap();
        sqlx::query("UPDATE app_metadata SET value='7' WHERE key='schema_version'")
            .execute(f.db.pool())
            .await
            .unwrap();
        sqlx::raw_sql(crate::migrations()[7].sql)
            .execute(f.db.pool())
            .await
            .unwrap();
        assert!(load(&f.db).await.unwrap().versions.is_empty());
        let words: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id='past'")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(words, "My exercise plan changed and I stopped.");
        assert_eq!(
            sqlx::query_scalar::<_, String>(
                "SELECT value FROM app_metadata WHERE key='schema_version'"
            )
            .fetch_one(f.db.pool())
            .await
            .unwrap(),
            "8"
        );
    });
}

#[path = "task073_governance_tests.rs"]
mod task073;
