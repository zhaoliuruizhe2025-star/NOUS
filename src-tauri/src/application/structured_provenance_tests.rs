use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};

use crate::{
    domain::{RawUserTurnReceipt, SelfSubjectId, Thought, ThoughtId},
    persistence::{
        CaptureSourcePlan, PersistenceError, SharedSqlitePool, SqliteSelfModelRepository,
    },
};

use super::{
    correct_structured_record_with_sources, delete_raw_user_turn, delete_structured_record,
    load_structured_history, save_structured_capture_with_sources, submit_raw_user_turn,
    CorrectionInput, DeletionInput, ObservationCaptureInput, SaveStructuredCaptureInput,
    SituationCaptureInput, SubmitRawUserTurnInput, ThoughtCaptureInput,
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

async fn database() -> (SqlitePool, SqliteSelfModelRepository) {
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
    let repository = SqliteSelfModelRepository::new(SharedSqlitePool::from_test_pool(pool.clone()));
    (pool, repository)
}

fn receipt(id: &str, at: i64, text: &str) -> RawUserTurnReceipt {
    RawUserTurnReceipt::new(id.into(), at, text.into()).unwrap()
}

async fn raw(repository: &SqliteSelfModelRepository, id: &str, text: &str, at: i64) {
    submit_raw_user_turn(
        repository,
        SubmitRawUserTurnInput {
            id: id.into(),
            text: text.into(),
        },
        at,
    )
    .await
    .unwrap();
}

fn thought_capture(id: &str, content: &str) -> SaveStructuredCaptureInput {
    SaveStructuredCaptureInput {
        situation: None,
        observations: vec![],
        thoughts: vec![ThoughtCaptureInput {
            id: id.into(),
            content: content.into(),
        }],
    }
}

fn thought_plan(sources: Vec<RawUserTurnReceipt>) -> CaptureSourcePlan {
    CaptureSourcePlan {
        situation: vec![],
        observations: vec![],
        thoughts: vec![sources],
    }
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[test]
fn reviewed_capture_supports_many_to_many_zero_sources_raw_deletion_and_export() {
    tauri::async_runtime::block_on(async {
        let (pool, repository) = database().await;
        raw(&repository, "a", "I was embarrassed. 原文", 10).await;
        raw(&repository, "b", "I also remember the room.", 11).await;
        for table in ["situations", "observations", "thoughts", "evidence_links"] {
            assert_eq!(
                count(&pool, table).await,
                0,
                "raw submission created {table}"
            );
        }
        let a = receipt("a", 10, "I was embarrassed. 原文");
        let b = receipt("b", 11, "I also remember the room.");
        let capture = SaveStructuredCaptureInput {
            situation: Some(SituationCaptureInput {
                id: "s".into(),
                description: "In the meeting".into(),
            }),
            observations: vec![
                ObservationCaptureInput {
                    id: "o1".into(),
                    content: "The room was quiet".into(),
                },
                ObservationCaptureInput {
                    id: "o2".into(),
                    content: "A separate detail".into(),
                },
            ],
            thoughts: vec![ThoughtCaptureInput {
                id: "t".into(),
                content: "I felt exposed".into(),
            }],
        };
        let plan = CaptureSourcePlan {
            situation: vec![a.clone(), b.clone()],
            observations: vec![vec![a.clone()], vec![]],
            thoughts: vec![vec![a.clone()]],
        };
        save_structured_capture_with_sources(&repository, capture, plan, 12)
            .await
            .unwrap();
        let history = load_structured_history(&repository).await.unwrap();
        assert_eq!(history.contexts[0].provenance[0].sources.len(), 2);
        assert_eq!(
            history.contexts[0]
                .observations
                .iter()
                .find(|o| o.id == "o1")
                .unwrap()
                .provenance[0]
                .sources
                .len(),
            1
        );
        assert!(history.contexts[0]
            .observations
            .iter()
            .find(|o| o.id == "o2")
            .unwrap()
            .provenance[0]
            .sources
            .is_empty());
        assert_eq!(
            history.contexts[0].thoughts[0].provenance[0].sources.len(),
            1
        );
        assert_eq!(count(&pool, "evidence_links").await, 0);

        sqlx::query("CREATE TRIGGER reject_source_deletion BEFORE UPDATE ON observation_source_references WHEN NEW.source_status = 'deleted' BEGIN SELECT RAISE(ABORT, 'test failure'); END")
            .execute(&pool).await.unwrap();
        assert!(delete_raw_user_turn(&repository, "a".into()).await.is_err());
        assert_eq!(count(&pool, "raw_user_turns").await, 2);
        let still_available: i64 = sqlx::query_scalar("SELECT count(*) FROM situation_source_references WHERE raw_user_turn_id = 'a' AND source_status = 'available'")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(
            still_available, 1,
            "failed deletion must roll back prior reference updates"
        );
        sqlx::query("DROP TRIGGER reject_source_deletion")
            .execute(&pool)
            .await
            .unwrap();
        delete_raw_user_turn(&repository, "a".into()).await.unwrap();
        assert_eq!(count(&pool, "situations").await, 1);
        assert_eq!(count(&pool, "observations").await, 2);
        assert_eq!(count(&pool, "thoughts").await, 1);
        for table in [
            "situation_source_references",
            "observation_source_references",
            "thought_source_references",
        ] {
            let deleted: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table} WHERE source_status = 'deleted' AND raw_user_turn_id IS NULL"))
                .fetch_one(&pool).await.unwrap();
            assert_eq!(deleted, 1, "{table}");
        }
        raw(&repository, "a", "New submission with reused ID", 13).await;
        let history = load_structured_history(&repository).await.unwrap();
        assert_eq!(
            history.contexts[0].provenance[0]
                .sources
                .iter()
                .filter(|s| s.status == "deleted")
                .count(),
            1
        );
        assert!(history.contexts[0].provenance[0]
            .sources
            .iter()
            .any(|s| s.status == "available" && s.raw_user_turn_id.as_deref() == Some("b")));
        assert!(history.contexts[0].provenance[0]
            .sources
            .iter()
            .all(|s| s.status != "deleted" || s.raw_user_turn_id.is_none()));

        let export_a = crate::application::portable_export::serialize_portable_user_data(
            repository.load_portable_user_data_snapshot().await.unwrap(),
            40,
        )
        .unwrap();
        let export_b = crate::application::portable_export::serialize_portable_user_data(
            repository.load_portable_user_data_snapshot().await.unwrap(),
            40,
        )
        .unwrap();
        assert_eq!(export_a, export_b);
        let document: serde_json::Value = serde_json::from_slice(&export_a).unwrap();
        assert_eq!(document["formatVersion"], 3);
        assert_eq!(document["sourceSchemaVersion"], 7);
        assert_eq!(
            document["representationProvenance"]["situations"][0]["originKind"],
            "userManualEntry"
        );
        let exported_sources = &document["representationProvenance"]["situations"][0]["sources"];
        assert!(exported_sources
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["status"] == "deleted" && s["rawUserTurnId"].is_null()));
        assert!(!document["representationProvenance"]
            .to_string()
            .contains("embarrassed"));
        assert!(!document["representationProvenance"]
            .to_string()
            .contains("原文"));

        let token = history.contexts[0].thoughts[0].state_token.clone();
        delete_structured_record(
            &repository,
            DeletionInput::Thought {
                target_id: "t".into(),
                expected_state_token: token,
            },
        )
        .await
        .unwrap();
        assert_eq!(count(&pool, "thought_representation_origins").await, 0);
        assert_eq!(count(&pool, "thought_source_references").await, 0);
        assert_eq!(count(&pool, "raw_user_turns").await, 2);
        pool.close().await;
    });
}

#[test]
fn corrections_have_separate_versions_and_stale_receipts_roll_back() {
    tauri::async_runtime::block_on(async {
        let (pool, repository) = database().await;
        raw(&repository, "a", "I was embarrassed.", 10).await;
        raw(&repository, "b", "Actually I was angry.", 11).await;
        let a = receipt("a", 10, "I was embarrassed.");
        let b = receipt("b", 11, "Actually I was angry.");
        save_structured_capture_with_sources(
            &repository,
            thought_capture("t", "I was embarrassed"),
            thought_plan(vec![a.clone()]),
            12,
        )
        .await
        .unwrap();
        let late_failure = save_structured_capture_with_sources(
            &repository,
            SaveStructuredCaptureInput {
                situation: Some(SituationCaptureInput {
                    id: "rollback-s".into(),
                    description: "Must roll back".into(),
                }),
                observations: vec![ObservationCaptureInput {
                    id: "rollback-o".into(),
                    content: "Must roll back".into(),
                }],
                thoughts: vec![],
            },
            CaptureSourcePlan {
                situation: vec![a.clone()],
                observations: vec![vec![receipt("missing", 12, "Missing")]],
                thoughts: vec![],
            },
            12,
        )
        .await;
        assert!(matches!(
            late_failure,
            Err(super::StructuredCaptureError::Persistence(
                PersistenceError::SourceNotFound
            ))
        ));
        assert_eq!(count(&pool, "situations").await, 0);
        assert_eq!(count(&pool, "observations").await, 0);
        assert_eq!(count(&pool, "situation_representation_origins").await, 0);
        let token = load_structured_history(&repository)
            .await
            .unwrap()
            .standalone_thoughts[0]
            .state_token
            .clone();
        let corrected = correct_structured_record_with_sources(
            &repository,
            CorrectionInput::Thought {
                target_id: "t".into(),
                expected_state_token: token,
                content: "I was angry".into(),
                situation_id: None,
                subjective_conviction: None,
                note: None,
            },
            std::slice::from_ref(&b),
            13,
        )
        .await
        .unwrap();
        assert_eq!(corrected.standalone_thoughts[0].provenance.len(), 2);
        assert_eq!(
            corrected.standalone_thoughts[0].provenance[0].sources[0]
                .raw_user_turn_id
                .as_deref(),
            Some("a")
        );
        assert_eq!(
            corrected.standalone_thoughts[0].provenance[1].sources[0]
                .raw_user_turn_id
                .as_deref(),
            Some("b")
        );
        let token = corrected.standalone_thoughts[0].state_token.clone();
        let corrected = correct_structured_record_with_sources(
            &repository,
            CorrectionInput::Thought {
                target_id: "t".into(),
                expected_state_token: token,
                content: "I was very angry".into(),
                situation_id: None,
                subjective_conviction: None,
                note: None,
            },
            &[],
            14,
        )
        .await
        .unwrap();
        assert_eq!(
            corrected.standalone_thoughts[0].provenance[2].representation_sequence,
            2
        );
        assert_eq!(
            corrected.standalone_thoughts[0].provenance[2].origin_kind,
            "userManualCorrection"
        );
        assert!(corrected.standalone_thoughts[0].provenance[2]
            .sources
            .is_empty());

        // An old record can be corrected now without manufacturing an original origin.
        repository
            .create_thought(
                &Thought::new(
                    ThoughtId::new("legacy").unwrap(),
                    SelfSubjectId::new("self").unwrap(),
                    None,
                    "Old representation",
                    None,
                )
                .unwrap(),
                15,
            )
            .await
            .unwrap();
        let legacy = load_structured_history(&repository)
            .await
            .unwrap()
            .standalone_thoughts
            .into_iter()
            .find(|t| t.id == "legacy")
            .unwrap();
        assert!(legacy.provenance.is_empty());
        let legacy = correct_structured_record_with_sources(
            &repository,
            CorrectionInput::Thought {
                target_id: "legacy".into(),
                expected_state_token: legacy.state_token,
                content: "Corrected legacy representation".into(),
                situation_id: None,
                subjective_conviction: None,
                note: None,
            },
            &[],
            16,
        )
        .await
        .unwrap();
        let legacy = legacy
            .standalone_thoughts
            .into_iter()
            .find(|t| t.id == "legacy")
            .unwrap();
        assert_eq!(legacy.provenance.len(), 1);
        assert_eq!(legacy.provenance[0].representation_sequence, 1);
        let exported: serde_json::Value = serde_json::from_slice(
            &crate::application::portable_export::serialize_portable_user_data(
                repository.load_portable_user_data_snapshot().await.unwrap(),
                21,
            )
            .unwrap(),
        )
        .unwrap();
        let legacy_origins = exported["representationProvenance"]["thoughts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["targetId"] == "legacy")
            .collect::<Vec<_>>();
        assert_eq!(legacy_origins.len(), 1);
        assert_eq!(legacy_origins[0]["representationSequence"], 1);

        delete_raw_user_turn(&repository, "b".into()).await.unwrap();
        raw(&repository, "b", "Actually I was angry.", 17).await;
        let failed = save_structured_capture_with_sources(
            &repository,
            SaveStructuredCaptureInput {
                situation: None,
                observations: vec![ObservationCaptureInput {
                    id: "must-rollback".into(),
                    content: "Not saved".into(),
                }],
                thoughts: vec![],
            },
            CaptureSourcePlan {
                situation: vec![],
                observations: vec![vec![b.clone()]],
                thoughts: vec![],
            },
            18,
        )
        .await;
        assert!(matches!(
            failed,
            Err(super::StructuredCaptureError::Persistence(
                PersistenceError::StaleSourceReceipt
            ))
        ));
        assert_eq!(count(&pool, "observations").await, 0);
        assert_eq!(count(&pool, "observation_representation_origins").await, 0);
        let wrong_text = save_structured_capture_with_sources(
            &repository,
            thought_capture("wrong-text", "No save"),
            thought_plan(vec![receipt("b", 17, "Different text")]),
            19,
        )
        .await;
        assert!(matches!(
            wrong_text,
            Err(super::StructuredCaptureError::Persistence(
                PersistenceError::StaleSourceReceipt
            ))
        ));
        let missing = save_structured_capture_with_sources(
            &repository,
            thought_capture("missing-source", "No save"),
            thought_plan(vec![receipt("absent", 18, "Absent")]),
            19,
        )
        .await;
        assert!(matches!(
            missing,
            Err(super::StructuredCaptureError::Persistence(
                PersistenceError::SourceNotFound
            ))
        ));
        assert_eq!(count(&pool, "thoughts").await, 2);
        let token = corrected.standalone_thoughts[0].state_token.clone();
        let failed = correct_structured_record_with_sources(
            &repository,
            CorrectionInput::Thought {
                target_id: "t".into(),
                expected_state_token: token,
                content: "A further correction".into(),
                situation_id: None,
                subjective_conviction: None,
                note: None,
            },
            &[b],
            20,
        )
        .await;
        assert!(matches!(
            failed,
            Err(super::StructuredCorrectionError::Persistence(
                PersistenceError::StaleSourceReceipt
            ))
        ));
        assert_eq!(count(&pool, "thought_corrections").await, 3);
        assert_eq!(count(&pool, "thought_representation_origins").await, 4);
        pool.close().await;
    });
}

#[test]
fn migration_0007_requires_a_real_matching_correction_for_each_typed_origin() {
    tauri::async_runtime::block_on(async {
        let (pool, _) = database().await;
        sqlx::query("INSERT INTO self_subjects VALUES ('self', 'Self', 1)")
            .execute(&pool)
            .await
            .unwrap();
        for (kind, target_id, target_insert, correction_insert) in [
            (
                "situation",
                "s",
                "INSERT INTO situations VALUES ('s', 'self', 'Context', 2)",
                "INSERT INTO situation_corrections VALUES ('s', 'self', 1, 'Before', 'After', 's-before', 's-after', NULL, 3)",
            ),
            (
                "observation",
                "o",
                "INSERT INTO observations VALUES ('o', 'self', NULL, 'Detail', 2)",
                "INSERT INTO observation_corrections VALUES ('o', 'self', 1, 'Before', 'After', NULL, NULL, 'o-before', 'o-after', NULL, 3)",
            ),
            (
                "thought",
                "t",
                "INSERT INTO thoughts VALUES ('t', 'self', NULL, 'Thought', NULL, 2)",
                "INSERT INTO thought_corrections VALUES ('t', 'self', 1, 'Before', 'After', NULL, NULL, NULL, NULL, 't-before', 't-after', NULL, 3)",
            ),
        ] {
            sqlx::query(target_insert).execute(&pool).await.unwrap();
            let insert = format!(
                "INSERT INTO {kind}_representation_origins VALUES ('{target_id}', 'self', ?, ?, ?)"
            );
            let attempt = |sequence: i64, correction: Option<i64>, origin: &str| {
                sqlx::query(&insert)
                    .bind(sequence)
                    .bind(correction)
                    .bind(origin.to_owned())
            };

            // Invalid zero and positive cases are tried before the valid rows so
            // rejection cannot be explained by the origin primary key.
            let zero_with_correction = attempt(0, Some(1), "userManualEntry")
                .execute(&pool)
                .await
                .unwrap_err();
            assert!(zero_with_correction.to_string().contains("CHECK constraint failed"), "{kind}: {zero_with_correction}");

            let positive_without_correction = attempt(1, None, "userManualCorrection")
                .execute(&pool)
                .await
                .unwrap_err();
            assert!(positive_without_correction.to_string().contains("CHECK constraint failed"), "{kind}: {positive_without_correction}");

            let mismatched = attempt(1, Some(2), "userManualCorrection")
                .execute(&pool)
                .await
                .unwrap_err();
            assert!(mismatched.to_string().contains("CHECK constraint failed"), "{kind}: {mismatched}");

            let missing_correction = attempt(1, Some(1), "userManualCorrection")
                .execute(&pool)
                .await
                .unwrap_err();
            assert!(missing_correction.to_string().contains("FOREIGN KEY constraint failed"), "{kind}: {missing_correction}");

            attempt(0, None, "userManualEntry")
                .execute(&pool)
                .await
                .unwrap();
            sqlx::query(correction_insert).execute(&pool).await.unwrap();
            attempt(1, Some(1), "userManualCorrection")
                .execute(&pool)
                .await
                .unwrap();
            assert_eq!(count(&pool, &format!("{kind}_representation_origins")).await, 2);
        }
        pool.close().await;
    });
}

#[test]
fn typed_constraints_reject_foreign_missing_and_unversioned_sources() {
    tauri::async_runtime::block_on(async {
        let (pool, _) = database().await;
        for (kind, target) in [
            ("situation", "situation_id"),
            ("observation", "observation_id"),
            ("thought", "thought_id"),
        ] {
            let origin_columns: Vec<String> = sqlx::query_scalar(&format!(
                "SELECT name FROM pragma_table_info('{kind}_representation_origins')"
            ))
            .fetch_all(&pool)
            .await
            .unwrap();
            assert_eq!(
                origin_columns,
                [
                    target,
                    "subject_id",
                    "representation_sequence",
                    "correction_sequence",
                    "origin_kind"
                ]
            );
            let reference_columns: Vec<String> = sqlx::query_scalar(&format!(
                "SELECT name FROM pragma_table_info('{kind}_source_references')"
            ))
            .fetch_all(&pool)
            .await
            .unwrap();
            assert_eq!(
                reference_columns,
                [
                    "id",
                    target,
                    "subject_id",
                    "representation_sequence",
                    "raw_user_turn_id",
                    "source_status"
                ]
            );
        }
        sqlx::query("INSERT INTO self_subjects VALUES ('self', 'Self', 1), ('other', 'Other', 1)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO situations VALUES ('s', 'self', 'Context', 2)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO raw_user_turns VALUES ('own', 'self', 'My text', 3), ('foreign', 'other', 'Their text', 3)").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO situation_representation_origins VALUES ('s', 'self', 0, NULL, 'userManualEntry')").execute(&pool).await.unwrap();
        for statement in [
            "INSERT INTO situation_source_references VALUES ('wrong-owner', 's', 'other', 0, 'foreign', 'available')",
            "INSERT INTO situation_source_references VALUES ('foreign-source', 's', 'self', 0, 'foreign', 'available')",
            "INSERT INTO situation_source_references VALUES ('missing-source', 's', 'self', 0, 'missing', 'available')",
            "INSERT INTO situation_source_references VALUES ('missing-origin', 's', 'self', 1, 'own', 'available')",
            "INSERT INTO situation_source_references VALUES ('bad-null', 's', 'self', 0, NULL, 'available')",
            "INSERT INTO situation_source_references VALUES ('bad-deleted', 's', 'self', 0, 'own', 'deleted')",
            "INSERT INTO situation_representation_origins VALUES ('s', 'self', 1, 1, 'userManualCorrection')",
        ] {
            assert!(sqlx::query(statement).execute(&pool).await.is_err(), "accepted invalid provenance: {statement}");
        }
        sqlx::query("INSERT INTO situation_source_references VALUES ('valid', 's', 'self', 0, 'own', 'available')").execute(&pool).await.unwrap();
        assert!(sqlx::query("DELETE FROM raw_user_turns WHERE id = 'own'")
            .execute(&pool)
            .await
            .is_err());
        assert!(sqlx::query("DELETE FROM situations WHERE id = 's'")
            .execute(&pool)
            .await
            .is_err());
        sqlx::query("UPDATE situation_source_references SET raw_user_turn_id = NULL, source_status = 'deleted' WHERE id = 'valid'").execute(&pool).await.unwrap();
        sqlx::query("DELETE FROM raw_user_turns WHERE id = 'own'")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO raw_user_turns VALUES ('own', 'self', 'New text', 4)")
            .execute(&pool)
            .await
            .unwrap();
        assert!(sqlx::query("UPDATE situation_source_references SET raw_user_turn_id = 'own', source_status = 'available' WHERE id = 'valid'").execute(&pool).await.is_err());
        let marker: (Option<String>, String) = sqlx::query_as("SELECT raw_user_turn_id, source_status FROM situation_source_references WHERE id = 'valid'").fetch_one(&pool).await.unwrap();
        assert_eq!(marker, (None, "deleted".into()));
        pool.close().await;
    });
}

#[test]
fn source_references_survive_reopen_and_sqlite_backup_validation() {
    tauri::async_runtime::block_on(async {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "nous-provenance-{}-{nonce}.sqlite",
            std::process::id()
        ));
        let backup = path.with_extension("backup.sqlite");
        let options = SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        for migration in MIGRATIONS {
            sqlx::raw_sql(migration).execute(&pool).await.unwrap();
        }
        sqlx::query(
            "CREATE TABLE _sqlx_migrations (version BIGINT PRIMARY KEY, success BOOLEAN NOT NULL)",
        )
        .execute(&pool)
        .await
        .unwrap();
        for version in 1..=7 {
            sqlx::query("INSERT INTO _sqlx_migrations VALUES (?, 1)")
                .bind(version)
                .execute(&pool)
                .await
                .unwrap();
        }
        let repository =
            SqliteSelfModelRepository::new(SharedSqlitePool::from_test_pool(pool.clone()));
        raw(&repository, "a", "Source wording", 2).await;
        save_structured_capture_with_sources(
            &repository,
            thought_capture("t", "Reviewed thought"),
            thought_plan(vec![receipt("a", 2, "Source wording")]),
            3,
        )
        .await
        .unwrap();
        crate::application::create_database_backup_to_path(&repository, &backup)
            .await
            .unwrap();
        drop(repository);
        pool.close().await;
        drop(pool);
        let reopened = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&path)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let repository =
            SqliteSelfModelRepository::new(SharedSqlitePool::from_test_pool(reopened.clone()));
        assert_eq!(
            load_structured_history(&repository)
                .await
                .unwrap()
                .standalone_thoughts[0]
                .provenance[0]
                .sources[0]
                .raw_user_turn_id
                .as_deref(),
            Some("a")
        );
        drop(repository);
        reopened.close().await;
        drop(reopened);
        let copied = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&backup)
                    .read_only(true),
            )
            .await
            .unwrap();
        assert_eq!(count(&copied, "thought_source_references").await, 1);
        copied.close().await;
        drop(copied);
        fs::remove_file(path).unwrap();
        fs::remove_file(backup).unwrap();
    });
}
