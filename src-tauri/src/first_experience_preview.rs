//! Debug-only native preview. The normal SQL plugin is never installed on this path.
//! A fresh child directory per launch replaces destructive resets and global env overrides.
use crate::persistence::SharedSqlitePool;
use sqlx::{sqlite::SqliteConnectOptions, Connection, SqlitePool};
use std::{error::Error, fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use tauri::Manager;

fn fresh_directory(root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let root = root.canonicalize()?;
    let mut directory = root.clone();
    for part in ["work", "first-experience-preview"] {
        directory.push(part);
        if !directory.exists() { fs::create_dir(&directory)?; }
        let metadata = fs::symlink_metadata(&directory)?;
        #[cfg(windows)] {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 { return Err("Preview reparse path rejected".into()); }
        }
        if metadata.file_type().is_symlink() || !directory.canonicalize()?.starts_with(&root) {
            return Err("Preview path escaped workspace".into());
        }
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    directory.push(format!("session-{}-{nonce}", std::process::id()));
    fs::create_dir(&directory)?; // create-new: never reuse or delete another session.
    Ok(directory)
}

async fn fresh_pool(path: &Path) -> Result<SqlitePool, Box<dyn Error>> {
    if path.exists() { return Err("Preview database must be new".into()); }
    let pool = SqlitePool::connect_with(SqliteConnectOptions::new().filename(path)
        .create_if_missing(true).foreign_keys(true)).await?;
    let mut connection = pool.acquire().await?;
    let mut tx = connection.begin().await?;
    for migration in super::migrations() { sqlx::raw_sql(migration.sql).execute(&mut *tx).await?; }
    tx.commit().await?;
    drop(connection);
    Ok(pool)
}

pub(super) fn run() -> Result<(), Box<dyn Error>> {
    let reduced = std::env::args().any(|arg| arg == "--preview-reduced-motion");
    let setup_test = std::env::args().any(|arg| arg == "--local-ai-setup-preview");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().ok_or("workspace unavailable")?.to_path_buf();
    let directory = fresh_directory(&root)?;
    let database = directory.join("nous-preview.db");
    let pool = tauri::async_runtime::block_on(fresh_pool(&database))?;
    let mut context = super::app_context();
    context.config_mut().identifier = if setup_test { "com.nous.local-ai-setup-preview" } else { "com.nous.first-experience-preview" }.into();
    context.config_mut().plugins.0.clear();
    for window in &mut context.config_mut().app.windows {
        window.create = false;
        window.title = "NOUS · First Experience Preview".into();
        window.data_directory = Some(directory.join("webview"));
        window.background_color = Some(tauri::window::Color(229, 234, 233, 255));
    }
    // Content-free receipt: inspect isolation without copying any answer into a log.
    fs::write(directory.join("isolation.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "mode":if setup_test {"LOCAL_AI_SETUP_PREVIEW"} else {"FIRST_EXPERIENCE_PREVIEW"}, "databasePath":database,
        "webviewPath":directory.join("webview"), "defaultPersistenceOpened":false,
        "freshDatabase":true, "sqlPluginInstalled":false, "schemaVersion":13
    }))?)?;
    println!("First Experience Preview: {}", directory.display());
    super::application_builder()
        .plugin(tauri_plugin_dialog::init())
        .manage(SharedSqlitePool::from_preview_pool(pool))
        .setup(move |app| {
            app.state::<crate::semantic_provider::LocalSemanticProvider>()
                .set_secret_dir(directory.join("provider-secrets"));
            let config = app.config().app.windows.first().ok_or("window unavailable")?;
            let script = format!("Object.defineProperty(window, '__NOUS_PREVIEW__', {{value:true,writable:false}});{}", if reduced { "localStorage.setItem('nous:reduce-motion','1');" } else { "" });
            let window = tauri::WebviewWindowBuilder::from_config(app, config)?
                .initialization_script(script)
                .build()?;
            // Own-window identity permits scoped native QA without enumerating other apps.
            #[cfg(windows)]
            fs::write(directory.join("window.json"),serde_json::to_vec(&serde_json::json!({"pid":std::process::id(),"windowId":window.hwnd()?.0 as isize}))?)?;
            Ok(())
        }).build(context)?.run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                app.state::<crate::semantic_provider::LocalSemanticProvider>().shutdown();
            }
        });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_launch_creates_fresh_disjoint_databases_without_resetting_previous_answers() {
        let root = std::env::temp_dir().join(format!("nous-preview-test-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir(&root).unwrap();
        let first = fresh_directory(&root).unwrap();
        let second = fresh_directory(&root).unwrap();
        assert_ne!(first, second);
        tauri::async_runtime::block_on(async {
            let db1 = fresh_pool(&first.join("nous-preview.db")).await.unwrap();
            sqlx::raw_sql("INSERT INTO self_subjects VALUES('self','Self',1); INSERT INTO raw_user_turns VALUES('first','self','synthetic preview answer',1);").execute(&db1).await.unwrap();
            let db2 = fresh_pool(&second.join("nous-preview.db")).await.unwrap();
            assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM raw_user_turns").fetch_one(&db2).await.unwrap(), 0);
            assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='first'").fetch_one(&db1).await.unwrap(), "synthetic preview answer");
            assert_eq!(sqlx::query_scalar::<_,String>("SELECT status FROM story_calibration_workspace").fetch_one(&db2).await.unwrap(), "PENDING");
            assert!(fresh_pool(&first.join("nous-preview.db")).await.is_err());
            db1.close().await; db2.close().await;
        });
        fs::remove_dir_all(root).unwrap();
    }
}
