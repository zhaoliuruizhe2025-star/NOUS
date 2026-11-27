// Input fixtures carry current-source semantics, never pairs or normalized propositions.
#[test]
fn task056_browser_receipt_from_native_transactions() {run(async {
    if std::env::var("NOUS_TASK056_BROWSER_RECEIPT").as_deref()!=Ok("1") {return;}
    let f=Fixture::version(14).await;
    crate::native_grounding_qa::seed(&f.db).await.unwrap();
    let before=crate::native_grounding::discover(&f.db).await.unwrap();
    crate::native_grounding_qa::correct(&f.db).await.unwrap();
    let after=crate::native_grounding::discover(&f.db).await.unwrap();
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("work/task056/browser/native-receipt.json");
    assert_eq!(path.file_name().unwrap(),"native-receipt.json");
    assert!(path.parent().unwrap().ends_with("work/task056/browser"));
    let mut output=std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap();
    use std::io::Write;
    output.write_all(serde_json::to_string(&json!({"synthetic":true,"source":"NOUS_RUST_NATIVE_SCHEMA14","before":before,"after":after})).unwrap().as_bytes()).unwrap();
    output.sync_all().unwrap();
    f.close().await;
});}
#[test]
fn task056_unpaired_discovery_and_formal_invalidation() {
    run(async {
        let mut f = Fixture::version(14).await;
        crate::native_grounding_qa::seed(&f.db).await.unwrap();
        let started = std::time::Instant::now();
        let before = crate::native_grounding::discover(&f.db).await.unwrap();
        let candidates = before["candidates"].as_array().unwrap();
        let counts = candidates.iter().fold(
            std::collections::BTreeMap::<String, usize>::new(),
            |mut m, c| {
                *m.entry(c["kind"].as_str().unwrap().into()).or_default() += 1;
                m
            },
        );
        println!(
            "Task056 unpaired inputs: {} propositions; {:?}; {} ms; diagnostics {}",
            before["propositions"].as_array().unwrap().len(),
            counts,
            started.elapsed().as_millis(),
            before["diagnostics"]
        );
        assert_eq!(before["propositions"].as_array().unwrap().len(), 8);
        assert!(before["propositions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["propositionKey"].is_null() && p["context"].is_null()));
        let withdrawal = candidates
            .iter()
            .find(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE")
            .expect("unpaired literal reference must be recalled");
        assert_eq!(withdrawal["sources"][0]["sourceId"], "task056-1");
        assert_eq!(withdrawal["sources"][1]["sourceId"], "task056-2");
        assert_eq!(withdrawal["authorized"], false);
        assert!(!withdrawal["ruleEvidence"].as_array().unwrap().is_empty());
        for c in candidates {
            if c["sources"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["sourceId"] == "task056-5" || p["sourceId"] == "task056-6")
            {
                assert_eq!(c["kind"], "NO_RELIABLE_RELATION");
            }
            if c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE" {
                assert_eq!(c["sources"][1]["sourceId"], "task056-2");
            }
        }
        assert!(candidates
            .iter()
            .any(|c| c["kind"] == "RECALLED_RELATION_UNKNOWN"));
        let context_pair = candidates
            .iter()
            .find(|c| {
                c["sources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["sourceId"] == "task056-3")
                    && c["sources"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|p| p["sourceId"] == "task056-4")
            })
            .expect("shared plan wording should recall the cross-context pair");
        assert_eq!(context_pair["kind"], "RECALLED_RELATION_UNKNOWN");
        println!("Task056 different-context planning pair recalled but not equated or called temporal change");
        // All mutations use supported native operations; no SQL edits to source state.
        crate::native_grounding_qa::correct(&f.db).await.unwrap();
        f.delete("task056-3").await;
        f.raw(
            "withdrawal-source",
            "The previous interpretation was incorrect.",
            1700000001000,
        )
        .await;
        correct(
            &f.db,
            CorrectionRequest {
                source_id: "task056-4".into(),
                correction_source_id: "withdrawal-source".into(),
                target_kind: "INTERPRETATION".into(),
            },
        )
        .await
        .unwrap();
        let raw = "I no longer believe “Preparation guarantees success.”.";
        let mut changed = wire("task056-2", raw, "opinion", raw);
        changed["items"][0]["perspective"] = json!("quotedThirdParty");
        changed["items"][0]["modality"] = json!("quoted");
        record(
            &f.db,
            SemanticRecord {
                source_id: "task056-2".into(),
                wire: changed,
                provider_identity: json!({"provider":"SYNTHETIC_REPLACEMENT"}),
            },
        )
        .await
        .unwrap();
        f.restart().await;
        let after = crate::native_grounding::discover(&f.db).await.unwrap();
        for p in after["propositions"].as_array().unwrap() {
            assert!(
                !["task056-1", "task056-3", "task056-4"].contains(&p["sourceId"].as_str().unwrap())
            );
            if p["sourceId"] == "task056-2" {
                assert_eq!(p["revision"], 2);
                assert_eq!(p["attribution"], "quotedThirdParty");
            }
        }
        assert!(!after["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE"));
        let revision: i64 =
            sqlx::query_scalar("SELECT revision FROM self_model_revision_workspace WHERE id=1")
                .fetch_one(f.db.pool())
                .await
                .unwrap();
        assert_eq!(revision, 0);
        let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(integrity, "ok");
        let fk: i64 = sqlx::query_scalar("SELECT count(*) FROM pragma_foreign_key_check")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        assert_eq!(fk, 0);
        println!("Task056 formal correction/deletion/revocation/replacement + restart: no old dependencies; SM revision 0; integrity ok; FK 0");
        f.close().await;
    });
}

#[test]
fn task056_user_selected_recall_is_not_semantic_authority_and_denial_is_symmetric() {
    run(async {
        let f = Fixture::version(14).await;
        crate::native_grounding_qa::seed(&f.db).await.unwrap();
        crate::beta_loop::advance(
            &f.db,
            crate::beta_loop::Advance {
                id: "task056-run".into(),
                source_id: "task056-7".into(),
                expected_revision: None,
                state: "SAVED".into(),
                snapshot: Some(json!({})),
                diagnostic: None,
                source_refs: vec!["task056-8".into()],
            },
        )
        .await
        .unwrap();
        let feedback = |id: &str, category: &str, deny_relation| crate::beta_loop::Feedback {
            id: id.into(),
            run_id: Some("task056-run".into()),
            candidate_id: None,
            revision_id: None,
            category: category.into(),
            details: None,
            effect_event: None,
            selected_source_id: Some("task056-8".into()),
            deny_relation,
        };
        crate::beta_loop::feedback(&f.db, feedback("task056-selected", "RETRIEVAL_MISS", false))
            .await
            .unwrap();
        let selected = crate::native_grounding::discover(&f.db).await.unwrap();
        let pair = selected["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| {
                c["recallRules"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|v| v == "FEEDBACK:task056-selected")
            })
            .expect("user selection must improve recall without a topic match");
        assert_ne!(pair["kind"], "EXPLICIT_WITHDRAWAL_CANDIDATE");
        assert_eq!(pair["authorized"], false);
        crate::beta_loop::feedback(
            &f.db,
            feedback("task056-denied", "IRRELEVANT_HISTORY", true),
        )
        .await
        .unwrap();
        let denied = crate::native_grounding::discover(&f.db).await.unwrap();
        assert!(!denied["candidates"].as_array().unwrap().iter().any(|c| {
            let ids = c["sources"].as_array().unwrap();
            ids.iter().any(|p| p["sourceId"] == "task056-7")
                && ids.iter().any(|p| p["sourceId"] == "task056-8")
        }));
        println!("Task056 explicit historical selection improves recall; not belief authority; rejected pair suppressed in both directions");
        f.close().await;
    });
}

#[test]
fn task056_literal_ambiguity_and_future_scope_do_not_become_revision() {
    run(async {
        let f = Fixture::version(14).await;
        crate::native_grounding_qa::seed(&f.db).await.unwrap();
        f.raw(
            "duplicate",
            "Preparation guarantees success.",
            1700000001000,
        )
        .await;
        f.semantic("duplicate", "opinion", "Preparation guarantees success.")
            .await;
        let ambiguous = crate::native_grounding::discover(&f.db).await.unwrap();
        assert!(!ambiguous["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE"));
        assert!(ambiguous["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["reason"] == "AMBIGUOUS_QUOTED_SOURCE"));
        f.delete("duplicate").await;
        let raw = "I no longer believe “Preparation guarantees success.”.";
        let mut w = wire("task056-2", raw, "correction", raw);
        w["items"][0]["temporalScope"] = json!("future");
        record(
            &f.db,
            SemanticRecord {
                source_id: "task056-2".into(),
                wire: w,
                provider_identity: json!({"provider":"SYNTHETIC_TEMPORAL_CONFLICT"}),
            },
        )
        .await
        .unwrap();
        let future = crate::native_grounding::discover(&f.db).await.unwrap();
        assert!(!future["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["kind"] == "EXPLICIT_WITHDRAWAL_CANDIDATE"));
        assert!(future["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["reason"] == "TEMPORAL_SCOPE_UNRESOLVED"));
        f.close().await;
    });
}
