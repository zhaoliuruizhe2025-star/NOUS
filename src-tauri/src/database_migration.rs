//! Validate the original public Beta.5 migration chain without rewriting its ledger.
use sqlx::{
    error::BoxDynError,
    migrate::{Migration, MigrationType, Migrator},
    Connection, SqliteConnection, SqlitePool,
};
use std::{borrow::Cow, io};

const BETA5_SCHEMA: usize = 13;

// The published source bytes match the SHA-384 checksums recorded by the
// official Windows Beta.5 installer. The other historical chain stays intact.
const BETA5_SQL: [&str; 5] = [
    include_str!("../migrations/public-beta5/0001_initialize.sql"),
    include_str!("../migrations/public-beta5/0002_create_self_model.sql"),
    include_str!("../migrations/public-beta5/0003_create_lived_experience_records.sql"),
    include_str!("../migrations/public-beta5/0004_create_evidence_links.sql"),
    include_str!("../migrations/public-beta5/0005_create_structured_corrections.sql"),
];

pub(crate) type Ledger = Vec<(i64, i64, Vec<u8>)>;
type Schema = Vec<(String, String, String, Option<String>)>;

fn migrator(beta5: bool) -> Migrator {
    let migrations = crate::migrations()
        .into_iter()
        .enumerate()
        .map(|(index, migration)| {
            let sql = if beta5 {
                BETA5_SQL.get(index).copied().unwrap_or(migration.sql)
            } else {
                migration.sql
            };
            Migration::new(
                migration.version,
                migration.description.into(),
                MigrationType::ReversibleUp,
                sql.into(),
                false,
            )
        })
        .collect();
    Migrator {
        migrations: Cow::Owned(migrations),
        ..Migrator::DEFAULT
    }
}

fn matches_beta5_ledger(ledger: &Ledger, expected: &Migrator) -> bool {
    (BETA5_SCHEMA..=expected.migrations.len()).contains(&ledger.len())
        && ledger.iter().zip(expected.iter()).all(|(row, migration)| {
            row.0 == migration.version && row.1 == 1 && row.2 == migration.checksum.as_ref()
        })
}

pub(crate) fn accepts_public_beta5_ledger(ledger: &Ledger) -> bool {
    matches_beta5_ledger(ledger, &migrator(true))
}

async fn schema(db: &mut SqliteConnection) -> Result<Schema, sqlx::Error> {
    // Planner statistics are created by SQLite and are not schema constraints.
    sqlx::query_as(
        "SELECT type, name, tbl_name, sql FROM sqlite_schema \
         WHERE name NOT IN ('sqlite_stat1', 'sqlite_stat4') ORDER BY type, name",
    )
    .fetch_all(db)
    .await
}

fn incompatible(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

async fn verify_beta5(
    db: &mut SqliteConnection,
    applied: usize,
    expected: &Migrator,
) -> Result<(), BoxDynError> {
    let version: String =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key = 'schema_version'")
            .fetch_one(&mut *db)
            .await?;
    if version != applied.to_string() {
        return Err(
            incompatible("The public Beta.5 database has an unexpected schema version.").into(),
        );
    }

    let mut clean = SqliteConnection::connect("sqlite::memory:").await?;
    let expected_prefix = Migrator {
        migrations: Cow::Owned(expected.migrations[..applied].to_vec()),
        ..Migrator::DEFAULT
    };
    expected_prefix.run(&mut clean).await?;
    if schema(db).await? != schema(&mut clean).await? {
        return Err(incompatible(
            "The public Beta.5 database structure does not match its release schema.",
        )
        .into());
    }

    let integrity: Vec<String> = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_all(&mut *db)
        .await?;
    if integrity != ["ok"]
        || sqlx::query("PRAGMA foreign_key_check")
            .fetch_optional(&mut *db)
            .await?
            .is_some()
    {
        return Err(incompatible(
            "The public Beta.5 database failed SQLite integrity or foreign-key validation.",
        )
        .into());
    }
    Ok(())
}

pub(crate) async fn migrate(db: &SqlitePool) -> Result<(), BoxDynError> {
    let mut db = db.acquire().await?;
    // Hold the SQLite write reservation across validation and all pending
    // migrations. SQLx uses nested savepoints for its own migration writes.
    let mut tx = db.begin_with("BEGIN IMMEDIATE").await?;
    let has_ledger: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='_sqlx_migrations')",
    )
    .fetch_one(&mut *tx)
    .await?;
    let installations: Ledger = if has_ledger {
        sqlx::query_as("SELECT version, success, checksum FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&mut *tx)
            .await?
    } else {
        Vec::new()
    };

    let beta5 = migrator(true);
    let from_beta5 = installations
        .first()
        .is_some_and(|row| row.0 == 1 && row.2 == beta5.migrations[0].checksum.as_ref());
    let migrations = if from_beta5 {
        if !matches_beta5_ledger(&installations, &beta5) {
            return Err(incompatible(
                "The public Beta.5 migration history is incomplete or inconsistent.",
            )
            .into());
        }
        if installations.len() < beta5.migrations.len() {
            verify_beta5(&mut tx, installations.len(), &beta5).await?;
        }
        beta5
    } else {
        migrator(false)
    };

    migrations.run(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn ledger(pool: &SqlitePool) -> Ledger {
        sqlx::query_as("SELECT version, success, checksum FROM _sqlx_migrations ORDER BY version")
            .fetch_all(pool)
            .await
            .unwrap()
    }

    async fn beta5() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        let mut source = migrator(true);
        source.migrations.to_mut().truncate(BETA5_SCHEMA);
        source.run(&pool).await.unwrap();
        pool
    }

    #[test]
    fn fresh_and_public_beta5_databases_can_restart() {
        tauri::async_runtime::block_on(async {
            let clean = sqlx::sqlite::SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            migrate(&clean).await.unwrap();
            let original_clean = ledger(&clean).await;
            assert_eq!(original_clean.len(), 15);
            assert!(!accepts_public_beta5_ledger(&original_clean));
            migrate(&clean).await.unwrap();
            assert_eq!(ledger(&clean).await, original_clean);

            let pool = beta5().await;
            let before = ledger(&pool).await;
            sqlx::query("INSERT INTO self_subjects VALUES ('self', 'Self', 1)")
                .execute(&pool)
                .await
                .unwrap();
            let original = "Independent synthetic original.\n先停一下，保留原文。";
            sqlx::query("INSERT INTO raw_user_turns VALUES ('test', 'self', ?, 1)")
                .bind(original)
                .execute(&pool)
                .await
                .unwrap();
            migrate(&pool).await.unwrap();
            let upgraded = ledger(&pool).await;
            assert_eq!(&upgraded[..BETA5_SCHEMA], before.as_slice());
            assert_eq!(&upgraded[BETA5_SCHEMA..], &original_clean[BETA5_SCHEMA..]);
            assert!(accepts_public_beta5_ledger(&upgraded));
            assert_eq!(
                sqlx::query_scalar::<_, String>("SELECT text FROM raw_user_turns")
                    .fetch_one(&pool)
                    .await
                    .unwrap(),
                original
            );
            migrate(&pool).await.unwrap();
            assert_eq!(ledger(&pool).await, upgraded);
        });
    }

    #[test]
    fn incompatible_beta5_leaves_the_original_ledger_and_data_untouched() {
        tauri::async_runtime::block_on(async {
            let pool = beta5().await;
            sqlx::query("DROP INDEX story_calibration_one_current")
                .execute(&pool)
                .await
                .unwrap();
            let original = ledger(&pool).await;
            assert!(migrate(&pool)
                .await
                .unwrap_err()
                .to_string()
                .contains("structure"));
            assert_eq!(ledger(&pool).await, original);

            let pool = beta5().await;
            sqlx::query("UPDATE _sqlx_migrations SET checksum=X'00' WHERE version=2")
                .execute(&pool)
                .await
                .unwrap();
            let original = ledger(&pool).await;
            assert!(migrate(&pool)
                .await
                .unwrap_err()
                .to_string()
                .contains("history"));
            assert_eq!(ledger(&pool).await, original);
        });
    }
}
