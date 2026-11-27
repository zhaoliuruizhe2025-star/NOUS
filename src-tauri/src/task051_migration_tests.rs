//! Released migration bytes are part of database compatibility, including EOLs.
use sqlx::{migrate::{Migration, MigrationType, Migrator}, sqlite::{SqliteConnectOptions, SqlitePoolOptions}};
use std::path::PathBuf;

pub(crate) fn migrator() -> Migrator {
    Migrator { migrations: super::migrations().into_iter().map(|m|
        Migration::new(m.version, m.description.into(), MigrationType::ReversibleUp, m.sql.into(), false)
    ).collect::<Vec<_>>().into(), ..Migrator::DEFAULT }
}

#[test]
fn released_migration_checksums_are_pinned() {
    let mut expected: Vec<String> = serde_json::from_str(include_str!("../../tests/fixtures/released-schema14-checksums.json")).unwrap();
    // Migration 15 was released in Task098. Pin its approved Task103 checkpoint bytes.
    expected.push("0b0ff79dbe0687ecf70354cba9a187f774d5872490d2429714c288886a43d5aaa4e0ebd4247150565c881fc29e151381".into());
    for (m, checksum) in migrator().iter().zip(&expected) {
        let actual = m.checksum.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(&actual, checksum, "released migration {} bytes changed", m.version);
    }
    assert_eq!(expected.len(), super::migrations().len());
}

#[test]
#[ignore = "Task051 exact isolated old copy; actual SQLx startup migration validation"]
fn task051_old_copy_actual_migrator_reopens_without_changes() {
    assert_eq!(std::env::var("NOUS_TASK051_OLD_COPY").as_deref(), Ok("1"));
    tauri::async_runtime::block_on(async {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("work/task050-validation");
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize().unwrap();
        assert_eq!(root.canonicalize().unwrap(), workspace.join("work/task050-validation"), "test root must not redirect outside this checkout");
        assert!(root.join("isolation.json").is_file());
        let source = root.join("schema14-copy.sqlite");
        let target = root.join("task051-migrator-copy.sqlite");
        assert!(!target.exists());
        // Only a new isolated copy is opened read/write; never the input or AppData.
        let before = std::fs::read(&source).unwrap();
        use std::io::Write;
        std::fs::OpenOptions::new().write(true).create_new(true).open(&target).unwrap().write_all(&before).unwrap();
        let pool = SqlitePoolOptions::new().max_connections(1).connect_with(
            SqliteConnectOptions::new().filename(&target).create_if_missing(false).foreign_keys(true)
        ).await.unwrap();
        migrator().run(&pool).await.unwrap();
        migrator().run(&pool).await.unwrap();
        assert_eq!(sqlx::query_scalar::<_,String>("PRAGMA integrity_check").fetch_one(&pool).await.unwrap(), "ok");
        assert!(sqlx::query("PRAGMA foreign_key_check").fetch_all(&pool).await.unwrap().is_empty());
        pool.close().await;
        assert_eq!(std::fs::read(&source).unwrap(), before);
        assert_eq!(std::fs::read(&target).unwrap(), before);
    });
}
