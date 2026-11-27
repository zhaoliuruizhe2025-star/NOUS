use super::*;
use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    persistence::SqliteSelfModelRepository,
};

#[test]
fn unconfigured_model_is_reported_as_unavailable_on_repeated_reflection() {
    tauri::async_runtime::block_on(async {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .in_memory(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        let db = SharedSqlitePool::from_test_pool(pool);
        let subject = SelfSubject::new(SelfSubjectId::new("self").unwrap(), "Synthetic QA").unwrap();
        let turn = RawUserTurn::new(
            RawUserTurnId::new("task071-source").unwrap(),
            SelfSubjectId::new("self").unwrap(),
            "Could choice and responsibility be different questions?",
            1,
        )
        .unwrap();
        SqliteSelfModelRepository::new(db.clone())
            .create_raw_user_turn_atomic(&turn, Some(&subject))
            .await
            .unwrap();
        let provider = LocalSemanticProvider::default();
        let mut cache = core::Cache::default();
        for now in [10, 11] {
            let (view, receipt) = explore(
                &db, &provider, &mut cache, "task071-source", false, now, "en",
            )
            .await
            .unwrap();
            assert_eq!(view["inferenceUnavailable"], true);
            assert_eq!(view["philosophy"], json!([]));
            assert!(view["philosophyEmpty"].as_str().unwrap().contains("could not run"));
            assert!(receipt["receipts"][0]["receipt"]["error"]
                .as_str()
                .unwrap()
                .contains("NOT_CONFIGURED"));
            assert!(cache.sources().is_empty());
        }
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM history_semantics")
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(count, 0);
        db.pool().close().await;
    });
}
