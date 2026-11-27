async fn cm_raw(f: &Fixture, id: &str, text: &str, modality: &str, perspective: &str, time: &str) {
    let raw = crate::domain::RawUserTurn::new(
        crate::domain::RawUserTurnId::new(id).unwrap(),
        crate::domain::SelfSubjectId::new("self").unwrap(),
        text,
        1700000000000,
    )
    .unwrap();
    crate::persistence::SqliteSelfModelRepository::new(f.db.clone())
        .create_raw_user_turn_atomic(&raw, None)
        .await
        .unwrap();
    let mut w = wire(id, text, "opinion", text);
    w["items"][0]["modality"] = json!(modality);
    w["items"][0]["perspective"] = json!(perspective);
    w["items"][0]["temporalScope"] = json!(time);
    record(
        &f.db,
        SemanticRecord {
            source_id: id.into(),
            wire: w,
            provider_identity: json!({"provider":"SYNTHETIC_SCHEMA_ONLY"}),
        },
    )
    .await
    .unwrap();
}
async fn cm_fixture() -> Fixture {
    let f = Fixture::version(14).await;
    for (id, text) in [
        ("a", "The door needs a quiet hinge."),
        ("b", "I leave space before replying."),
        ("c", "Slow rivers shape granite."),
        ("later", "The door needs a quiet hinge."),
        ("condition", "At work the door needs a quiet hinge."),
    ] {
        cm_raw(&f, id, text, "reported", "user", "current").await;
    }
    cm_raw(
        &f,
        "quoted",
        "The door needs a quiet hinge.",
        "quoted",
        "quotedThirdParty",
        "current",
    )
    .await;
    cm_raw(
        &f,
        "negative",
        "The door does not need a quiet hinge.",
        "negated",
        "user",
        "current",
    )
    .await;
    f
}
fn cm_prop(d: &Value, id: &str) -> Value {
    d["base"]["propositions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["sourceId"] == id)
        .unwrap()
        .clone()
}
fn cm_pair(d: &Value, a: &str, b: &str) -> bool {
    d["additionalCandidates"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["sources"][0]["sourceId"] == a && c["sources"][1]["sourceId"] == b)
}
#[test]
fn task057_recall_gain_scope_no_transitivity_and_revoke() {
    run(async {
        let mut f = cm_fixture().await;
        let before = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(!before["base"]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["sources"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["sourceId"] == "later")
                && c["sources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["sourceId"] == "b")));
        crate::concept_memory::confirm(&f.db, "ab", cm_prop(&before, "a"), cm_prop(&before, "b"))
            .await
            .unwrap();
        let linked = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(cm_pair(&linked, "later", "b"));
        for id in ["quoted", "negative", "condition"] {
            assert!(!cm_pair(&linked, id, "b"));
        }
        assert!(crate::concept_memory::confirm(
            &f.db,
            "bad",
            cm_prop(&before, "quoted"),
            cm_prop(&before, "b")
        )
        .await
        .is_err());
        crate::concept_memory::confirm(&f.db, "bc", cm_prop(&before, "b"), cm_prop(&before, "c"))
            .await
            .unwrap();
        let chain = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(!cm_pair(&chain, "later", "c"));
        crate::concept_memory::revoke(&f.db, "ab", "revoke-ab")
            .await
            .unwrap();
        f.restart().await;
        let revoked = crate::concept_memory::discover(&f.db).await.unwrap();
        assert!(!cm_pair(&revoked, "later", "b"));
        assert_eq!(revoked["base"], before["base"]);
        let rev: i64 =
            sqlx::query_scalar("SELECT revision FROM self_model_revision_workspace WHERE id=1")
                .fetch_one(f.db.pool())
                .await
                .unwrap();
        assert_eq!(rev, 0);
        if std::env::var("NOUS_TASK057_RECEIPT").as_deref() == Ok("1") {
            use std::io::Write;
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("work/task057/native-receipt.json");
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .unwrap();
            file.write_all(
                json!({"before":before,"linked":linked,"revoked":revoked})
                    .to_string()
                    .as_bytes(),
            )
            .unwrap();
        }
        println!("Unlabelled query later: baseline missed b; direct confirmed association recalled b; third-party/negation/context expansion blocked; no A-C closure; revoke survives restart; SM revision0");
        f.close().await;
    });
}
#[test]
fn task057_formal_source_changes_invalidate_links() {
    run(async {
        for operation in [
            "correct",
            "delete",
            "replace",
            "revoke-semantic",
            "time",
            "attribution",
        ] {
            let mut f = cm_fixture().await;
            let d = crate::concept_memory::discover(&f.db).await.unwrap();
            crate::concept_memory::confirm(&f.db, "ab", cm_prop(&d, "a"), cm_prop(&d, "b"))
                .await
                .unwrap();
            match operation {
                "delete" => f.delete("a").await,
                "correct" | "revoke-semantic" => {
                    cm_raw(
                        &f,
                        "fix",
                        "The earlier account was inaccurate.",
                        "reported",
                        "user",
                        "current",
                    )
                    .await;
                    correct(
                        &f.db,
                        CorrectionRequest {
                            source_id: "a".into(),
                            correction_source_id: "fix".into(),
                            target_kind: if operation == "correct" {
                                "SOURCE"
                            } else {
                                "INTERPRETATION"
                            }
                            .into(),
                        },
                    )
                    .await
                    .unwrap();
                }
                _ => {
                    let text = "The door needs a quiet hinge.";
                    let mut w = wire("a", text, "opinion", text);
                    w["items"][0]["temporalScope"] = json!(if operation == "time" {
                        "future"
                    } else {
                        "current"
                    });
                    if operation == "attribution" {
                        w["items"][0]["perspective"] = json!("quotedThirdParty");
                        w["items"][0]["modality"] = json!("quoted");
                    }
                    record(
                        &f.db,
                        SemanticRecord {
                            source_id: "a".into(),
                            wire: w,
                            provider_identity: json!({"provider":"SYNTHETIC_REPLACEMENT"}),
                        },
                    )
                    .await
                    .unwrap();
                }
            }
            f.restart().await;
            let after = crate::concept_memory::discover(&f.db).await.unwrap();
            assert!(!cm_pair(&after, "later", "b"), "{operation}");
            assert_eq!(
                sqlx::query_scalar::<_, String>("PRAGMA integrity_check")
                    .fetch_one(f.db.pool())
                    .await
                    .unwrap(),
                "ok"
            );
            f.close().await;
        }
    });
}
