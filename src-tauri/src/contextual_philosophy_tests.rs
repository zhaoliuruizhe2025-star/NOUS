use super::*;
use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    persistence::SqliteSelfModelRepository,
};
use sqlx::sqlite::SqlitePoolOptions;

#[test]
fn contextual_philosophy_only_publishes_bounded_distinct_localized_cards() {
    let card = |title: &str, argument: &str| Perspective {
        title: title.into(),
        argument: argument.into(),
        limit: "A counterexample could change this.".into(),
    };
    assert!(valid(
        &[card(
            "A promise",
            "A promise may change what the other person can plan."
        )],
        "en"
    ));
    assert!(!valid(
        &[card(
            "A promise",
            "A fabricated quotation is “never apologize”."
        )],
        "en"
    ));
    assert!(!valid(
        &[card("一个承诺", "承诺改变了对方可以合理期待什么。")],
        "en"
    ));
    assert!(!valid(
        &[
            card("A promise", "Same argument"),
            card("Other title", "Same argument")
        ],
        "en"
    ));
    assert!(valid(&[], "zh-CN"));
    assert!(!permits_exploration(
        "Please don’t analyze this. A promise is a serious thing."
    ));
    assert!(!permits_exploration("请不要分析。守约对我很重要。"));
}

async fn source_database() -> (SharedSqlitePool, SelfSubject) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let db = SharedSqlitePool::from_test_pool(pool);
    for migration in crate::migrations() {
        sqlx::raw_sql(migration.sql)
            .execute(db.pool())
            .await
            .unwrap();
    }
    let subject = SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic").unwrap();
    (db, subject)
}

async fn store_thought(
    db: &SharedSqlitePool,
    id: &str,
    text: &str,
    subject: Option<&SelfSubject>,
    volunteered: bool,
) {
    let turn = RawUserTurn::new(
        RawUserTurnId::new(id).unwrap(),
        SelfSubjectId::new("self").unwrap(),
        text,
        1793890000000,
    )
    .unwrap();
    SqliteSelfModelRepository::new(db.clone())
        .create_raw_user_turn_atomic(&turn, subject)
        .await
        .unwrap();
    if volunteered {
        crate::beta_loop::source_provenance(db, id, "USER_VOLUNTEERED", Some(id.into()))
            .await
            .unwrap();
    }
    history::record(db, history::SemanticRecord {
        source_id: id.into(), provider_identity: json!({"provider":"synthetic"}),
        wire: json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[{
            "id":"thought","kind":"thought","perspective":"user","modality":"reported","temporalScope":"past","meaning":text,
            "support":{"sourceTurnId":id,"excerpt":text}}]}),
    }).await.unwrap();
}

#[test]
fn contextual_philosophy_source_is_exact_and_rejection_removes_it() {
    tauri::async_runtime::block_on(async {
        let (db, subject) = source_database().await;
        for (id, text) in [
            ("selected", "Does an apology count if I am not forgiven?"),
            ("legacy", "Is a promise always binding?"),
            ("elicited", "Does a promise always bind?"),
            (
                "withdrawn",
                "Please don't analyze this. A promise has weight.",
            ),
            ("care", "I might hurt myself tonight."),
        ] {
            store_thought(
                &db,
                id,
                text,
                (id == "selected").then_some(&subject),
                id != "legacy" && id != "elicited",
            )
            .await;
        }
        sqlx::query("UPDATE history_semantics SET source_metadata=? WHERE source_id='elicited'")
            .bind(json!({"origin":"UNKNOWN_ORIGIN","elicitedBy":{"sourceId":"selected","questionOrProposalId":"synthetic-question","neutral":true}}).to_string())
            .execute(db.pool()).await.unwrap();
        let request = |id: &str, revision| Request {
            source_id: id.into(),
            revision,
            item_id: "thought".into(),
            locale: "en".into(),
            mirror: None,
            ticket: Ticket {
                session: String::new(),
                sequence: 0,
                request: 0,
            },
        };
        let first = load_anchor(&db, &request("selected", 1))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(first.excerpt, "Does an apology count if I am not forgiven?");
        let legacy = load_anchor(&db, &request("legacy", 1))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(legacy.excerpt, "Is a promise always binding?");
        let (legacy_item, _) = selected_source(&db, "legacy", Some("thought"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(legacy_item["sourceOrigin"], "UNKNOWN_ORIGIN");
        assert!(selected_source(&db, "legacy", None)
            .await
            .unwrap()
            .is_none());
        assert!(selected_source(&db, "legacy", Some("different-item"))
            .await
            .unwrap()
            .is_none());
        assert!(load_anchor(&db, &request("elicited", 1))
            .await
            .unwrap()
            .is_none());
        sqlx::query("INSERT INTO interpretation_reviews VALUES ('material:legacy:thought',1,'legacy','old','old','thought','REJECT',1)")
            .execute(db.pool()).await.unwrap();
        assert!(load_anchor(&db, &request("legacy", 1))
            .await
            .unwrap()
            .is_none());
        sqlx::query("DELETE FROM interpretation_reviews WHERE source_id='legacy'")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='legacy'")
            .execute(db.pool())
            .await
            .unwrap();
        assert!(load_anchor(&db, &request("legacy", 1))
            .await
            .unwrap()
            .is_none());
        sqlx::query("UPDATE history_semantics SET state='CURRENT' WHERE source_id='legacy'")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("INSERT INTO story_calibration_versions VALUES ('calibration','belief','legacy',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',1)")
            .execute(db.pool()).await.unwrap();
        assert!(load_anchor(&db, &request("legacy", 1))
            .await
            .unwrap()
            .is_none());
        assert!(load_anchor(&db, &request("selected", 2))
            .await
            .unwrap()
            .is_none());
        assert!(load_anchor(&db, &request("withdrawn", 1))
            .await
            .unwrap()
            .is_none());
        assert!(load_anchor(&db, &request("care", 1))
            .await
            .unwrap()
            .is_none());
        sqlx::query("INSERT INTO interpretation_reviews VALUES ('material:selected:thought',1,'selected','old','old','thought','REJECT',1)")
            .execute(db.pool()).await.unwrap();
        assert!(load_anchor(&db, &request("selected", 1))
            .await
            .unwrap()
            .is_none());
        sqlx::query("DELETE FROM interpretation_reviews WHERE source_id='selected'")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='selected'")
            .execute(db.pool())
            .await
            .unwrap();
        assert!(load_anchor(&db, &request("selected", 1))
            .await
            .unwrap()
            .is_none());
    });
}

#[test]
#[ignore = "Explicit local Gemma CUDA check on synthetic inputs only"]
fn contextual_philosophy_gemma_smoke() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    let profile_path = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("NOUS/local-model-profile-v1.json");
    let profile: Value = serde_json::from_slice(&fs::read(profile_path).unwrap()).unwrap();
    assert_eq!(profile["backend"], "CUDA");
    let runtime = Path::new(profile["runtimePath"].as_str().unwrap());
    let model = Path::new(profile["modelPath"].as_str().unwrap());
    crate::semantic_provider::verify_assets(runtime, model).unwrap();
    let provider = LocalSemanticProvider::default();
    let out = PathBuf::from(std::env::var_os("NOUS_RESEARCH_ARTIFACTS").unwrap());
    provider.set_secret_dir(out.join("task084-model-secrets"));
    provider.configure(runtime.into(), model.into()).unwrap();
    let identity = serde_json::to_value(provider.warm()).unwrap();
    assert_eq!(identity["available"], true);
    assert_eq!(identity["identity"]["provider"], "Gemma 4 12B IT QAT Q4_0");
    assert_eq!(identity["identity"]["actualCudaPlacement"]["offloaded"], 49);
    let legacy_excerpt = tauri::async_runtime::block_on(async {
        let (db, subject) = source_database().await;
        store_thought(
            &db,
            "synthetic-legacy",
            "I am tempted to think that an apology only counts if the person forgives me.",
            Some(&subject),
            false,
        )
        .await;
        let (item, _) = selected_source(&db, "synthetic-legacy", Some("thought"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(item["sourceOrigin"], "UNKNOWN_ORIGIN");
        item["excerpt"].as_str().unwrap().to_owned()
    });
    let results: Vec<_> = [
        ("en", legacy_excerpt.as_str()),
        (
            "zh-CN",
            "我把每一次休息都当成提高效率的手段，但我怀疑这样会让我永远无法真正休息。",
        ),
        ("en", "The bus arrives at 8:15."),
        ("zh-CN", "文件夹里有六个文件。"),
    ]
    .into_iter()
    .map(|(locale, excerpt)| {
        let result = generate(
            &provider,
            excerpt,
            locale,
            Arc::new(AtomicBool::new(false)),
            None,
        );
        let diagnostic = if excerpt.len() > 40
            && result
                .as_ref()
                .ok()
                .is_none_or(|value| value["status"] != "READY")
        {
            provider
                .contextual_proposal(
                    excerpt,
                    proposal_payload(excerpt, locale),
                    Arc::new(AtomicBool::new(false)),
                )
                .ok()
                .map(|r| r["parsed"].clone())
        } else {
            None
        };
        json!({"locale":locale,"syntheticExcerpt":excerpt,"result":result,"diagnostic":diagnostic})
    })
    .collect();
    provider.shutdown();
    let receipt = json!({"model":identity["identity"],"examples":results,"englishPositiveSource":"EXACT_SYNTHETIC_LEGACY_ITEM_UNKNOWN_ORIGIN"});
    fs::write(
        out.join("contextual-philosophy-gemma.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
    assert_eq!(results[0]["result"]["Ok"]["status"], "READY");
    assert_eq!(results[1]["result"]["Ok"]["status"], "READY");
    assert_eq!(results[2]["result"]["Ok"]["status"], "NO_PERSPECTIVE");
    assert_eq!(results[3]["result"]["Ok"]["status"], "NO_PERSPECTIVE");
}

// Build an ordinary governed CR-v1 reading using the existing public synthetic
// fixture. Its second record supplies evidence but has no philosophical item.
async fn mirror_fixture(db: &SharedSqlitePool, subject: &SelfSubject) -> Value {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/task025-foundation-publication.json"
    ))
    .unwrap();
    let nodes = fixture["operation"]["nodes"].as_array().unwrap();
    let repo = SqliteSelfModelRepository::new(db.clone());
    for (index, node) in nodes
        .iter()
        .filter(|n| n["kind"] == "RAW_SOURCE")
        .enumerate()
    {
        let source = &node["payload"];
        let raw = &source["raw"];
        let id = raw["id"].as_str().unwrap();
        let turn = RawUserTurn::new(
            RawUserTurnId::new(id).unwrap(),
            SelfSubjectId::new("self").unwrap(),
            raw["text"].as_str().unwrap(),
            raw["submittedAtMs"].as_i64().unwrap(),
        )
        .unwrap();
        repo.create_raw_user_turn_atomic(&turn, (index == 0).then_some(subject))
            .await
            .unwrap();
        crate::beta_loop::source_provenance(
            db,
            id,
            "USER_VOLUNTEERED",
            source["episodeId"].as_str().map(str::to_owned),
        )
        .await
        .unwrap();
    }
    for node in nodes.iter().filter(|n| n["kind"] == "SEMANTIC_PROPOSAL") {
        let sem = &node["payload"];
        history::record(
            db,
            history::SemanticRecord {
                source_id: sem["sourceId"].as_str().unwrap().into(),
                provider_identity: json!({"provider":"synthetic"}),
                wire: sem["wire"].clone(),
            },
        )
        .await
        .unwrap();
    }
    let state = crate::candidate_review::apply(db, serde_json::from_value(fixture).unwrap(), 10)
        .await
        .unwrap();
    serde_json::to_value(state).unwrap()
}

async fn mirror_review(db: &SharedSqlitePool, state: &Value, action: &str) -> Value {
    let version = state["versions"].as_array().unwrap().last().unwrap();
    let request = json!({"expectedRevision":state["revision"],"operation":{
        "type":"review","candidateId":version["candidateId"],"version":version["version"],"action":action
    }});
    serde_json::to_value(
        crate::candidate_review::apply(db, serde_json::from_value(request).unwrap(), 20)
            .await
            .unwrap(),
    )
    .unwrap()
}

async fn mirror_authorize(db: &SharedSqlitePool, state: &Value) -> Value {
    let version = state["versions"].as_array().unwrap().last().unwrap();
    let request = json!({"expectedRevision":0,"operation":{"type":"proposeCandidate",
        "candidateId":version["candidateId"],"candidateVersion":version["version"],"revisionType":"ADD"}});
    let proposed = serde_json::to_value(
        crate::self_model::apply(db, serde_json::from_value(request).unwrap(), 30)
            .await
            .unwrap(),
    )
    .unwrap();
    let proposal = proposed["proposals"].as_array().unwrap().last().unwrap();
    let request = json!({"expectedRevision":proposed["revision"],"operation":{"type":"decide",
        "proposalId":proposal["id"],"proposalVersion":proposal["version"],"action":"AUTHORIZE"}});
    serde_json::to_value(
        crate::self_model::apply(db, serde_json::from_value(request).unwrap(), 40)
            .await
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn mirror_philosophy_revalidates_current_reading_and_all_cited_sources_without_writes() {
    tauri::async_runtime::block_on(async {
        let (db, subject) = source_database().await;
        let state = mirror_fixture(&db, &subject).await;
        let candidate_id = state["versions"][0]["candidateId"]
            .as_str()
            .unwrap()
            .to_owned();
        let pending = mirror::Reading::Candidate {
            candidate_id: candidate_id.clone(),
            version: 1,
        };
        let (item, prov) = selected_reading(&db, "current", None, &pending)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(item["itemId"], "relevance");
        assert_eq!(prov.reading.as_ref().unwrap()["status"], "PROVISIONAL");
        assert!(selected_reading(&db, "prior", None, &pending)
            .await
            .unwrap()
            .is_none());
        let live = mirror_review(&db, &state, "ACCEPT").await;
        assert!(selected_reading(&db, "current", None, &pending)
            .await
            .unwrap()
            .is_none());
        let accepted = mirror::Reading::Candidate {
            candidate_id,
            version: 2,
        };
        let active = mirror_authorize(&db, &live).await;
        let version_id = active["versions"][0]["versionId"]
            .as_str()
            .unwrap()
            .to_owned();
        let authorized = mirror::Reading::Authorized { version_id };
        let (_, auth) = selected_reading(&db, "current", None, &authorized)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            auth.reading.as_ref().unwrap()["status"],
            "AUTHORIZED_WITHIN_SCOPE"
        );
        assert_eq!(auth.excerpt, prov.excerpt);
        assert_ne!(reading_binding(&prov), reading_binding(&auth));

        let old_wire: String =
            sqlx::query_scalar("SELECT wire FROM history_semantics WHERE source_id='prior'")
                .fetch_one(db.pool())
                .await
                .unwrap();
        // A replacement semantic item on the unselected record arrives before
        // CR reconciliation. Both forms of preview fail against the saved proof.
        let later = old_wire.replace("那天我也没继续安排锻炼", "那天没继续安排锻炼");
        assert_ne!(old_wire, later);
        sqlx::query(
            "UPDATE history_semantics SET wire=?,revision=revision+1 WHERE source_id='prior'",
        )
        .bind(later)
        .execute(db.pool())
        .await
        .unwrap();
        let revisions =
            "SELECT c.revision,m.revision FROM candidate_review_workspace c, self_model_revision_workspace m";
        let before = sqlx::query_as::<_, (i64, i64)>(revisions)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert!(selected_reading(&db, "current", None, &accepted)
            .await
            .unwrap()
            .is_none());
        assert!(selected_reading(&db, "current", None, &authorized)
            .await
            .unwrap()
            .is_none());
        assert_eq!(
            sqlx::query_as::<_, (i64, i64)>(revisions)
                .fetch_one(db.pool())
                .await
                .unwrap(),
            before
        );

        sqlx::query(
            "UPDATE history_semantics SET wire=?,revision=revision-1 WHERE source_id='prior'",
        )
        .bind(old_wire)
        .execute(db.pool())
        .await
        .unwrap();
        let rejected = mirror_review(&db, &live, "REJECT").await;
        let version = rejected["versions"].as_array().unwrap().last().unwrap();
        let rejected = mirror::Reading::Candidate {
            candidate_id: version["candidateId"].as_str().unwrap().into(),
            version: version["version"].as_i64().unwrap(),
        };
        assert!(selected_reading(&db, "current", None, &rejected)
            .await
            .unwrap()
            .is_none());
    });
}

#[test]
#[ignore = "Explicit Task096 CUDA check on two nonprivate selections"]
fn mirror_philosophy_gemma_smoke() {
    use std::{
        fs,
        path::{Path, PathBuf},
    };
    let profile_path = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("NOUS/local-model-profile-v1.json");
    let profile: Value = serde_json::from_slice(&fs::read(profile_path).unwrap()).unwrap();
    assert_eq!(profile["backend"], "CUDA");
    let runtime = Path::new(profile["runtimePath"].as_str().unwrap());
    let model = Path::new(profile["modelPath"].as_str().unwrap());
    crate::semantic_provider::verify_assets(runtime, model).unwrap();
    let provider = LocalSemanticProvider::default();
    let out = PathBuf::from(std::env::var_os("NOUS_RESEARCH_ARTIFACTS").unwrap());
    provider.set_secret_dir(out.join("task096-model-secrets"));
    provider.configure(runtime.into(), model.into()).unwrap();
    let identity = serde_json::to_value(provider.warm()).unwrap();
    assert_eq!(identity["available"], true);
    assert_eq!(identity["identity"]["provider"], "Gemma 4 12B IT QAT Q4_0");
    assert_eq!(identity["identity"]["actualCudaPlacement"]["offloaded"], 49);
    let cases = [
        (
            "en",
            "I am tempted to think that an apology only counts if the person forgives me.",
            json!({"status":"PROVISIONAL","statement":"The reading makes reconciliation a condition of a meaningful apology.","scope":"repairing a friendship","hasLimitingEvidence":true}),
        ),
        (
            "zh-CN",
            "我把每一次休息都当成提高效率的手段，但我怀疑这样会让我永远无法真正休息。",
            json!({"status":"AUTHORIZED_WITHIN_SCOPE","statement":"在安排工作间歇时，我倾向于用恢复工作效率的标准判断休息的价值。","scope":"工作间歇","scopeDates":{"from":"2025-01-01","through":"2025-02-01"}}),
        ),
    ];
    let results: Vec<_> = cases
        .into_iter()
        .map(|(locale, excerpt, reading)| {
            let result = generate(
                &provider,
                excerpt,
                locale,
                Arc::new(AtomicBool::new(false)),
                Some(&reading),
            );
            let diagnostic = if result.as_ref().ok().is_none_or(|value| value["status"] != "READY") {
                provider.contextual_proposal(excerpt,
                    with_reading(proposal_payload(excerpt, locale), Some(&reading), locale, false),
                    Arc::new(AtomicBool::new(false))).ok().map(|value| value["parsed"].clone())
            } else { None };
            json!({"locale":locale,"syntheticExcerpt":excerpt,"reading":reading,"result":result,"proposalDiagnostic":diagnostic})
        })
        .collect();
    provider.shutdown();
    fs::write(
        out.join("mirror-philosophy-gemma.json"),
        serde_json::to_vec_pretty(&json!({"model":identity["identity"],"examples":results}))
            .unwrap(),
    )
    .unwrap();
    for row in results {
        assert_eq!(row["result"]["Ok"]["status"], "READY", "{row}");
        assert!(
            row["result"]["Ok"]["perspectives"]
                .as_array()
                .unwrap()
                .len()
                >= 2,
            "{row}"
        );
    }
}

#[test]
#[ignore = "One explicit nonprivate Task096 WebView2 fixture"]
fn seed_mirror_philosophy_webview() {
    tauri::async_runtime::block_on(async {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let session = root.join("work/qa-sessions/session-096000000001");
        std::fs::create_dir_all(session.parent().unwrap()).unwrap();
        std::fs::create_dir(&session).unwrap();
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(session.join("nous-qa.db"))
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        sqlx::raw_sql(
            "CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL);
            INSERT INTO qa_sandbox_identity VALUES ('session-096000000001');
            UPDATE app_metadata SET value='false' WHERE key='automatic_understanding';",
        )
        .execute(&pool)
        .await
        .unwrap();
        let db = SharedSqlitePool::from_test_pool(pool);
        let subject = SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic").unwrap();
        let pending = mirror_fixture(&db, &subject).await;
        let accepted = mirror_review(&db, &pending, "ACCEPT").await;
        mirror_authorize(&db, &accepted).await;
        db.pool().close().await;
        std::fs::write(
            session.join("qa.json"),
            r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"REOPEN"}"#,
        )
        .unwrap();
    });
}

#[test]
fn contextual_philosophy_mirror_rejects_guaranteed_results_and_combined_fields() {
    let card = |argument: &str, limit: &str| Perspective {
        title: "A conceptual test".into(),
        argument: argument.into(),
        limit: limit.into(),
    };
    assert!(!valid_reading(&[card(
        "This ensures that the relationship is repaired.",
        "A relationship has more than one party."
    )]));
    assert!(!valid_reading(&[card(
        "An apology can acknowledge harm. Limit: It can be unwelcome.",
        "It can be unwelcome."
    )]));
    assert!(valid_reading(&[card(
        "The criterion of accountability asks whether harm was acknowledged.",
        "Acknowledgment alone leaves repair open."
    )]));
}
