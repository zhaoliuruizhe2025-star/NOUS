//! Synthetic-only startup migration exercises using the released SQLx migration ledger.
use super::{run, Fixture};
use crate::task051_migration_tests::migrator;
use sqlx::migrate::{MigrateError, Migration, MigrationType, Migrator};
use std::path::PathBuf;

fn prefix(count: usize) -> Migrator {
    let mut m = migrator();
    m.migrations.to_mut().truncate(count);
    m
}

async fn seed(count: usize, label: &str) -> Fixture {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/task080-synthetic");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!(
        "{label}-{}-{}.sqlite",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    let db = Fixture::open(&path).await;
    prefix(count).run(db.pool()).await.unwrap();
    let f = Fixture::seed(path, db, true, false).await;
    assert_eq!(f.authorized().await.authorizations.len(), 1);
    f
}

#[derive(Debug, PartialEq)]
struct Preserved {
    words: Vec<(String, String, i64)>,
    candidates: String,
    self_model: String,
}

async fn preserved(f: &Fixture) -> Preserved {
    let db = f.db.pool();
    Preserved {
        words: sqlx::query_as("SELECT id,text,submitted_at_ms FROM raw_user_turns ORDER BY id")
            .fetch_all(db)
            .await
            .unwrap(),
        candidates: sqlx::query_scalar(
            "SELECT document FROM candidate_review_workspace WHERE id=1",
        )
        .fetch_one(db)
        .await
        .unwrap(),
        self_model: sqlx::query_scalar(
            "SELECT document FROM self_model_revision_workspace WHERE id=1",
        )
        .fetch_one(db)
        .await
        .unwrap(),
    }
}

async fn healthy(f: &Fixture, expected: i64) {
    let db = f.db.pool();
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT max(version) FROM _sqlx_migrations WHERE success")
            .fetch_one(db)
            .await
            .unwrap(),
        expected
    );
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT value FROM app_metadata WHERE key='schema_version'"
        )
        .fetch_one(db)
        .await
        .unwrap(),
        expected.to_string()
    );
    assert_eq!(
        sqlx::query_scalar::<_, String>("PRAGMA integrity_check")
            .fetch_one(db)
            .await
            .unwrap(),
        "ok"
    );
    assert!(sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(db)
        .await
        .unwrap()
        .is_empty());
}

#[test]
fn schema13_upgrade_rolls_back_failed_transaction_and_retries_without_losing_authorization() {
    run(async {
        let mut f = seed(13, "schema13-upgrade").await;
        let before = preserved(&f).await;
        assert_eq!(before.words.len(), 2);
        let mut fault = prefix(14);
        let latest = fault.migrations.to_mut().last_mut().unwrap();
        assert_eq!(latest.version, 14);
        *latest = Migration::new(
            latest.version,
            latest.description.clone(),
            MigrationType::ReversibleUp,
            format!(
                "{}\nINSERT INTO missing_task080_table VALUES (1);",
                latest.sql
            )
            .into(),
            false,
        );
        assert!(matches!(
            fault.run(f.db.pool()).await,
            Err(MigrateError::ExecuteMigration(_, 14))
        ));
        f.restart().await;
        healthy(&f, 13).await;
        assert_eq!(preserved(&f).await, before);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM sqlite_schema WHERE name IN ('interpretation_reviews','interpretation_reviews_source','interpretation_review_protect_update','interpretation_review_protect_insert')").fetch_one(f.db.pool()).await.unwrap(), 0);
        prefix(14).run(f.db.pool()).await.unwrap();
        f.restart().await;
        healthy(&f, 14).await;
        assert_eq!(preserved(&f).await, before);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM sqlite_schema WHERE name IN ('interpretation_reviews','interpretation_reviews_source','interpretation_review_protect_update','interpretation_review_protect_insert')").fetch_one(f.db.pool()).await.unwrap(), 4);
        f.db.pool().close().await;
    });
}

#[test]
fn schema14_reopen_is_idempotent_and_unsupported_versions_are_refused() {
    run(async {
        let mut f = seed(14, "schema14-reopen").await;
        let before = preserved(&f).await;
        f.db.pool().close().await;
        let bytes = std::fs::read(&f.path).unwrap();
        f.restart().await;
        prefix(14).run(f.db.pool()).await.unwrap();
        prefix(14).run(f.db.pool()).await.unwrap();
        assert!(matches!(
            prefix(13).run(f.db.pool()).await,
            Err(MigrateError::VersionMissing(14))
        ));
        healthy(&f, 14).await;
        assert_eq!(preserved(&f).await, before);
        f.db.pool().close().await;
        assert_eq!(std::fs::read(&f.path).unwrap(), bytes);

        f.restart().await;
        let mut future = prefix(14);
        future.migrations.to_mut().push(Migration::new(
            15,
            "synthetic future release".into(),
            MigrationType::ReversibleUp,
            "UPDATE app_metadata SET value='15' WHERE key='schema_version';".into(),
            false,
        ));
        future.run(f.db.pool()).await.unwrap();
        assert!(matches!(
            prefix(14).run(f.db.pool()).await,
            Err(MigrateError::VersionMissing(15))
        ));
        healthy(&f, 15).await;
        assert_eq!(preserved(&f).await, before);
        f.db.pool().close().await;
    });
}

#[test]
fn schema14_upgrades_to_15_and_preserves_legacy_reports_and_authorization() {
    run(async {
        let mut f = seed(14, "schema15-upgrade").await;
        let before = preserved(&f).await;
        let owner: String = sqlx::query_scalar("SELECT id FROM self_subjects")
            .fetch_one(f.db.pool())
            .await
            .unwrap();
        sqlx::query("INSERT INTO decisions VALUES ('task098-decision',?,NULL,'I chose to take the train.',2)")
            .bind(&owner).execute(f.db.pool()).await.unwrap();
        sqlx::query("INSERT INTO outcomes VALUES ('task098-outcome',?,'task098-decision','I arrived early.',3)")
            .bind(&owner).execute(f.db.pool()).await.unwrap();
        let before_reports: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT d.description, o.description, o.created_at_ms FROM decisions d
             JOIN outcomes o ON d.id=o.decision_id AND d.subject_id=o.subject_id
             WHERE d.id='task098-decision'",
        )
        .fetch_all(f.db.pool())
        .await
        .unwrap();

        migrator().run(f.db.pool()).await.unwrap();
        f.restart().await;
        migrator().run(f.db.pool()).await.unwrap();
        healthy(&f, 15).await;
        assert_eq!(preserved(&f).await, before);
        let after_reports: Vec<(String, String, i64)> = sqlx::query_as(
            "SELECT d.description, o.description, o.created_at_ms FROM decisions d
             JOIN outcomes o ON d.id=o.decision_id AND d.subject_id=o.subject_id
             WHERE d.id='task098-decision'",
        )
        .fetch_all(f.db.pool())
        .await
        .unwrap();
        assert_eq!(after_reports, before_reports);
        let after = crate::persistence::SqliteSelfModelRepository::new(f.db.clone())
            .load_portable_user_data_snapshot()
            .await
            .unwrap();
        assert!(after.decision_outcome_revisions.unwrap().is_empty());
        f.db.pool().close().await;
    });
}
