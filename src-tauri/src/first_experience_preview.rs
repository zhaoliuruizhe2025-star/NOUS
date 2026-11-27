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
    launch(directory,database,pool,reduced,setup_test,false)
}

#[cfg(feature="isolated-qa")]
pub(super) fn run_bound(target:crate::qa_isolation::Target)->Result<(),Box<dyn Error>> {
    let pool=tauri::async_runtime::block_on(async {
        if target.reopen {
            // Read-only ownership check before ANY writable connection or migration.
            let ro=SqlitePool::connect_with(SqliteConnectOptions::new().filename(&target.database).create_if_missing(false).read_only(true)).await?;
            let owner=sqlx::query_scalar::<_,String>("SELECT session FROM qa_sandbox_identity").fetch_all(&ro).await;
            ro.close().await;
            if owner.ok()!=Some(vec![target.session.clone()]){return Err("QA database ownership marker mismatch".into());}
            Ok::<SqlitePool,Box<dyn Error>>(SqlitePool::connect_with(SqliteConnectOptions::new().filename(&target.database).create_if_missing(false).foreign_keys(true)).await?)
        } else {
            let pool=fresh_pool(&target.database).await?;
            sqlx::query("CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL)").execute(&pool).await?;
            sqlx::query("INSERT INTO qa_sandbox_identity VALUES(?)").bind(&target.session).execute(&pool).await?;Ok(pool)
        }
    })?;
    launch(target.directory,target.database,pool,std::env::args().any(|a|a=="--qa-reduced-motion"),false,true)
}

fn launch(directory:PathBuf,database:PathBuf,pool:SqlitePool,reduced:bool,setup_test:bool,qa:bool)->Result<(),Box<dyn Error>> {
    let mut context = super::app_context();
    context.config_mut().identifier = if qa { "com.nous.isolated-qa" } else if setup_test { "com.nous.local-ai-setup-preview" } else { "com.nous.first-experience-preview" }.into();
    context.config_mut().plugins.0.clear();
    for window in &mut context.config_mut().app.windows {
        window.create = false;
        if qa {
            let size=std::env::args().find_map(|a|a.strip_prefix("--qa-size=").map(str::to_string));
            let (width,height)=match size.as_deref(){Some("1920x1080")=>(1920.,1080.),Some("1366x768")=>(1366.,768.),None=>(1366.,768.),_=>return Err("QA size outside reviewed set".into())};
            window.width=width;window.height=height;window.min_width=Some(640.);window.min_height=Some(480.);
        }
        window.title = if qa {"NOUS · Living Cosmos · Isolated QA"} else {"NOUS · First Experience Preview"}.into();
        window.data_directory = Some(directory.join("webview"));
        window.background_color = Some(tauri::window::Color(229, 234, 233, 255));
    }
    let schema_version = tauri::async_runtime::block_on(
        sqlx::query_scalar::<_, String>("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_one(&pool),
    )?
    .parse::<u32>()?;
    // Content-free receipt: inspect isolation without copying any answer into a log.
    fs::write(directory.join("isolation.json"), serde_json::to_vec_pretty(&serde_json::json!({
        "mode":if setup_test {"LOCAL_AI_SETUP_PREVIEW"} else {"FIRST_EXPERIENCE_PREVIEW"}, "databasePath":database,
        "webviewPath":directory.join("webview"), "defaultPersistenceOpened":false,
        "freshDatabase":!qa, "explicitQABinding":qa, "sqlPluginInstalled":false, "schemaVersion":schema_version,"build":"living-cosmos-r1","identity":"com.nous.isolated-qa"
    }))?)?;
    println!("First Experience Preview: {}", directory.display());
    super::application_builder()
        .plugin(tauri_plugin_dialog::init())
        .manage(SharedSqlitePool::from_preview_pool(pool))
        .setup(move |app| {
            #[cfg(feature="isolated-qa")]
            if qa {
                app.state::<crate::backup_restore::BackupRestore>().bind_database_directory(&directory)?;
                app.manage(crate::qa_isolation::SessionDirectory(directory.clone()));
            }
            app.state::<crate::semantic_provider::LocalSemanticProvider>()
                .set_secret_dir(directory.join("provider-secrets"));
            #[cfg(feature="isolated-qa")]
            if qa {
                // Explicit QA-only binding to the existing product provider. The normal
                // build has neither this path nor a fallback to Owner configuration.
                let assets_path = directory.join("local-model-assets.json");
                if assets_path.is_file() {
                    #[derive(serde::Deserialize)]
                    #[serde(deny_unknown_fields)]
                    struct QaAssets { runtime: PathBuf, model: PathBuf }
                    let bytes = fs::read(&assets_path)?;
                    if bytes.len() > 4096 { return Err("QA model binding too large".into()); }
                    let assets: QaAssets = serde_json::from_slice(&bytes)?;
                    if !assets.runtime.is_absolute() || !assets.model.is_absolute() {
                        return Err("QA model binding requires absolute paths".into());
                    }
                    if directory.join("model-profile-v1.json").is_file() {
                        let profile: serde_json::Value = serde_json::from_slice(
                            &fs::read(directory.join("model-profile-v1.json"))?
                        )?;
                        if profile["runtimePath"] != assets.runtime.canonicalize()?.to_string_lossy().as_ref()
                            || profile["modelPath"] != assets.model.canonicalize()?.to_string_lossy().as_ref() {
                            return Err("QA model binding does not match session profile".into());
                        }
                        tauri::async_runtime::block_on(
                            crate::model_profile::local_model_profile(app.handle().clone(), true)
                        )?;
                    } else {
                        crate::model_profile::confirm_profile_assets(
                            app.handle(), assets.runtime, assets.model,
                        )?;
                    }
                }
            }
            let config = app.config().app.windows.first().ok_or("window unavailable")?;
            let script = format!("Object.defineProperty(window, '__NOUS_PREVIEW__', {{value:true,writable:false}});Object.defineProperty(window, '__NOUS_ISOLATED_QA__', {{value:{qa},writable:false}});{}", if reduced { "localStorage.setItem('nous:reduce-motion','1');" } else if qa { "localStorage.removeItem('nous:reduce-motion');" } else { "" });
            let script = if qa {format!("{script}Object.defineProperty(window,'__NOUS_TASK052_BUILD__',{{value:'living-cosmos-r1',writable:false}});")}else{script};
            #[cfg(all(feature="isolated-qa",debug_assertions))]
            let script=if qa {format!("{script}Object.defineProperty(window,'__NOUS_TASK065_RESEARCH_QA__',{{value:true}});")}else{script};
            #[cfg(all(feature="isolated-qa",debug_assertions))]
            let script=if crate::candidate_review::discovery::authorization_qa::enabled(app.handle()){format!("{script}Object.defineProperty(window,'__NOUS_TASK075_AUTH_QA__',{{value:true}});")}else{script};
            let window = tauri::WebviewWindowBuilder::from_config(app, config)?
                // Config data_directory accepts relative paths only in Tauri.
                // The builder API accepts this checked absolute session path.
                .data_directory(directory.join("webview"))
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
