// Only compiled with phase-a-core. Ordinary startup, migrations and persistence stay unchanged.
use crate::{commands, persistence::SharedSqlitePool};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{sqlite::SqliteConnectOptions, Row, SqlitePool};
use std::{
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tauri::State;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Binding {
    version: String,
    run_id: String,
    nonce: String,
    fixture_sha256: String,
    mode: String,
}

struct BoundCore {
    directory: PathBuf,
    database: PathBuf,
    binding: Binding,
}

fn valid_run_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value.starts_with("core-preflight-")
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn no_links(path: &Path) -> Result<()> {
    for ancestor in path.ancestors() {
        if fs::symlink_metadata(ancestor)?.file_type().is_symlink() {
            return Err("linked disposable Core path forbidden".into());
        }
    }
    Ok(())
}

fn resolve() -> Result<BoundCore> {
    let id = std::env::var("NOUS_PHASE_A_CORE_RUN_ID")?;
    if !valid_run_id(&id) {
        return Err("explicit valid Core preflight run ID required".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../experiments/task-018-qualification/foundation/local/phase-a");
    no_links(&root)?;
    let root = root.canonicalize()?;
    let directory = root.join(&id);
    no_links(&directory)?;
    let directory = directory.canonicalize()?;
    if directory.parent() != Some(root.as_path()) {
        return Err("Core directory escaped experiment root".into());
    }
    no_links(&directory.join("binding.json"))?;
    let binding: Binding = serde_json::from_slice(&fs::read(directory.join("binding.json"))?)?;
    if binding.version != "phase-a-core-binding-1"
        || binding.run_id != id
        || binding.nonce.len() != 36
        || binding.fixture_sha256.len() != 64
        || !["preflight-probe", "coexistence"].contains(&binding.mode.as_str())
    {
        return Err("invalid disposable Core manifest".into());
    }
    let database = directory.join("state/nous.db");
    no_links(&database)?;
    let database = database.canonicalize()?;
    if !database.starts_with(&directory) || !database.is_file() {
        return Err("invalid fixture database path".into());
    }
    no_links(&directory.join("webview"))?;
    Ok(BoundCore {
        directory,
        database,
        binding,
    })
}

async fn verify(pool: &SqlitePool, core: &BoundCore) -> Result<Value> {
    let mut connection = pool.acquire().await?;
    let rows = sqlx::query("PRAGMA database_list")
        .fetch_all(&mut *connection)
        .await?;
    let main = rows
        .iter()
        .find(|row| row.get::<String, _>("name") == "main")
        .ok_or("main database absent")?;
    let actual = PathBuf::from(main.get::<String, _>("file")).canonicalize()?;
    if actual != core.database
        || rows
            .iter()
            .any(|r| !["main", "temp"].contains(&r.get::<String, _>("name").as_str()))
    {
        return Err("actual Core SQLite binding differs or has an attached database".into());
    }
    let version: String =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_one(&mut *connection)
            .await?;
    let nonce: String =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='phase_a_binding_nonce'")
            .fetch_one(&mut *connection)
            .await?;
    let fk: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(&mut *connection)
        .await?;
    let integrity: String = sqlx::query_scalar("PRAGMA quick_check")
        .fetch_one(&mut *connection)
        .await?;
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(&mut *connection)
        .await?;
    let fictional: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects WHERE id='fixture-subject' AND display_name='Fictional Phase A Rehearsal'").fetch_one(&mut *connection).await?;
    let raw: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM raw_user_turns WHERE text LIKE 'FICTIONAL FIXTURE:%'",
    )
    .fetch_one(&mut *connection)
    .await?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns")
        .fetch_one(&mut *connection)
        .await?;
    if version != "7"
        || nonce != core.binding.nonce
        || fk != 1
        || integrity != "ok"
        || subjects != 1
        || fictional != 1
        || raw != 2
        || total != 2
    {
        return Err("Core fixture/readiness verification failed".into());
    }
    if !sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(&mut *connection)
        .await?
        .is_empty()
    {
        return Err("fixture foreign-key violations".into());
    }
    Ok(
        json!({"databasePath":actual,"schemaVersion":7,"foreignKeys":true,"foreignKeyViolations":0,"quickCheck":"ok","fictionalSubjects":1,"fictionalRawTurns":raw,"nonceMatched":true}),
    )
}

#[tauri::command]
async fn phase_a_core_probe(
    app: tauri::AppHandle,
    database: State<'_, SharedSqlitePool>,
    core: State<'_, BoundCore>,
    ui: Value,
) -> std::result::Result<(), String> {
    let native = verify(database.pool(), &core)
        .await
        .map_err(|_| "native fixture verification failed")?;
    if ui["schemaVersion"] != 7
        || ui["rawTurns"] != 2
        || ui["contexts"] != 1
        || ui["rendered"] != true
    {
        return Err("frontend Core readiness probe failed".into());
    }
    let receipt = json!({"version":"phase-a-core-live-binding-1","status":"PASS_MODEL_FREE_LIVE_CORE_BINDING",
        "runId":core.binding.run_id,"mode":core.binding.mode,"nonce":core.binding.nonce,"fixtureSha256":core.binding.fixture_sha256,
        "native":native,"frontend":ui,"webviewDataDirectory":core.directory.join("webview"),
        "sqlPluginInstalled":false,"defaultPersistenceOpened":false,"modelsLoaded":0,"phaseAMeasurementCellsObserved":0});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(core.directory.join("live-binding.json"))
        .map_err(|_| "cannot create exclusive binding receipt")?;
    file.write_all(serde_json::to_string_pretty(&receipt).unwrap().as_bytes())
        .map_err(|_| "cannot write binding receipt")?;
    // Exit only this deliberately launched disposable app, after receipt flush.
    file.sync_all()
        .map_err(|_| "cannot flush binding receipt")?;
    if core.binding.mode == "preflight-probe" {
        app.exit(0);
    }
    Ok(())
}

pub(super) fn run() -> Result<()> {
    let core = resolve()?;
    let mut context = tauri::generate_context!();
    context.config_mut().identifier = "com.nous.phase-a-disposable".into();
    context.config_mut().plugins.0.clear();
    for window in &mut context.config_mut().app.windows {
        window.create = false;
        window.visible = core.binding.mode == "coexistence";
        window.data_directory = Some(core.directory.join("webview"));
    }
    // Deliberately no SQL plugin: its app_config_dir creation must never run in this profile.
    let pool = tauri::async_runtime::block_on(async {
        let pool = SqlitePool::connect_with(
            SqliteConnectOptions::new()
                .filename(&core.database)
                .create_if_missing(false)
                .foreign_keys(true),
        )
        .await?;
        verify(&pool, &core).await?;
        Ok::<_, Box<dyn Error>>(pool)
    })?;
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(SharedSqlitePool::from_phase_a_pool(pool))
        .manage(core)
        .setup(|app| {
            let config = app
                .config()
                .app
                .windows
                .first()
                .ok_or("missing Core window")?;
            tauri::WebviewWindowBuilder::from_config(app, config)?
                .initialization_script(include_str!("core_probe.js"))
                .build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::database_status,
            commands::save_structured_capture,
            commands::submit_raw_user_turn,
            commands::load_raw_user_turns,
            commands::delete_raw_user_turn,
            commands::load_structured_history,
            commands::correct_structured_record,
            commands::delete_structured_record,
            commands::export_user_data,
            commands::create_database_backup,
            phase_a_core_probe
        ])
        .run(context)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn core_id_never_accepts_default_or_path_traversal() {
        for value in [
            "",
            "default",
            "../core-preflight-x",
            "core-preflight-../x",
            "core-preflight-a/b",
            "core-preflight-a\\b",
        ] {
            assert!(!valid_run_id(value));
        }
        assert!(valid_run_id("core-preflight-binding-001"));
    }
}
