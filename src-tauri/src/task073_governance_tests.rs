//! Task073: deterministic boundary evidence and isolated native QA preparation.
//! Synthetic engineering material, never model output or Owner data.
use super::*;

#[test]
fn higher_level_interpretation_cannot_pass_current_excerpt_contract() {
    run(async {
        let f = Fixture::new().await;
        let mut op = graph("abstract", "past");
        if let Operation::Publish { nodes, .. } = &mut op {
            for n in nodes {
                let p = n.payload.as_mut().unwrap();
                if n.kind == "CANDIDATE" {
                    p["statement"] =
                        json!("Disrupted plans may repeatedly make continuing exercise difficult.");
                }
                if n.kind == "EVIDENCE_SET" {
                    p["claim"] =
                        json!("Disrupted plans may repeatedly make continuing exercise difficult.");
                }
            }
        }
        let error = apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: op,
            },
            10,
        )
        .await
        .unwrap_err();
        assert!(
            format!("{error:?}").contains("User-grounded self-relevance required"),
            "{error:?}"
        );
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}

#[test]
fn counterevidence_cannot_be_preserved_in_a_current_candidate() {
    run(async {
        let f = Fixture::new().await;
        let mut op = graph("limited", "past");
        if let Operation::Publish { nodes, .. } = &mut op {
            let p = nodes
                .iter_mut()
                .find(|n| n.kind == "EVIDENCE_SET")
                .unwrap()
                .payload
                .as_mut()
                .unwrap();
            p["entries"][1]["role"] = json!("COUNTEREVIDENCE");
            p["entries"][1]["independentSupportEligible"] = json!(false);
        }
        let error = apply(
            &f.db,
            Request {
                expected_revision: 0,
                operation: op,
            },
            10,
        )
        .await
        .unwrap_err();
        assert!(
            format!("{error:?}").contains("Conflicting/corrected evidence"),
            "{error:?}"
        );
        assert!(load(&f.db).await.unwrap().versions.is_empty());
    });
}

#[test]
#[ignore = "Explicit synthetic Task073 QA session creation only"]
fn seed_task072_positive_native_path() {
    use crate::domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId};
    run(async {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(root.ends_with("task073-discovery"));
        let directory = root.join("work/qa-sessions/session-073000000001");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("nous-qa.db");
        assert!(!path.exists(), "Fresh QA database required");
        let db = Fixture::open(&path).await;
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql)
                .execute(db.pool())
                .await
                .unwrap();
        }
        sqlx::query("CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL)")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("INSERT INTO qa_sandbox_identity VALUES ('session-073000000001')")
            .execute(db.pool())
            .await
            .unwrap();
        let subject =
            SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic Task073").unwrap();
        let repo = SqliteSelfModelRepository::new(db.clone());
        let op = graph("task072-positive", "past");
        if let Operation::Publish { nodes, .. } = &op {
            let mut first = true;
            for n in nodes.iter().filter(|n| n.kind == "RAW_SOURCE") {
                let p = n.payload.as_ref().unwrap();
                let raw = &p["raw"];
                let id = raw["id"].as_str().unwrap();
                let turn = RawUserTurn::new(
                    RawUserTurnId::new(id).unwrap(),
                    SelfSubjectId::new("self").unwrap(),
                    raw["text"].as_str().unwrap(),
                    1,
                )
                .unwrap();
                repo.create_raw_user_turn_atomic(&turn, if first { Some(&subject) } else { None })
                    .await
                    .unwrap();
                first = false;
                crate::beta_loop::source_provenance(
                    &db,
                    id,
                    "USER_VOLUNTEERED",
                    Some(format!("episode:{id}")),
                )
                .await
                .unwrap();
            }
            for n in nodes.iter().filter(|n| n.kind == "SEMANTIC_PROPOSAL") {
                let p = n.payload.as_ref().unwrap();
                crate::historical_retrieval::record(
                    &db,
                    crate::historical_retrieval::SemanticRecord {
                        source_id: p["sourceId"].as_str().unwrap().into(),
                        wire: p["wire"].clone(),
                        provider_identity: p["providerIdentity"].clone(),
                    },
                )
                .await
                .unwrap();
            }
        }
        let published = apply(
            &db,
            Request {
                expected_revision: 0,
                operation: op,
            },
            10,
        )
        .await
        .unwrap();
        assert_eq!(published.versions.len(), 1);
        std::fs::write(
            directory.join("seed-candidate.json"),
            serde_json::to_vec_pretty(&published).unwrap(),
        )
        .unwrap();
        std::fs::write(
            directory.join("qa.json"),
            r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"REOPEN"}"#,
        )
        .unwrap();
        db.pool().close().await;
    });
}
