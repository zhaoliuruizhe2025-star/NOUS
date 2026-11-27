//! Restore an explicitly selected, standalone backup with SQLite's transactional backup API.
use crate::{
    application::database_backup::{finish_database_backup, TempArtifact},
    native_interaction::Authority,
    persistence::SharedSqlitePool,
    semantic_provider::LocalSemanticProvider,
};
use fs2::FileExt;
use libsqlite3_sys::{
    sqlite3_backup_finish, sqlite3_backup_init, sqlite3_backup_step, SQLITE_DONE, SQLITE_OK,
};
use serde::Serialize;
use sha2::{Digest, Sha256, Sha384};
use sqlx::{sqlite::SqliteConnectOptions, Connection, SqliteConnection};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU8, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{async_runtime::Mutex, AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

const APPLYING: u8 = 1;
const REOPEN: u8 = 2;
const RECOVERY_REQUIRED: u8 = 3;
const INVALID: &str = "restoreInvalidBackup";
const INCOMPATIBLE: &str = "restoreUnsupportedBackup";
const UNAVAILABLE: &str = "restoreUnavailable";
const CHANGED: &str = "restoreBackupChanged";

#[derive(Default)]
pub(crate) struct BackupRestore {
    selection: Mutex<Option<Selection>>,
    phase: AtomicU8,
    database_use: std::sync::Mutex<Option<File>>,
}

impl BackupRestore {
    // All ordinary launches can coexist. Maintenance requires the only lease
    // across processes and retains it until the old document shuts down.
    pub(crate) fn bind_database_directory(&self, directory: &Path) -> io::Result<()> {
        fs::create_dir_all(directory)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(".nous-database-use.lock"))?;
        FileExt::try_lock_shared(&file)?;
        *self
            .database_use
            .lock()
            .map_err(|_| io::Error::other("database use lock unavailable"))? = Some(file);
        Ok(())
    }

    fn exclusive_database_use(&self) -> Result<(), RestoreError> {
        let use_lock = self.database_use.lock().map_err(|_| UNAVAILABLE)?;
        let file = use_lock.as_ref().ok_or(UNAVAILABLE)?;
        FileExt::unlock(file).map_err(|_| UNAVAILABLE)?;
        FileExt::try_lock_exclusive(file).map_err(|_| UNAVAILABLE)
    }

    fn release_database_use(&self) -> Result<(), RestoreError> {
        self.database_use.lock().map_err(|_| UNAVAILABLE)?.take();
        Ok(())
    }

    pub(crate) fn applying(&self) -> bool {
        self.phase.load(Ordering::Acquire) == APPLYING
    }

    pub(crate) fn database_offline(&self) -> bool {
        self.phase.load(Ordering::Acquire) != 0
    }
}

type RestoreError = &'static str;
type Schema = Vec<(String, String, String, Option<String>)>;

struct Contract {
    schema: Schema,
    #[cfg(feature = "isolated-qa")]
    qa_session: Option<String>,
}

async fn contract(db: &mut SqliteConnection) -> Result<Contract, RestoreError> {
    verify_registry(db).await?;
    let objects = schema(db).await?;
    #[cfg(feature = "isolated-qa")]
    let qa_session = if objects
        .iter()
        .any(|(kind, name, _, _)| kind == "table" && name == "qa_sandbox_identity")
    {
        Some(
            sqlx::query_scalar("SELECT session FROM qa_sandbox_identity")
                .fetch_one(&mut *db)
                .await
                .map_err(|_| INVALID)?,
        )
    } else {
        None
    };
    Ok(Contract {
        schema: objects,
        #[cfg(feature = "isolated-qa")]
        qa_session,
    })
}

struct Selection {
    id: String,
    session: String,
    path: PathBuf,
    digest: [u8; 32],
    contract: Contract,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RestorePreview {
    id: String,
    file_name: String,
    schema_version: i64,
}

#[derive(Debug, Serialize)]
#[serde(
    tag = "status",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum RestoreResult {
    Restored { recovery_file: PathBuf },
    OriginalPreserved { recovery_file: Option<PathBuf> },
    RecoveryRequired { recovery_file: PathBuf },
}

fn expected_migrations() -> Vec<(i64, i64, Vec<u8>)> {
    crate::migrations()
        .into_iter()
        .map(|migration| {
            (
                migration.version,
                1,
                Sha384::digest(migration.sql.as_bytes()).to_vec(),
            )
        })
        .collect()
}

async fn verify_registry(db: &mut SqliteConnection) -> Result<i64, RestoreError> {
    let schema: String =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_one(&mut *db)
            .await
            .map_err(|_| INVALID)?;
    let expected = expected_migrations();
    let version = expected.last().ok_or(INCOMPATIBLE)?.0;
    if schema != version.to_string() {
        return Err(INCOMPATIBLE);
    }
    let actual: Vec<(i64, i64, Vec<u8>)> =
        sqlx::query_as("SELECT version, success, checksum FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&mut *db)
            .await
            .map_err(|_| INVALID)?;
    if actual != expected
        && (actual.len() != expected.len()
            || !crate::database_migration::accepts_public_beta5_ledger(&actual))
    {
        return Err(INCOMPATIBLE);
    }
    Ok(version)
}

async fn schema(db: &mut SqliteConnection) -> Result<Schema, RestoreError> {
    sqlx::query_as("SELECT type, name, tbl_name, sql FROM sqlite_schema ORDER BY type, name")
        .fetch_all(db)
        .await
        .map_err(|_| INVALID)
}

async fn validate(db: &mut SqliteConnection, expected: &Contract) -> Result<i64, RestoreError> {
    let version = verify_registry(db).await?;
    if schema(db).await? != expected.schema {
        return Err(INCOMPATIBLE);
    }
    #[cfg(feature = "isolated-qa")]
    if let Some(session) = &expected.qa_session {
        let identity: Vec<String> = sqlx::query_scalar("SELECT session FROM qa_sandbox_identity")
            .fetch_all(&mut *db)
            .await
            .map_err(|_| INVALID)?;
        if identity.as_slice() != [session.as_str()] {
            return Err(INCOMPATIBLE);
        }
    }
    let integrity: Vec<String> = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_all(&mut *db)
        .await
        .map_err(|_| INVALID)?;
    if integrity != ["ok"]
        || sqlx::query("PRAGMA foreign_key_check")
            .fetch_optional(&mut *db)
            .await
            .map_err(|_| INVALID)?
            .is_some()
        || sqlx::query_scalar::<_, i64>("SELECT count(*) FROM self_subjects")
            .fetch_one(&mut *db)
            .await
            .map_err(|_| INVALID)?
            > 1
    {
        return Err(INVALID);
    }
    Ok(version)
}

fn has_local_root(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let Some(Component::Prefix(prefix)) = path.components().next() else {
            return false;
        };
        let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
            return false;
        };
        let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
        // The buffer is a NUL-terminated drive root. Exclude remote and unknown drives.
        path.is_absolute()
            && matches!(
                unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(root.as_ptr()) },
                2 | 3 | 5 | 6
            )
    }
    #[cfg(not(windows))]
    path.is_absolute()
}

fn selected_path(path: &Path, active: &Path) -> Result<PathBuf, RestoreError> {
    if !has_local_root(path) {
        return Err(INVALID);
    }
    let path = path.canonicalize().map_err(|_| INVALID)?;
    if !has_local_root(&path)
        || !path.is_file()
        || same_file::is_same_file(&path, active).map_err(|_| INVALID)?
    {
        return Err(INVALID);
    }
    Ok(path)
}

fn check_standalone(path: &Path) -> Result<File, RestoreError> {
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(suffix);
        if Path::new(&sidecar).try_exists().map_err(|_| INVALID)? {
            return Err(INVALID);
        }
    }
    let file = File::open(path).map_err(|_| INVALID)?;
    let mut header = [0; 100];
    (&file).read_exact(&mut header).map_err(|_| INVALID)?;
    if &header[..16] != b"SQLite format 3\0" || header[18..20] != [1, 1] {
        return Err(INVALID);
    }
    Ok(file)
}

fn digest_or_copy(path: &Path, destination: Option<&Path>) -> Result<[u8; 32], RestoreError> {
    use std::io::{Seek, Write};
    let mut file = check_standalone(path)?;
    file.rewind().map_err(|_| INVALID)?;
    let mut target = destination
        .map(|path| OpenOptions::new().create_new(true).write(true).open(path))
        .transpose()
        .map_err(|_| UNAVAILABLE)?;
    let mut hash = Sha256::new();
    let mut block = [0; 64 * 1024];
    loop {
        let len = file.read(&mut block).map_err(|_| INVALID)?;
        if len == 0 {
            break;
        }
        hash.update(&block[..len]);
        if let Some(target) = target.as_mut() {
            target.write_all(&block[..len]).map_err(|_| UNAVAILABLE)?;
        }
    }
    if let Some(target) = target {
        target.sync_all().map_err(|_| UNAVAILABLE)?;
    }
    Ok(hash.finalize().into())
}

async fn connect(path: &Path, immutable: bool) -> Result<SqliteConnection, RestoreError> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(false)
        .foreign_keys(true)
        .read_only(immutable)
        .immutable(immutable)
        .pragma("trusted_schema", "OFF");
    SqliteConnection::connect_with(&options)
        .await
        .map_err(|_| INVALID)
}

async fn validate_backup(path: &Path, expected: &Contract) -> Result<i64, RestoreError> {
    let mut db = connect(path, true).await?;
    let result = validate(&mut db, expected).await;
    db.close().await.map_err(|_| INVALID)?;
    result
}

async fn inspect_selection(
    path: PathBuf,
    active: PathBuf,
    expected: &Contract,
) -> Result<(PathBuf, [u8; 32], i64), RestoreError> {
    let (path, digest) = tauri::async_runtime::spawn_blocking(move || {
        let path = selected_path(&path, &active)?;
        let digest = digest_or_copy(&path, None)?;
        Ok::<_, RestoreError>((path, digest))
    })
    .await
    .map_err(|_| INVALID)??;
    let version = validate_backup(&path, expected).await?;
    let verified_path = path.clone();
    let after = tauri::async_runtime::spawn_blocking(move || digest_or_copy(&verified_path, None))
        .await
        .map_err(|_| INVALID)??;
    if after != digest {
        return Err(CHANGED);
    }
    Ok((path, digest, version))
}

async fn clear_source_authority(
    authority: &Authority,
    window: &str,
    session: &str,
) -> Result<(), RestoreError> {
    authority
        .with_model_reset(window, session, async { Ok::<_, RestoreError>(()) })
        .await?
}

#[tauri::command]
pub(crate) async fn select_backup_for_restore(
    app: AppHandle,
    window: WebviewWindow,
    authority: State<'_, Authority>,
    state: State<'_, BackupRestore>,
    database: State<'_, SharedSqlitePool>,
    data_session: String,
) -> Result<Option<RestorePreview>, RestoreError> {
    if window.label() != "main" || state.database_offline() {
        return Err(UNAVAILABLE);
    }
    authority
        .with_source_write(window.label(), Some(&data_session), async {})
        .await?;
    let mut selection = state.selection.try_lock().map_err(|_| UNAVAILABLE)?;
    *selection = None;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_parent(&window)
            .add_filter("NOUS SQLite", &["sqlite", "db"])
            .blocking_pick_file()
    })
    .await
    .map_err(|_| UNAVAILABLE)?;
    let Some(picked) = picked else {
        return Ok(None);
    };
    let picked = picked.into_path().map_err(|_| INVALID)?;
    let active = database
        .pool()
        .connect_options()
        .get_filename()
        .to_path_buf();
    if !has_local_root(&active) {
        return Err(UNAVAILABLE);
    }
    let expected = {
        let mut db = database
            .acquire_verified_connection()
            .await
            .map_err(|_| UNAVAILABLE)?;
        contract(db.connection()).await?
    };
    let (path, digest, schema_version) = inspect_selection(picked, active, &expected).await?;
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).map_err(|_| UNAVAILABLE)?;
    let id = nonce
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let file_name = path
        .file_name()
        .ok_or(INVALID)?
        .to_string_lossy()
        .into_owned();
    *selection = Some(Selection {
        id: id.clone(),
        session: data_session,
        path,
        digest,
        contract: expected,
    });
    Ok(Some(RestorePreview {
        id,
        file_name,
        schema_version,
    }))
}

#[tauri::command]
pub(crate) async fn cancel_backup_restore(
    state: State<'_, BackupRestore>,
    id: String,
) -> Result<(), RestoreError> {
    let mut selection = state.selection.lock().await;
    if selection.as_ref().is_some_and(|selected| selected.id == id) {
        *selection = None;
    }
    Ok(())
}

// SQLx parks each SQLite worker while its handle is locked. The two handles
// remain pinned and distinct through backup_finish, including the error path.
async fn replace_contents(
    source: &mut SqliteConnection,
    destination: &mut SqliteConnection,
) -> Result<(), RestoreError> {
    let mut source = source.lock_handle().await.map_err(|_| UNAVAILABLE)?;
    let mut destination = destination.lock_handle().await.map_err(|_| UNAVAILABLE)?;
    let complete = unsafe {
        let backup = sqlite3_backup_init(
            destination.as_raw_handle().as_ptr(),
            c"main".as_ptr(),
            source.as_raw_handle().as_ptr(),
            c"main".as_ptr(),
        );
        if backup.is_null() {
            return Err(UNAVAILABLE);
        }
        let step = sqlite3_backup_step(backup, -1);
        let finish = sqlite3_backup_finish(backup);
        step == SQLITE_DONE && finish == SQLITE_OK
    };
    if complete {
        Ok(())
    } else {
        Err(UNAVAILABLE)
    }
}

fn recovery_file(active: &Path) -> Result<PathBuf, RestoreError> {
    let parent = active.parent().ok_or(UNAVAILABLE)?;
    let directory = parent.join("recovery-backups");
    match fs::create_dir(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(_) => return Err(UNAVAILABLE),
    }
    let metadata = fs::symlink_metadata(&directory).map_err(|_| UNAVAILABLE)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(UNAVAILABLE);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(UNAVAILABLE);
        }
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| UNAVAILABLE)?
        .as_nanos();
    Ok(directory.join(format!(
        "nous-before-restore-{nonce}-{}.sqlite",
        std::process::id()
    )))
}

async fn create_recovery(
    active: &Path,
    db: &mut SqliteConnection,
    expected: &Contract,
) -> Result<PathBuf, RestoreError> {
    let recovery = recovery_file(active)?;
    let artifact = TempArtifact::new(&recovery, "sqlite").map_err(|_| UNAVAILABLE)?;
    crate::persistence::vacuum_into_connection(db, artifact.path())
        .await
        .map_err(|_| UNAVAILABLE)?;
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(artifact.path())
        .and_then(|file| file.sync_all())
        .map_err(|_| UNAVAILABLE)?;
    validate_backup(artifact.path(), expected).await?;
    finish_database_backup(&artifact, &recovery)
        .await
        .map_err(|_| UNAVAILABLE)?;
    Ok(recovery)
}

async fn apply_copy(source: &Path, active: &Path, expected: &Contract) -> Result<(), RestoreError> {
    let mut from = connect(source, true).await?;
    let mut to = connect(active, false).await?;
    replace_contents(&mut from, &mut to).await?;
    to.close().await.map_err(|_| UNAVAILABLE)?;
    from.close().await.map_err(|_| UNAVAILABLE)?;
    let mut reopened = connect(active, false).await?;
    validate(&mut reopened, expected).await?;
    reopened.close().await.map_err(|_| UNAVAILABLE)?;
    Ok(())
}

async fn restore_closed_database(
    active: &Path,
    staged: &Path,
    expected: &Contract,
    fail_after_apply: bool,
) -> RestoreResult {
    let recovery = async {
        let mut active_db = connect(active, false).await?;
        validate(&mut active_db, expected).await?;
        let preference: String = sqlx::query_scalar(
            "SELECT value FROM app_metadata WHERE key='automatic_understanding'",
        )
        .fetch_one(&mut active_db)
        .await
        .map_err(|_| UNAVAILABLE)?;
        if !["true", "false"].contains(&preference.as_str()) {
            return Err(UNAVAILABLE);
        }
        let snapshot = create_recovery(active, &mut active_db, expected).await?;
        active_db.close().await.map_err(|_| UNAVAILABLE)?;
        Ok::<_, RestoreError>((snapshot, preference))
    }
    .await;
    let Ok((recovery_file, preference)) = recovery else {
        return RestoreResult::OriginalPreserved {
            recovery_file: None,
        };
    };
    let prepared = async {
        let mut db = connect(staged, false).await?;
        let rows =
            sqlx::query("UPDATE app_metadata SET value=? WHERE key='automatic_understanding'")
                .bind(preference)
                .execute(&mut db)
                .await
                .map_err(|_| UNAVAILABLE)?
                .rows_affected();
        if rows != 1 {
            return Err(UNAVAILABLE);
        }
        validate(&mut db, expected).await?;
        db.close().await.map_err(|_| UNAVAILABLE)
    }
    .await;
    if prepared.is_err() {
        return RestoreResult::OriginalPreserved {
            recovery_file: Some(recovery_file),
        };
    }
    if apply_copy(staged, active, expected).await.is_ok() && !fail_after_apply {
        return RestoreResult::Restored { recovery_file };
    }
    if apply_copy(&recovery_file, active, expected).await.is_ok() {
        RestoreResult::OriginalPreserved {
            recovery_file: Some(recovery_file),
        }
    } else {
        RestoreResult::RecoveryRequired { recovery_file }
    }
}

#[tauri::command]
pub(crate) async fn restore_database_backup(
    window: WebviewWindow,
    state: State<'_, BackupRestore>,
    authority: State<'_, Authority>,
    database: State<'_, SharedSqlitePool>,
    provider: State<'_, LocalSemanticProvider>,
    data_session: String,
    id: String,
    confirmed: bool,
) -> Result<RestoreResult, RestoreError> {
    if window.label() != "main" || !confirmed || state.database_offline() {
        return Err(UNAVAILABLE);
    }
    let mut pending = state.selection.try_lock().map_err(|_| UNAVAILABLE)?;
    if !pending
        .as_ref()
        .is_some_and(|selected| selected.id == id && selected.session == data_session)
    {
        return Err(CHANGED);
    }
    let Selection {
        path,
        digest,
        contract,
        ..
    } = pending.take().ok_or(CHANGED)?;
    let active = database
        .pool()
        .connect_options()
        .get_filename()
        .to_path_buf();
    let slot = active.with_file_name("nous-restore-stage.sqlite");
    let stage = TempArtifact::new(&slot, "sqlite").map_err(|_| UNAVAILABLE)?;
    let staged = stage.path().to_owned();
    let active_path = active.clone();
    let copied = tauri::async_runtime::spawn_blocking(move || {
        let path = selected_path(&path, &active_path)?;
        digest_or_copy(&path, Some(&staged))
    })
    .await
    .map_err(|_| UNAVAILABLE)??;
    if copied != digest {
        return Err(CHANGED);
    }
    validate_backup(stage.path(), &contract).await?;

    // From now on the old document can neither open a new session nor dispatch
    // application IPC. Closing the shared pool also drains calls already dispatched
    // outside the source-write authority lock.
    state.phase.store(APPLYING, Ordering::Release);
    if let Err(error) = clear_source_authority(&authority, window.label(), &data_session).await {
        state.phase.store(0, Ordering::Release);
        return Err(error);
    }
    provider.shutdown();
    database.pool().close().await;
    let result = if state.exclusive_database_use().is_ok() {
        restore_closed_database(&active, stage.path(), &contract, false).await
    } else {
        RestoreResult::OriginalPreserved {
            recovery_file: None,
        }
    };
    let phase = if matches!(result, RestoreResult::RecoveryRequired { .. }) {
        RECOVERY_REQUIRED
    } else {
        REOPEN
    };
    state.phase.store(phase, Ordering::Release);
    Ok(result)
}

#[tauri::command]
pub(crate) fn reopen_after_backup_restore(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, BackupRestore>,
) -> Result<(), RestoreError> {
    if window.label() != "main" || state.phase.load(Ordering::Acquire) != REOPEN {
        return Err(UNAVAILABLE);
    }
    state.release_database_use()?;
    app.request_restart();
    Ok(())
}

#[cfg(test)]
#[path = "backup_restore_tests.rs"]
mod tests;
