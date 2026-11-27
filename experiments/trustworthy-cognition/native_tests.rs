use super::*;
use std::{fs, path::PathBuf};
fn out() -> PathBuf {
    PathBuf::from("target/legacy-local-qa/trustworthy-cognition")
}
fn provider() -> LocalSemanticProvider {
    let config: Value = serde_json::from_slice(
        &fs::read("target/legacy-local-qa/local-model-profile-v1.json").unwrap(),
    )
    .unwrap();
    let p = LocalSemanticProvider::default();
    p.set_secret_dir(out().join("provider-secrets"));
    p.configure(
        config["runtimePath"].as_str().unwrap().into(),
        config["modelPath"].as_str().unwrap().into(),
    )
    .unwrap();
    p
}
#[test]
#[ignore = "Explicit Owner-authorized synthetic CUDA trial, no private DB"]
fn task065_live_corpus() {
    assert_eq!(std::env::var("NOUS_TASK065").as_deref(), Ok("1"));
    let stage = std::env::var("NOUS_TASK065_STAGE").unwrap();
    assert!(["regression", "heldout"].contains(&stage.as_str()));
    let path = out().join(format!("{stage}.json"));
    assert!(!path.exists());
    let p = provider();
    let cases: Value = serde_json::from_str(if stage == "regression" {
        include_str!("regression.json")
    } else {
        include_str!("heldout.json")
    })
    .unwrap();
    let mut rows = vec![];
    for seed in [42, 19] {
        let mut readings = vec![];
        for (i, c) in cases.as_array().unwrap().iter().enumerate() {
            let source = Source {
                id: c["id"].as_str().unwrap().into(),
                text: c["text"].as_str().unwrap().into(),
                recorded_at_ms: 1000 + i as i64,
                version: "synthetic-v1".into(),
                allowed: true,
            };
            let result = p.topic_proposal(&source.text, seed);
            let raw = match result {
                Ok(r) => r,
                Err(e) => json!({"error":e}),
            };
            let u = core::understand(source, raw.get("parsed").cloned(), 1000);
            println!(
                "{} seed={} explore={} compare={}",
                c["id"],
                seed,
                u.permits_exploration(),
                u.permits_source_comparison()
            );
            rows.push(json!({"id":c["id"],"seed":seed,"text":c["text"],"receipt":raw,"assessment":u,"exploration":u.permits_exploration(),"comparison":u.permits_source_comparison()}));
            readings.push(u);
            fs::write(
                &path,
                serde_json::to_vec_pretty(&json!({"stage":stage,"rows":rows,"complete":false}))
                    .unwrap(),
            )
            .unwrap();
        }
        let mut pairs = vec![];
        for (i, a) in readings.iter().enumerate() {
            for b in readings.iter().skip(i + 1) {
                let relation = core::relation(a, b);
                if relation != core::Relation::NoRelation {
                    pairs.push(json!({"a":a.source.id,"b":b.source.id,"relation":relation}));
                }
            }
        }
        let sources: Vec<_> = readings.iter().map(|u| u.source.clone()).collect();
        let views: Vec<_> = readings
            .iter()
            .map(|u| json!({"id":u.source.id,"view":core::view(u,&readings,&sources,1001,"zh")}))
            .collect();
        fs::write(
            out().join(format!("{stage}-views-{seed}.json")),
            serde_json::to_vec_pretty(&json!({"views":views,"pairs":pairs})).unwrap(),
        )
        .unwrap();
    }
    p.shutdown();
    fs::write(path,serde_json::to_vec_pretty(&json!({"stage":stage,"rows":rows,"complete":true,"selfModelWrites":false,"contract":core::contract()})).unwrap()).unwrap();
}

use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    historical_retrieval as history,
    persistence::SqliteSelfModelRepository,
};
async fn database() -> SharedSqlitePool {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            sqlx::sqlite::SqliteConnectOptions::new()
                .in_memory(true)
                .foreign_keys(true),
        )
        .await
        .unwrap();
    for m in crate::migrations() {
        sqlx::raw_sql(m.sql).execute(&pool).await.unwrap();
    }
    SharedSqlitePool::from_test_pool(pool)
}
async fn raw(db: &SharedSqlitePool, id: &str, text: &str, at: i64) {
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(db.pool())
        .await
        .unwrap();
    let subject =
        SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic Task065").unwrap();
    let turn = RawUserTurn::new(
        RawUserTurnId::new(id).unwrap(),
        SelfSubjectId::new("self").unwrap(),
        text,
        at,
    )
    .unwrap();
    SqliteSelfModelRepository::new(db.clone())
        .create_raw_user_turn_atomic(&turn, if count == 0 { Some(&subject) } else { None })
        .await
        .unwrap();
}
#[test]
fn missing_service_preserves_explicit_expression_comparison_and_source_invalidation() {
    tauri::async_runtime::block_on(async {
        let db = database().await;
        let provider = LocalSemanticProvider::default();
        let mut cache = core::Cache::default();
        raw(&db, "old", "我相信“如果双方愿意，就可以再试一次”。", 1).await;
        raw(&db, "new", "我不再相信“如果双方愿意，就可以再试一次”。", 2).await;
        let (v, _) = explore(&db, &provider, &mut cache, "new", true, 100, "zh")
            .await
            .unwrap();
        assert_eq!(v["mirror"].as_array().unwrap().len(), 1);
        assert!(v["philosophy"].as_array().unwrap().is_empty());
        raw(
            &db,
            "fix",
            "The earlier source was a transcription mistake",
            3,
        )
        .await;
        history::correct(
            &db,
            history::CorrectionRequest {
                source_id: "old".into(),
                correction_source_id: "fix".into(),
                target_kind: "SOURCE".into(),
            },
        )
        .await
        .unwrap();
        let (after, _) = explore(&db, &provider, &mut cache, "new", true, 101, "zh")
            .await
            .unwrap();
        assert!(after["mirror"].as_array().unwrap().is_empty());
        assert!(!cache.sources().iter().any(|s| s.id == "old"));
        assert_eq!(
            sqlx::query_scalar::<_, String>("SELECT text FROM raw_user_turns WHERE id='old'")
                .fetch_one(db.pool())
                .await
                .unwrap(),
            "我相信“如果双方愿意，就可以再试一次”。"
        );
        SqliteSelfModelRepository::new(db.clone())
            .delete_raw_user_turn(&RawUserTurnId::new("new").unwrap())
            .await
            .unwrap();
        assert!(explore(&db, &provider, &mut cache, "new", true, 102, "zh")
            .await
            .is_err());
        assert!(cache.sources().is_empty());
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM history_semantics")
                .fetch_one(db.pool())
                .await
                .unwrap(),
            0
        );
        db.pool().close().await;
    });
}
#[test]
#[ignore = "Owner-authorized isolated actual CUDA, synthetic raw records only"]
fn task065_native_cuda() {
    assert_eq!(std::env::var("NOUS_TASK065").as_deref(), Ok("1"));
    tauri::async_runtime::block_on(async {
        let path = out().join("native-live.json");
        assert!(!path.exists());
        let db = database().await;
        let p = provider();
        let mut cache = core::Cache::default();
        let cases: Value = serde_json::from_str(include_str!("heldout.json")).unwrap();
        for (i, id) in ["room_zh", "steer_en", "free_chair"]
            .into_iter()
            .enumerate()
        {
            let c = cases
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["id"] == id)
                .unwrap();
            raw(&db, id, c["text"].as_str().unwrap(), 100 + i as i64).await;
        }
        assert!(plan(&db, "room_zh", false).await.unwrap().is_empty());
        let candidates = plan(&db, "room_zh", true).await.unwrap();
        assert!(candidates.iter().any(|s| s.id == "steer_en"));
        let (view, receipt) = explore(&db, &p, &mut cache, "room_zh", true, 1000, "zh")
            .await
            .unwrap();
        let (cached, cached_receipt) = explore(&db, &p, &mut cache, "room_zh", true, 1001, "zh")
            .await
            .unwrap();
        assert_eq!(view, cached);
        assert!(cached_receipt["receipts"].as_array().unwrap().is_empty());
        let (negative, _) = explore(&db, &p, &mut cache, "free_chair", false, 1002, "zh")
            .await
            .unwrap();
        let positive = view["mirror"].as_array().unwrap().iter().any(|m| {
            m["sources"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "steer_en")
        });
        let negative_pass = negative["philosophy"].as_array().unwrap().is_empty();
        p.shutdown();
        let offline = LocalSemanticProvider::default();
        raw(&db, "fix", "The earlier synthetic source was wrong", 200).await;
        history::correct(
            &db,
            history::CorrectionRequest {
                source_id: "steer_en".into(),
                correction_source_id: "fix".into(),
                target_kind: "SOURCE".into(),
            },
        )
        .await
        .unwrap();
        let (after, after_receipt) =
            explore(&db, &offline, &mut cache, "room_zh", true, 1003, "zh")
                .await
                .unwrap();
        assert!(!after["mirror"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["sources"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == "steer_en")));
        assert!(!cache.sources().iter().any(|s| s.id == "steer_en"));
        SqliteSelfModelRepository::new(db.clone())
            .delete_raw_user_turn(&RawUserTurnId::new("room_zh").unwrap())
            .await
            .unwrap();
        let deleted = explore(&db, &offline, &mut cache, "room_zh", false, 1004, "zh")
            .await
            .err();
        assert!(deleted.is_some());
        assert!(cache.sources().is_empty());
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM history_semantics")
                .fetch_one(db.pool())
                .await
                .unwrap(),
            0
        );
        fs::write(path,serde_json::to_vec_pretty(&json!({"view":view,"receipt":receipt,"cached":cached,"cachedReceipt":cached_receipt,"negative":negative,"positiveOpenRelation":positive,"negativeExcluded":negative_pass,"afterCorrection":after,"afterReceipt":after_receipt,"afterDelete":deleted,"semanticWrites":0,"syntheticOnly":true})).unwrap()).unwrap();
        db.pool().close().await;
        assert!(positive);
        assert!(negative_pass);
    });
}
