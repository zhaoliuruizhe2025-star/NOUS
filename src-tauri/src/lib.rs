mod native_interaction;
mod contextual_philosophy;
use tauri_plugin_sql::{Migration, MigrationKind};

#[cfg(test)]
mod task051_migration_tests;

mod application;
mod commands;
pub mod domain;
mod persistence;
mod local_reset;
mod backup_restore;
mod database_migration;
mod semantic_provider;
mod semantic_safety;
mod semantic_evidence;
mod model_profile;
mod local_ai_setup;
mod candidate_review;
mod self_model;
mod historical_retrieval;
#[cfg(any(test, feature = "isolated-qa"))]
mod mind_mirror_research;
mod native_relations;
mod native_grounding;
mod concept_memory;
#[cfg(any(test, feature = "isolated-qa"))]
mod cognitive_v2;
#[cfg(any(test, feature = "isolated-qa"))]
mod cognitive_v2_native;
#[cfg(any(test, feature = "isolated-qa"))]
mod trustworthy_cognition;
#[cfg(any(test, feature = "isolated-qa"))]
mod trustworthy_native;
mod care_native;
mod life_paths;
mod decision_history;
mod record_recall;
#[cfg(any(test, feature = "isolated-qa"))]
mod native_grounding_qa;
#[cfg(feature = "isolated-qa")]
mod native_reflection_trial_qa;
mod beta_loop;
mod onboarding;
mod story_calibration;
mod interpretation_review;
#[cfg(any(debug_assertions, feature="isolated-qa"))]
mod first_experience_preview;
#[cfg(any(test,feature="isolated-qa"))]
mod qa_isolation;

#[cfg(feature = "phase-a-core")]
#[path = "../../experiments/task-018-qualification/foundation/phase-a/preflight/core_binding.rs"]
mod phase_a_core;

pub(crate) const DATABASE_URL: &str = "sqlite:nous.db";

fn migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            description: "initialize_local_storage",
            sql: include_str!("../migrations/0001_initialize.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 2,
            description: "create_self_model",
            sql: include_str!("../migrations/0002_create_self_model.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 3,
            description: "create_lived_experience_records",
            sql: include_str!("../migrations/0003_create_lived_experience_records.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 4,
            description: "create_evidence_links",
            sql: include_str!("../migrations/0004_create_evidence_links.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 5,
            description: "create_structured_corrections",
            sql: include_str!("../migrations/0005_create_structured_corrections.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 6,
            description: "create_raw_user_turns",
            sql: include_str!("../migrations/0006_create_raw_user_turns.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 7,
            description: "create_structured_source_provenance",
            sql: include_str!("../migrations/0007_create_structured_source_provenance.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 8,
            description: "candidate_review_workspace",
            sql: include_str!("../migrations/0008_candidate_review_workspace.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 9,
            description: "self_model_revision_workspace",
            sql: include_str!("../migrations/0009_self_model_revision_workspace.sql"),
            kind: MigrationKind::Up,
        },
        Migration {
            version: 10,
            description: "local_historical_retrieval",
            sql: include_str!("../migrations/0010_local_historical_retrieval.sql"),
            kind: MigrationKind::Up,
        },
        Migration { version: 11, description: "beta_cognitive_loop", sql: include_str!("../migrations/0011_beta_cognitive_loop.sql"), kind: MigrationKind::Up },
        Migration { version: 12, description: "first_time_calibration", sql: include_str!("../migrations/0012_first_time_calibration.sql"), kind: MigrationKind::Up },
        Migration { version: 13, description: "story_calibration", sql: include_str!("../migrations/0013_story_calibration.sql"), kind: MigrationKind::Up },
        Migration { version: 14, description: "interpretation_reviews", sql: include_str!("../migrations/0014_interpretation_reviews.sql"), kind: MigrationKind::Up },
        Migration { version: 15, description: "decision_outcome_revisions", sql: include_str!("../migrations/0015_decision_outcome_revisions.sql"), kind: MigrationKind::Up },
    ]
}

// Generate one context per binary. Mac test binaries must not embed Info.plist.
fn app_context() -> tauri::Context<tauri::Wry> {
    #[cfg(test)]
    { tauri::generate_context!(test = true) }
    #[cfg(not(test))]
    { tauri::generate_context!() }
}

#[cfg(feature = "desktop-smoke")]
mod desktop_smoke;
#[cfg(feature = "desktop-smoke")]
pub fn run_desktop_smoke() -> Result<(), Box<dyn std::error::Error>> { desktop_smoke::run() }

// The disposable desktop host and ordinary app use the same production commands.
#[tauri::command]
fn care_route(text: String) -> care_native::Reply {
    care_native::reply(&text)
}

fn application_builder() -> tauri::Builder<tauri::Wry> {
    let production: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
            native_interaction::open_interaction_session,
            native_interaction::sync_interaction_authority,
            native_interaction::begin_optional_discovery,
            native_interaction::begin_optional_philosophy,
            native_interaction::cancel_optional_philosophy,
            contextual_philosophy::load_philosophy_source,
            contextual_philosophy::explore_philosophy,
            life_paths::load_life_paths_history,
            decision_history::load_decision_records,
            decision_history::change_decision_record,
            commands::database_status,
            commands::save_structured_capture,
            commands::submit_raw_user_turn,
            commands::submit_experience_entry,
            commands::load_raw_user_turns,
            record_recall::search_saved_records,
            record_recall::search_related_saved_records,
            record_recall::load_recalled_raw_record,
            commands::delete_raw_user_turn,
            onboarding::load_onboarding_calibration,
            onboarding::save_onboarding_answer,
            onboarding::save_interaction_preference,
            onboarding::advance_onboarding_question,
            onboarding::finish_onboarding_calibration,
            onboarding::delete_onboarding_answer,
            story_calibration::load_story_calibration,
            historical_retrieval::load_living_materials,
            concept_memory::reflection_load, crate::candidate_review::discovery::discover_candidates,
            crate::candidate_review::discovery::load_discovery_readiness,
            crate::candidate_review::discovery::load_discovery_source_review,
            crate::candidate_review::discovery::review_discovery_experience,
            interpretation_review::load_interpretation_reviews,
            interpretation_review::review_interpretation,
            story_calibration::begin_story_calibration,
            story_calibration::save_story_answer,
            story_calibration::advance_story_question,
            story_calibration::finish_story_calibration,
            story_calibration::delete_story_answer,
            commands::load_structured_history,
            commands::correct_structured_record,
            commands::delete_structured_record,
            commands::export_user_data,
            commands::create_database_backup,
            local_reset::clear_local_self_model,
            backup_restore::select_backup_for_restore,
            backup_restore::cancel_backup_restore,
            backup_restore::restore_database_backup,
            backup_restore::reopen_after_backup_restore,
            candidate_review::load_candidate_workspace,
            candidate_review::apply_candidate_operation,
            self_model::load_self_model_workspace,
            self_model::apply_self_model_operation,
            historical_retrieval::load_model_review_materials,
            historical_retrieval::record_history_semantic,
            historical_retrieval::retrieve_local_history,
            historical_retrieval::advance_history_index,
            historical_retrieval::correct_history_interpretation,
            historical_retrieval::load_connect_source,
            beta_loop::load_beta_workspace,
            beta_loop::recover_beta_pipeline,
            beta_loop::advance_beta_pipeline,
            beta_loop::save_beta_feedback,
            beta_loop::automatic_understanding,
            beta_loop::export_beta_feedback,
            beta_loop::link_beta_clarification_answer,
            beta_loop::resolve_beta_feedback,
            beta_loop::classify_beta_feedback,
            beta_loop::review_beta_source_provenance,
            semantic_provider::semantic_provider_status,
            model_profile::local_model_profile,
            model_profile::pick_local_model_file,
            model_profile::confirm_local_model_profile,
            model_profile::set_local_model_automatic,
            model_profile::prepare_local_model,
            local_ai_setup::local_ai_setup_plan,
            local_ai_setup::local_ai_setup_status,
            local_ai_setup::start_local_ai_setup,
            local_ai_setup::cancel_local_ai_setup,
            local_ai_setup::acknowledge_local_ai_setup,
            semantic_provider::select_semantic_provider_assets,
            semantic_provider::request_semantic_proposal,
            semantic_provider::cancel_semantic_proposal,
            semantic_provider::unload_semantic_provider,
            care_route
        ];
    #[cfg(feature = "desktop-smoke")]
    let smoke: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![desktop_smoke::task030_probe, desktop_smoke::task030_finish];
    #[cfg(feature = "isolated-qa")]
    let research: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![mind_mirror_research::task054_load, mind_mirror_research::task054_seed, mind_mirror_research::task054_change,native_relations::task055_load,native_grounding::task056_load,native_grounding_qa::task056_seed,native_grounding_qa::task056_correct,concept_memory::task057_load,concept_memory::task057_confirm,concept_memory::task057_revoke,native_reflection_trial_qa::task061_seed];
    #[cfg(all(feature="isolated-qa",debug_assertions))]
    let reflection_qa: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![trustworthy_native::task065_reflect,trustworthy_native::task065_clear,trustworthy_native::task065_seed];
    #[cfg(all(feature="isolated-qa",debug_assertions))]
    let authority_qa: fn(tauri::ipc::Invoke<tauri::Wry>)->bool=tauri::generate_handler![candidate_review::discovery::authorization_qa::task075_seed,candidate_review::discovery::authorization_qa::task075_release,candidate_review::discovery::authorization_qa::task075_probe];
    let builder = tauri::Builder::default()
        .manage(semantic_provider::LocalSemanticProvider::default())
        .manage(local_ai_setup::LocalAiSetup::default())
        .manage(native_interaction::Authority::default())
        .manage(backup_restore::BackupRestore::default())
        .on_window_event(|window, event| {
            use tauri::Manager;
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.state::<backup_restore::BackupRestore>().applying() {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(move |invoke| {
            use tauri::Manager;
            if invoke.message.webview().state::<backup_restore::BackupRestore>().database_offline()
                && invoke.message.command() != "reopen_after_backup_restore"
            {
                invoke.resolver.reject("restoreReopenRequired");
                return true;
            }
            #[cfg(all(feature="isolated-qa",debug_assertions))]
            if invoke.message.command().starts_with("task075_"){return authority_qa(invoke);}
            #[cfg(all(feature="isolated-qa",debug_assertions))]
            if invoke.message.command().starts_with("task065_"){return reflection_qa(invoke);}
            #[cfg(feature = "desktop-smoke")]
            if invoke.message.command().starts_with("task030_") { return smoke(invoke); }
            #[cfg(feature = "isolated-qa")]
            if invoke.message.command().starts_with("task054_") || invoke.message.command().starts_with("task055_") || invoke.message.command().starts_with("task056_") || invoke.message.command().starts_with("task057_") || invoke.message.command().starts_with("task061_") { return research(invoke); }
            production(invoke)
        });
    #[cfg(all(feature="isolated-qa",debug_assertions))]
    let builder=builder.manage(trustworthy_native::TrustState::default());
    #[cfg(all(feature="isolated-qa",debug_assertions))]
    let builder=builder.manage(candidate_review::discovery::authorization_qa::Barrier::default());
    builder
}

#[cfg(feature="isolated-qa")]
pub fn run_isolated_qa()->Result<(),Box<dyn std::error::Error>> {
    let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("QA workspace unavailable")?;
    let target=qa_isolation::resolve(root,&std::env::args().skip(1).collect::<Vec<_>>())?;
    first_experience_preview::run_bound(target)
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[cfg(not(feature = "phase-a-core"))]
pub fn run() {
    #[cfg(feature="isolated-qa")]
    {if let Err(error)=run_isolated_qa(){eprintln!("Isolated QA refused: {error}");std::process::exit(2);}}
    #[cfg(not(feature="isolated-qa"))]
    run_normal();
}
#[cfg(all(not(feature="phase-a-core"),not(feature="isolated-qa")))]
fn run_normal() {
    if std::env::args().any(|arg| arg == "--first-experience-preview") {
        #[cfg(debug_assertions)]
        first_experience_preview::run().expect("Preview failed; normal persistence was NOT opened");
        #[cfg(not(debug_assertions))]
        panic!("First Experience Preview requires the development launcher; no persistence opened");
        return;
    }
    let app = application_builder()
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("nous-database-use").setup(|app, _| {
            use tauri::Manager;
            let directory = app.path().app_config_dir()?;
            app.state::<backup_restore::BackupRestore>().bind_database_directory(&directory)?;
            Ok(())
        }).build())
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("nous-database-migration").setup(|app, _| {
            use tauri::Manager;
            persistence::install_shared_sqlite_pool(app)?;
            let database = app.state::<persistence::SharedSqlitePool>();
            tauri::async_runtime::block_on(database_migration::migrate(database.pool()))
                .map_err(|error| error as Box<dyn std::error::Error>)
        }).build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::Manager;
            app.state::<semantic_provider::LocalSemanticProvider>()
                .set_secret_dir(app.path().app_cache_dir()?.join("local-provider-secrets"));
            Ok(())
        })
        .build(app_context());
    let app = match app {
        Ok(app) => app,
        Err(error) => {
            eprintln!("NOUS startup failed: {error}");
            #[cfg(windows)]
            show_windows_startup_error(&error);
            std::process::exit(1);
        }
    };
    app.run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                use tauri::Manager;
                app.state::<semantic_provider::LocalSemanticProvider>()
                    .shutdown();
            }
        });
}

#[cfg(all(windows, not(feature = "phase-a-core"), not(feature = "isolated-qa")))]
fn show_windows_startup_error(error: &tauri::Error) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

    let guidance = include_str!("database_startup_error.txt").trim();
    let message: Vec<u16> = format!("{guidance}\n\n{error}").encode_utf16().chain([0]).collect();
    let title: Vec<u16> = "NOUS".encode_utf16().chain([0]).collect();
    // A blocking native dialog is safe here: the Tauri event loop has not started.
    unsafe { MessageBoxW(std::ptr::null_mut(), message.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR) };
}

#[cfg(feature = "phase-a-core")]
pub fn run() {
    phase_a_core::run()
        .expect("disposable Phase A Core preflight failed; no default persistence fallback");
}

#[cfg(test)]
mod tests {
    use super::migrations;

    #[test]
    fn contains_the_registered_task_migrations() {
        let migrations = migrations();

        assert_eq!(migrations.len(), 15);
        assert_eq!(migrations[0].version, 1);
        assert_eq!(migrations[0].description, "initialize_local_storage");
        assert!(migrations[0].sql.contains("app_metadata"));
        assert_eq!(migrations[1].version, 2);
        assert_eq!(migrations[1].description, "create_self_model");
        assert!(migrations[1].sql.contains("CREATE TABLE \"values\""));
        assert_eq!(migrations[2].version, 3);
        assert_eq!(migrations[2].description, "create_lived_experience_records");
        assert!(migrations[2].sql.contains("CREATE TABLE memories"));
        assert!(migrations[2].sql.contains("CREATE TABLE decisions"));
        assert!(migrations[2].sql.contains("CREATE TABLE outcomes"));
        assert_eq!(migrations[3].version, 4);
        assert_eq!(migrations[3].description, "create_evidence_links");
        assert!(migrations[3].sql.contains("CREATE TABLE evidence_links"));
        assert_eq!(migrations[4].version, 5);
        assert_eq!(migrations[4].description, "create_structured_corrections");
        assert!(migrations[4]
            .sql
            .contains("CREATE TABLE thought_corrections"));
        assert_eq!(migrations[5].version, 6);
        assert!(migrations[5].sql.contains("CREATE TABLE raw_user_turns"));
        assert_eq!(migrations[6].version, 7);
        assert!(migrations[6]
            .sql
            .contains("CREATE TABLE thought_source_references"));
        assert_eq!(migrations[7].version, 8);
        assert!(migrations[7].sql.contains("CREATE TABLE candidate_review_workspace"));
        assert_eq!(migrations[8].version, 9);
        assert!(migrations[8].sql.contains("CREATE TABLE self_model_revision_workspace"));
        assert_eq!(migrations[11].version, 12);
        assert!(migrations[11].sql.contains("CREATE TABLE onboarding_workspace"));
        assert_eq!(migrations[12].version, 13);
        assert!(migrations[12].sql.contains("CREATE TABLE story_calibration_workspace"));
    }
}
