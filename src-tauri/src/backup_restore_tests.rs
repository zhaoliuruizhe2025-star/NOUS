use super::*;
use sqlx::{migrate::Migrate, sqlite::SqlitePoolOptions};
use std::future::ready;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let mut nonce = [0; 8];
        getrandom::fill(&mut nonce).unwrap();
        let path = std::env::temp_dir().join(format!("nous-task103-{}", u64::from_ne_bytes(nonce)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    async fn seed(&self, name: &str, text: &str, automatic: bool) -> (PathBuf, SqliteConnection) {
        let path = self.0.join(name);
        let mut db = SqliteConnection::connect_with(
            &SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true)
                .foreign_keys(true),
        )
        .await
        .unwrap();
        db.ensure_migrations_table().await.unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&mut db).await.unwrap();
            sqlx::query("INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES(?,?,1,?,0)")
                .bind(migration.version).bind(migration.description).bind(Sha384::digest(migration.sql.as_bytes()).to_vec())
                .execute(&mut db).await.unwrap();
        }
        sqlx::raw_sql("INSERT INTO self_subjects VALUES ('me','Synthetic',1);
          INSERT INTO decisions VALUES ('choice','me',NULL,'I chose the early train.',10);
          INSERT INTO outcomes VALUES ('outcome','me','choice','The exhibition was closed.',20);
          INSERT INTO decision_outcome_revisions VALUES ('choice',NULL,1,'I took the first train.','2024-01-03',NULL,30);")
            .execute(&mut db).await.unwrap();
        sqlx::query("INSERT INTO raw_user_turns VALUES ('source','me',?,2)")
            .bind(text)
            .execute(&mut db)
            .await
            .unwrap();
        sqlx::query("UPDATE app_metadata SET value=? WHERE key='automatic_understanding'")
            .bind(if automatic { "true" } else { "false" })
            .execute(&mut db)
            .await
            .unwrap();
        (path, db)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

async fn stored(db: &mut SqliteConnection, sql: &str) -> String {
    sqlx::query_scalar(sql).fetch_one(db).await.unwrap()
}

#[test]
fn backup_restore_validates_identity_and_compatibility() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, mut db) = fixture.seed("active.db", "active", true).await;
        let expected = contract(&mut db).await.unwrap();
        let (backup, source) = fixture.seed("backup.sqlite", "backup", false).await;
        source.close().await.unwrap();
        let (_, digest, version) = inspect_selection(backup.clone(), active.clone(), &expected)
            .await
            .unwrap();
        assert_eq!(version, 15);
        assert_eq!(digest_or_copy(&backup, None).unwrap(), digest);
        assert_eq!(selected_path(&active, &active), Err(INVALID));
        let link = fixture.0.join("alias.sqlite");
        fs::hard_link(&active, &link).unwrap();
        assert_eq!(selected_path(&link, &active), Err(INVALID));
        let bad = fixture.0.join("readable.json");
        fs::write(&bad, b"{\"format\":\"nous-user-data\"}").unwrap();
        assert_eq!(
            inspect_selection(bad, active.clone(), &expected).await,
            Err(INVALID)
        );
        let mut source = connect(&backup, false).await.unwrap();
        sqlx::query("UPDATE app_metadata SET value='16' WHERE key='schema_version'")
            .execute(&mut source)
            .await
            .unwrap();
        assert_eq!(validate(&mut source, &expected).await, Err(INCOMPATIBLE));
        sqlx::query("UPDATE app_metadata SET value='15' WHERE key='schema_version'")
            .execute(&mut source)
            .await
            .unwrap();
        sqlx::query("CREATE TABLE foreign_table(id INTEGER)")
            .execute(&mut source)
            .await
            .unwrap();
        assert_eq!(validate(&mut source, &expected).await, Err(INCOMPATIBLE));
        sqlx::query("DROP TABLE foreign_table")
            .execute(&mut source)
            .await
            .unwrap();
        sqlx::query("UPDATE _sqlx_migrations SET checksum = X'AA' WHERE version=5")
            .execute(&mut source)
            .await
            .unwrap();
        assert_eq!(validate(&mut source, &expected).await, Err(INCOMPATIBLE));
        source.close().await.unwrap();
        let broken = fixture.0.join("broken.sqlite");
        let bytes = fs::read(&backup).unwrap();
        fs::write(&broken, &bytes[..101]).unwrap();
        assert!(inspect_selection(broken, active, &expected).await.is_err());
        db.close().await.unwrap();
    });
}

#[test]
fn backup_restore_reopens_and_retains_rollback_archive_and_live_preference() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, mut db) = fixture.seed("active.db", "original 原文", true).await;
        let expected = contract(&mut db).await.unwrap();
        let (staged, mut backup) = fixture
            .seed("source.sqlite", "replacement 备份", false)
            .await;
        sqlx::query("UPDATE self_model_revision_workspace SET document=json_set(document,'$.authorizations',json('[{\"id\":\"auth-from-backup\"}]')) WHERE id=1")
            .execute(&mut backup).await.unwrap();
        sqlx::query("UPDATE candidate_review_workspace SET document=json_set(document,'$.nodes',json('[{\"id\":\"candidate-from-backup\"}]')) WHERE id=1")
            .execute(&mut backup).await.unwrap();
        backup.close().await.unwrap();
        db.close().await.unwrap();
        let result = restore_closed_database(&active, &staged, &expected, false).await;
        let RestoreResult::Restored { recovery_file } = result else {
            panic!("{result:?}");
        };
        assert_ne!(active, recovery_file);
        assert_ne!(staged, recovery_file);
        let mut before = connect(&recovery_file, true).await.unwrap();
        assert_eq!(
            stored(&mut before, "SELECT text FROM raw_user_turns").await,
            "original 原文"
        );
        before.close().await.unwrap();
        let mut restored = connect(&active, false).await.unwrap();
        validate(&mut restored, &expected).await.unwrap();
        assert_eq!(
            stored(&mut restored, "SELECT text FROM raw_user_turns").await,
            "replacement 备份"
        );
        assert_eq!(
            stored(
                &mut restored,
                "SELECT value FROM app_metadata WHERE key='automatic_understanding'"
            )
            .await,
            "true"
        );
        assert_eq!(stored(&mut restored,"SELECT json_extract(document,'$.authorizations[0].id') FROM self_model_revision_workspace").await,"auth-from-backup");
        assert_eq!(
            stored(
                &mut restored,
                "SELECT json_extract(document,'$.nodes[0].id') FROM candidate_review_workspace"
            )
            .await,
            "candidate-from-backup"
        );
        assert_eq!(
            stored(
                &mut restored,
                "SELECT description FROM decision_outcome_revisions"
            )
            .await,
            "I took the first train."
        );
        restored.close().await.unwrap();
    });
}

#[test]
fn backup_restore_recovers_original_on_post_apply_verification_failure() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, mut db) = fixture.seed("active.db", "original", false).await;
        let expected = contract(&mut db).await.unwrap();
        db.close().await.unwrap();
        let (staged, db) = fixture.seed("selected.sqlite", "replacement", true).await;
        db.close().await.unwrap();
        let outcome = restore_closed_database(&active, &staged, &expected, true).await;
        let RestoreResult::OriginalPreserved {
            recovery_file: Some(recovery_file),
        } = outcome
        else {
            panic!("{outcome:?}");
        };
        assert!(recovery_file.is_file());
        let mut reopened = connect(&active, false).await.unwrap();
        validate(&mut reopened, &expected).await.unwrap();
        assert_eq!(
            stored(&mut reopened, "SELECT text FROM raw_user_turns").await,
            "original"
        );
        reopened.close().await.unwrap();
    });
}

#[test]
fn backup_restore_revokes_old_discovery_and_drains_the_closed_pool() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, db) = fixture.seed("active.db", "original", true).await;
        db.close().await.unwrap();
        let pool = SqlitePoolOptions::new()
            .connect_with(SqliteConnectOptions::new().filename(&active))
            .await
            .unwrap();
        let authority = Authority::default();
        let session = authority.open("main").await.unwrap();
        authority
            .update("main", &session, 1, "ALLOW", false)
            .await
            .unwrap();
        let ticket = authority.begin("main", &session, 1).await.unwrap();
        clear_source_authority(&authority, "main", &session)
            .await
            .unwrap();
        assert!(authority
            .with_commit("main", &ticket, ready(()))
            .await
            .is_err());
        assert!(authority
            .with_source_write("main", Some(&session), ready(()))
            .await
            .is_err());
        pool.close().await;
        assert!(pool.acquire().await.is_err());
    });
}

#[test]
fn backup_restore_exclusive_lease_refuses_another_running_database() {
    let fixture = Fixture::new();
    let first = BackupRestore::default();
    let second = BackupRestore::default();
    first.bind_database_directory(&fixture.0).unwrap();
    second.bind_database_directory(&fixture.0).unwrap();
    assert_eq!(first.exclusive_database_use(), Err(UNAVAILABLE));
    first.release_database_use().unwrap();
    second.exclusive_database_use().unwrap();
    assert!(first.bind_database_directory(&fixture.0).is_err());
    second.release_database_use().unwrap();
    first.bind_database_directory(&fixture.0).unwrap();
    first.release_database_use().unwrap();
}

#[test]
fn backup_restore_interrupted_page_copy_keeps_the_original_wal_database() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, mut destination) = fixture
            .seed("active.db", "original WAL record", false)
            .await;
        let expected = contract(&mut destination).await.unwrap();
        assert_eq!(
            stored(&mut destination, "PRAGMA journal_mode=WAL").await,
            "wal"
        );
        let (path, staged) = fixture.seed("backup.sqlite", "other snapshot", true).await;
        staged.close().await.unwrap();
        let mut source = connect(&path, true).await.unwrap();
        {
            let mut source = source.lock_handle().await.unwrap();
            let mut destination = destination.lock_handle().await.unwrap();
            // Finish without reaching SQLITE_DONE. SQLite rolls back the partial copy.
            unsafe {
                let backup = sqlite3_backup_init(
                    destination.as_raw_handle().as_ptr(),
                    c"main".as_ptr(),
                    source.as_raw_handle().as_ptr(),
                    c"main".as_ptr(),
                );
                assert!(!backup.is_null());
                let partial = sqlite3_backup_step(backup, 1);
                let finished = sqlite3_backup_finish(backup);
                assert_eq!(partial, SQLITE_OK);
                assert_eq!(finished, SQLITE_OK);
            }
        }
        destination.close().await.unwrap();
        source.close().await.unwrap();
        let mut reopened = connect(&active, false).await.unwrap();
        validate(&mut reopened, &expected).await.unwrap();
        assert_eq!(
            stored(&mut reopened, "SELECT text FROM raw_user_turns").await,
            "original WAL record"
        );
        reopened.close().await.unwrap();
    });
}

#[test]
fn backup_restore_accepts_the_existing_nous_backup_writer() {
    tauri::async_runtime::block_on(async {
        let fixture = Fixture::new();
        let (active, mut live) = fixture.seed("active.db", "active source", true).await;
        let expected = contract(&mut live).await.unwrap();
        let pool = SqlitePoolOptions::new()
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(&active)
                    .foreign_keys(true),
            )
            .await
            .unwrap();
        let repository = crate::persistence::SqliteSelfModelRepository::new(
            SharedSqlitePool::from_test_pool(pool.clone()),
        );
        let file = fixture.0.join("nous-backup.sqlite");
        crate::application::create_database_backup_to_path(&repository, &file)
            .await
            .unwrap();
        let (_, _, schema_version) = inspect_selection(file, active, &expected).await.unwrap();
        assert_eq!(schema_version, 15);
        pool.close().await;
        live.close().await.unwrap();
    });
}
