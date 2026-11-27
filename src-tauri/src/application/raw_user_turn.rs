use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId, ValidationError},
    persistence::{PersistenceError, SqliteSelfModelRepository},
};

pub(crate) const BOOTSTRAP_SUBJECT_ID: &str = "self";
pub(crate) const BOOTSTRAP_SUBJECT_DISPLAY_NAME: &str = "Self";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SubmitRawUserTurnInput {
    pub(crate) id: String,
    pub(crate) text: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RawUserTurnError {
    Invalid(ValidationError),
    Persistence(PersistenceError),
}

impl From<PersistenceError> for RawUserTurnError {
    fn from(error: PersistenceError) -> Self {
        Self::Persistence(error)
    }
}

pub(crate) async fn submit_raw_user_turn(
    repository: &SqliteSelfModelRepository,
    input: SubmitRawUserTurnInput,
    submitted_at_ms: i64,
) -> Result<RawUserTurn, RawUserTurnError> {
    let id = RawUserTurnId::new(input.id).map_err(RawUserTurnError::Invalid)?;
    // Validate before bootstrap. Trimming is only a blank check, never a storage transform.
    if input.text.trim().is_empty() {
        return Err(RawUserTurnError::Invalid(ValidationError::EmptyText {
            field: "raw_user_turn_text",
        }));
    }
    if submitted_at_ms < 0 {
        return Err(RawUserTurnError::Invalid(
            ValidationError::NegativeTimestamp {
                field: "submitted_at_ms",
            },
        ));
    }
    let current_subject = repository.load_single_self_subject_for_capture().await?;
    let bootstrap_subject = current_subject.is_none().then(|| {
        SelfSubject::new(
            SelfSubjectId::new(BOOTSTRAP_SUBJECT_ID).expect("fixed ID is valid"),
            BOOTSTRAP_SUBJECT_DISPLAY_NAME,
        )
        .expect("fixed bootstrap subject is valid")
    });
    let subject = current_subject
        .as_ref()
        .or(bootstrap_subject.as_ref())
        .unwrap();
    let turn = RawUserTurn::new(id, subject.id().clone(), input.text, submitted_at_ms)
        .map_err(RawUserTurnError::Invalid)?;
    repository
        .create_raw_user_turn_atomic(&turn, bootstrap_subject.as_ref())
        .await
        .map_err(RawUserTurnError::Persistence)
}

pub(crate) async fn load_raw_user_turns(
    repository: &SqliteSelfModelRepository,
) -> Result<Vec<RawUserTurn>, RawUserTurnError> {
    repository.load_raw_user_turns().await.map_err(Into::into)
}

pub(crate) async fn delete_raw_user_turn(
    repository: &SqliteSelfModelRepository,
    id: String,
) -> Result<(), RawUserTurnError> {
    let id = RawUserTurnId::new(id).map_err(RawUserTurnError::Invalid)?;
    repository
        .delete_raw_user_turn(&id)
        .await
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::SharedSqlitePool;
    use sqlx::{
        sqlite::{SqliteConnectOptions, SqlitePoolOptions},
        SqlitePool,
    };

    const MIGRATIONS: [&str; 7] = [
        include_str!("../../migrations/0001_initialize.sql"),
        include_str!("../../migrations/0002_create_self_model.sql"),
        include_str!("../../migrations/0003_create_lived_experience_records.sql"),
        include_str!("../../migrations/0004_create_evidence_links.sql"),
        include_str!("../../migrations/0005_create_structured_corrections.sql"),
        include_str!("../../migrations/0006_create_raw_user_turns.sql"),
        include_str!("../../migrations/0007_create_structured_source_provenance.sql"),
    ];

    async fn migrated_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(":memory:")
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        for migration in MIGRATIONS {
            sqlx::raw_sql(migration).execute(&pool).await.unwrap();
        }
        pool
    }

    fn repository(pool: &SqlitePool) -> SqliteSelfModelRepository {
        SqliteSelfModelRepository::new(SharedSqlitePool::from_test_pool(pool.clone()))
    }

    fn input(id: &str, text: &str) -> SubmitRawUserTurnInput {
        SubmitRawUserTurnInput {
            id: id.into(),
            text: text.into(),
        }
    }

    #[test]
    fn exact_multilingual_turns_create_only_sources_and_one_owner() {
        tauri::async_runtime::block_on(async {
            let pool = migrated_pool().await;
            let repo = repository(&pool);
            let samples = [
                "I feel anxious.",
                "我觉得焦虑。",
                "Today 我 felt 😊 anxious!",
                "First line\n  second line  \n",
                "I think everyone hates me.",
                "My professor hates me.",
                "I've been thinking about whether humans were designed by higher-dimensional intelligence.",
                "I'm overwhelmed and have two assignments due.",
            ];
            for (index, text) in samples.iter().enumerate() {
                let saved = submit_raw_user_turn(
                    &repo,
                    input(&format!("turn-{index}"), text),
                    index as i64 + 1,
                )
                .await
                .unwrap();
                assert_eq!(saved.text(), *text);
                assert_eq!(saved.subject_id().as_str(), "self");
            }
            assert_eq!(
                load_raw_user_turns(&repo)
                    .await
                    .unwrap()
                    .iter()
                    .map(|t| t.text())
                    .collect::<Vec<_>>(),
                samples
            );
            let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(subjects, 1);
            for table in [
                "situations",
                "observations",
                "thoughts",
                "emotions",
                "memories",
                "decisions",
                "outcomes",
                "beliefs",
                "\"values\"",
                "evidence_links",
            ] {
                let count: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
                    .fetch_one(&pool)
                    .await
                    .unwrap();
                assert_eq!(count, 0, "unexpected psychological write to {table}");
            }
            pool.close().await;
        });
    }

    #[test]
    fn blank_input_and_storage_failure_do_not_bootstrap_or_claim_success() {
        tauri::async_runtime::block_on(async {
            let pool = migrated_pool().await;
            let repo = repository(&pool);
            for text in ["", " \n\t ", "\u{3000}", "\u{00a0}"] {
                assert!(matches!(
                    submit_raw_user_turn(&repo, input("id", text), 1).await,
                    Err(RawUserTurnError::Invalid(_))
                ));
            }
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count, 0);
            sqlx::query("DROP TABLE raw_user_turns")
                .execute(&pool)
                .await
                .unwrap();
            assert!(matches!(
                submit_raw_user_turn(&repo, input("id", "valid"), 1).await,
                Err(RawUserTurnError::Persistence(_))
            ));
            let count: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(count, 0, "failed source write must roll back bootstrap");
            pool.close().await;
        });
    }

    #[test]
    fn retry_preserves_receipt_and_immutable_source_and_rejects_id_reuse() {
        tauri::async_runtime::block_on(async {
            let pool = migrated_pool().await;
            let repo = repository(&pool);
            let first = submit_raw_user_turn(&repo, input("same", "  exact 😊\n"), 11)
                .await
                .unwrap();
            let retry = submit_raw_user_turn(&repo, input("same", "  exact 😊\n"), 99)
                .await
                .unwrap();
            assert_eq!(retry, first);
            assert!(matches!(
                submit_raw_user_turn(&repo, input("same", "different"), 100).await,
                Err(RawUserTurnError::Persistence(
                    PersistenceError::ConstraintViolation { .. }
                ))
            ));
            assert!(
                sqlx::query("UPDATE raw_user_turns SET text = 'changed' WHERE id = 'same'")
                    .execute(&pool)
                    .await
                    .is_err()
            );
            assert!(sqlx::query("DELETE FROM self_subjects WHERE id = 'self'")
                .execute(&pool)
                .await
                .is_err());
            assert!(sqlx::query(
                "INSERT INTO raw_user_turns VALUES ('orphan', 'other', 'text', 1)"
            )
            .execute(&pool)
            .await
            .is_err());
            assert_eq!(load_raw_user_turns(&repo).await.unwrap(), vec![first]);
            pool.close().await;
        });
    }

    async fn close_file_fixture_pool(pool: &SqlitePool) {
        // Shut down the sole SQLite worker explicitly before reopening or unlinking
        // the fixture. Pool::close can race a connection returning to the idle queue.
        pool.acquire().await.unwrap().close().await.unwrap();
        pool.close().await;
        assert_eq!(pool.size(), 0);
    }

    #[test]
    fn v5_upgrade_reopen_export_and_delete_preserve_independent_records() {
        tauri::async_runtime::block_on(async {
            let path = std::env::temp_dir().join(format!(
                "nous-raw-turn-{}-{}.sqlite",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            let options = SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true)
                .foreign_keys(true);
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(options)
                .await
                .unwrap();
            for migration in &MIGRATIONS[..5] {
                sqlx::raw_sql(migration).execute(&pool).await.unwrap();
            }
            sqlx::query("INSERT INTO self_subjects VALUES ('self', 'Self', 1)")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query("INSERT INTO situations VALUES ('s', 'self', 'Independent detail', 2)")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::raw_sql(MIGRATIONS[5]).execute(&pool).await.unwrap();
            sqlx::raw_sql(MIGRATIONS[6]).execute(&pool).await.unwrap();
            let repo = repository(&pool);
            let saved = submit_raw_user_turn(&repo, input("turn", "原文 😊\nSecond line"), 3)
                .await
                .unwrap();
            let snapshot = repo.load_portable_user_data_snapshot().await.unwrap();
            let export: serde_json::Value = serde_json::from_slice(
                &crate::application::portable_export::serialize_portable_user_data(snapshot, 4)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(export["formatVersion"], 3);
            assert_eq!(export["rawUserTurns"][0]["text"], saved.text());
            assert_eq!(export["rawUserTurns"][0]["author"], "user");
            assert_eq!(export["situations"][0]["description"], "Independent detail");
            close_file_fixture_pool(&pool).await;
            let reopened = SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(
                    SqliteConnectOptions::new()
                        .filename(&path)
                        .foreign_keys(true),
                )
                .await
                .unwrap();
            let repo = repository(&reopened);
            assert_eq!(load_raw_user_turns(&repo).await.unwrap(), vec![saved]);
            delete_raw_user_turn(&repo, "turn".into()).await.unwrap();
            assert!(load_raw_user_turns(&repo).await.unwrap().is_empty());
            let independent: i64 = sqlx::query_scalar("SELECT count(*) FROM situations")
                .fetch_one(&reopened)
                .await
                .unwrap();
            assert_eq!(independent, 1);
            let exported_after: serde_json::Value = serde_json::from_slice(
                &crate::application::portable_export::serialize_portable_user_data(
                    repo.load_portable_user_data_snapshot().await.unwrap(),
                    5,
                )
                .unwrap(),
            )
            .unwrap();
            assert_eq!(exported_after["rawUserTurns"], serde_json::json!([]));
            close_file_fixture_pool(&reopened).await;
            std::fs::remove_file(path).unwrap();
        });
    }
}
