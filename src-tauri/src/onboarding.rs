use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sqlx::{Connection, Row};
use tauri::State;

use crate::persistence::SharedSqlitePool;

const ORIGIN: &str = "USER_VOLUNTEERED_ONBOARDING_CONTEXT";
const QUESTIONS: [&str; 4] = ["attention", "context", "misunderstood", "interaction"];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OnboardingError { code: &'static str }

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OnboardingAnswer {
    question_key: String,
    source_id: String,
    text: String,
    revision: i64,
    origin: String,
    supersedes_source_id: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OnboardingWorkspace {
    onboarding_version: i64,
    status: String,
    current_question: i64,
    revision: i64,
    answers: Vec<OnboardingAnswer>,
    source_ids: Vec<String>,
    summary_authority: &'static str,
    independent_evidence: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SaveAnswerRequest { question_key: String, source_id: String, text: String }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AdvanceQuestionRequest { question_key: String, outcome: String }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FinishOnboardingRequest { outcome: String }

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DeleteAnswerRequest { question_key: String }

fn now_ms() -> Result<i64, OnboardingError> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .ok_or(OnboardingError { code: "clockUnavailable" })
}

fn question_index(key: &str) -> Result<i64, OnboardingError> {
    QUESTIONS.iter().position(|candidate| *candidate == key)
        .map(|value| value as i64)
        .ok_or(OnboardingError { code: "invalidQuestion" })
}

async fn load(database: &SharedSqlitePool) -> Result<OnboardingWorkspace, OnboardingError> {
    let mut connection = database.acquire_verified_connection().await
        .map_err(|_| OnboardingError { code: "storageUnavailable" })?;
    let row = sqlx::query("SELECT onboarding_version,status,current_question,revision FROM onboarding_workspace WHERE id=1")
        .fetch_one(&mut **connection.connection()).await
        .map_err(|_| OnboardingError { code: "loadFailed" })?;
    let answers = sqlx::query("SELECT current.question_key,current.source_id,raw.text,current.revision,current.origin,prior.source_id AS supersedes_source_id FROM onboarding_context_versions current JOIN raw_user_turns raw ON raw.id=current.source_id LEFT JOIN onboarding_context_versions prior ON prior.id=current.supersedes_id WHERE current.state='CURRENT' ORDER BY CASE current.question_key WHEN 'attention' THEN 0 WHEN 'context' THEN 1 WHEN 'misunderstood' THEN 2 ELSE 3 END")
        .fetch_all(&mut **connection.connection()).await
        .map_err(|_| OnboardingError { code: "loadFailed" })?
        .into_iter().map(|answer| OnboardingAnswer {
            question_key: answer.get("question_key"), source_id: answer.get("source_id"),
            text: answer.get("text"), revision: answer.get("revision"), origin: answer.get("origin"),
            supersedes_source_id: answer.get("supersedes_source_id"),
        }).collect();
    let source_ids = sqlx::query_scalar("SELECT source_id FROM onboarding_context_versions ORDER BY question_key,revision")
        .fetch_all(&mut **connection.connection()).await.map_err(|_| OnboardingError { code: "loadFailed" })?;
    Ok(OnboardingWorkspace {
        onboarding_version: row.get("onboarding_version"), status: row.get("status"),
        current_question: row.get("current_question"), revision: row.get("revision"), answers, source_ids,
        summary_authority: "EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY", independent_evidence: false,
    })
}

#[tauri::command]
pub(crate) async fn load_onboarding_calibration(database: State<'_, SharedSqlitePool>) -> Result<OnboardingWorkspace, OnboardingError> {
    load(database.inner()).await
}

async fn save_answer_for_pool(database: &SharedSqlitePool, request: SaveAnswerRequest, time: i64) -> Result<OnboardingWorkspace, OnboardingError> {
    save_answer_impl(database, request, time, false).await
}
async fn save_answer_impl(database: &SharedSqlitePool, request: SaveAnswerRequest, time: i64, preference_only: bool) -> Result<OnboardingWorkspace, OnboardingError> {
    let index = question_index(&request.question_key)?;
    if request.source_id.trim().is_empty() || request.text.trim().is_empty() { return Err(OnboardingError { code: "invalidAnswer" }); }
    let mut connection = database.acquire_verified_connection().await.map_err(|_| OnboardingError { code: "storageUnavailable" })?;
    let mut tx = (**connection.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let workspace = sqlx::query("SELECT status,current_question FROM onboarding_workspace WHERE id=1").fetch_one(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let status: String = workspace.get("status");
    let current: i64 = workspace.get("current_question");
    if !preference_only && !matches!(status.as_str(), "COMPLETED" | "SKIPPED") && current != index { return Err(OnboardingError { code: "staleQuestion" }); }
    let subjects: Vec<(String,)> = sqlx::query_as("SELECT id FROM self_subjects ORDER BY created_at_ms,id LIMIT 2").fetch_all(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let subject_id = match subjects.as_slice() {
        [] => { sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('self','Self',?)").bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?; "self".to_string() },
        [(id,)] => id.clone(),
        _ => return Err(OnboardingError { code: "subjectInvariant" }),
    };
    sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES(?,?,?,?)")
        .bind(request.source_id.trim()).bind(subject_id).bind(&request.text).bind(time).execute(&mut *tx).await
        .map_err(|_| OnboardingError { code: "answerConflict" })?;
    let prior: Option<(String, i64, String)> = sqlx::query_as("SELECT id,revision,source_id FROM onboarding_context_versions WHERE question_key=? AND state='CURRENT'")
        .bind(&request.question_key).fetch_optional(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    if let Some((id, _, source)) = &prior { crate::historical_retrieval::correct_in_transaction(&mut tx, source, request.source_id.trim(), false).await.map_err(|_| OnboardingError { code: "saveFailed" })?; sqlx::query("UPDATE onboarding_context_versions SET state='SUPERSEDED' WHERE id=?").bind(id).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?; }
    let answer_revision = prior.as_ref().map_or(1, |(_, revision, _)| revision + 1);
    let version_id = format!("onboarding:{}:{}", request.question_key, answer_revision);
    sqlx::query("INSERT INTO onboarding_context_versions(id,question_key,source_id,revision,supersedes_id,state,origin,created_at_ms) VALUES(?,?,?,?,?,'CURRENT',?,?)")
        .bind(version_id).bind(&request.question_key).bind(request.source_id.trim()).bind(answer_revision)
        .bind(prior.as_ref().map(|(id, _, _)| id)).bind(ORIGIN).bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    sqlx::query("INSERT INTO onboarding_question_progress(question_key,outcome,updated_at_ms) VALUES(?,'ANSWERED',?) ON CONFLICT(question_key) DO UPDATE SET outcome='ANSWERED',updated_at_ms=excluded.updated_at_ms")
        .bind(&request.question_key).bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let next = if preference_only || matches!(status.as_str(), "COMPLETED" | "SKIPPED") { current } else { index + 1 };
    let next_status = if preference_only || matches!(status.as_str(), "COMPLETED" | "SKIPPED") { status.as_str() } else if next >= QUESTIONS.len() as i64 { "COMPLETED" } else { "IN_PROGRESS" };
    sqlx::query("UPDATE onboarding_workspace SET status=?,current_question=?,revision=revision+1,updated_at_ms=?,completed_at_ms=CASE WHEN ?='COMPLETED' THEN ? ELSE completed_at_ms END WHERE id=1")
        .bind(next_status).bind(next).bind(time).bind(next_status).bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    tx.commit().await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    drop(connection);
    load(database).await
}

#[tauri::command]
pub(crate) async fn save_onboarding_answer(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    database: State<'_, SharedSqlitePool>,
    request: SaveAnswerRequest,
) -> Result<OnboardingWorkspace, OnboardingError> {
    let time = now_ms()?;
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            save_answer_for_pool(database.inner(), request, time),
        )
        .await.map_err(|code| OnboardingError { code })?
}

#[tauri::command]
pub(crate) async fn save_interaction_preference(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    database: State<'_, SharedSqlitePool>,
    request: SaveAnswerRequest,
) -> Result<OnboardingWorkspace, OnboardingError> {
    if request.question_key != "interaction" { return Err(OnboardingError { code: "invalidQuestion" }); }
    let time = now_ms()?;
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            save_answer_impl(database.inner(), request, time, true),
        )
        .await.map_err(|code| OnboardingError { code })?
}

async fn advance_question_for_pool(database: &SharedSqlitePool, request: AdvanceQuestionRequest, time: i64) -> Result<OnboardingWorkspace, OnboardingError> {
    let index = question_index(&request.question_key)?;
    if !matches!(request.outcome.as_str(), "SKIPPED" | "UNKNOWN") { return Err(OnboardingError { code: "invalidOutcome" }); }
    let mut connection = database.acquire_verified_connection().await.map_err(|_| OnboardingError { code: "storageUnavailable" })?;
    let mut tx = (**connection.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let current: i64 = sqlx::query_scalar("SELECT current_question FROM onboarding_workspace WHERE id=1 AND status IN ('PENDING','IN_PROGRESS')").fetch_optional(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?.ok_or(OnboardingError { code: "alreadyCompleted" })?;
    if current != index { return Err(OnboardingError { code: "staleQuestion" }); }
    sqlx::query("INSERT INTO onboarding_question_progress(question_key,outcome,updated_at_ms) VALUES(?,?,?) ON CONFLICT(question_key) DO UPDATE SET outcome=excluded.outcome,updated_at_ms=excluded.updated_at_ms")
        .bind(&request.question_key).bind(&request.outcome).bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    let next = index + 1; let status = if next >= QUESTIONS.len() as i64 { "COMPLETED" } else { "IN_PROGRESS" };
    sqlx::query("UPDATE onboarding_workspace SET status=?,current_question=?,revision=revision+1,updated_at_ms=?,completed_at_ms=CASE WHEN ?='COMPLETED' THEN ? ELSE NULL END WHERE id=1")
        .bind(status).bind(next).bind(time).bind(status).bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "saveFailed" })?;
    tx.commit().await.map_err(|_| OnboardingError { code: "saveFailed" })?; drop(connection); load(database).await
}

#[tauri::command]
pub(crate) async fn advance_onboarding_question(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    database: State<'_, SharedSqlitePool>,
    request: AdvanceQuestionRequest,
) -> Result<OnboardingWorkspace, OnboardingError> {
    let time = now_ms()?;
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            advance_question_for_pool(database.inner(), request, time),
        )
        .await.map_err(|code| OnboardingError { code })?
}

#[tauri::command]
pub(crate) async fn finish_onboarding_calibration(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    database: State<'_, SharedSqlitePool>,
    request: FinishOnboardingRequest,
) -> Result<OnboardingWorkspace, OnboardingError> {
    authority
        .with_source_write(window.label(), data_session.as_deref(), async {
            if !matches!(request.outcome.as_str(), "COMPLETED" | "SKIPPED") { return Err(OnboardingError { code: "invalidOutcome" }); }
            let time = now_ms()?;
            let mut connection = database.acquire_verified_connection().await.map_err(|_| OnboardingError { code: "storageUnavailable" })?;
            let affected = sqlx::query("UPDATE onboarding_workspace SET status=?,current_question=4,revision=revision+1,updated_at_ms=?,completed_at_ms=? WHERE id=1 AND (?='SKIPPED' OR current_question=4)")
            .bind(&request.outcome).bind(time).bind(time).bind(&request.outcome).execute(&mut **connection.connection()).await.map_err(|_| OnboardingError { code: "saveFailed" })?.rows_affected();
            if affected != 1 { return Err(OnboardingError { code: "incompleteCalibration" }); }
            drop(connection);
            load(database.inner()).await
        })
        .await.map_err(|code| OnboardingError { code })?
}

async fn delete_answer_for_pool(database: &SharedSqlitePool, request: DeleteAnswerRequest, time: i64) -> Result<OnboardingWorkspace, OnboardingError> {
    question_index(&request.question_key)?;
    let mut connection = database.acquire_verified_connection().await.map_err(|_| OnboardingError { code: "storageUnavailable" })?;
    let mut tx = (**connection.connection()).begin_with("BEGIN IMMEDIATE").await.map_err(|_| OnboardingError { code: "deleteFailed" })?;
    let sources: Vec<(String,)> = sqlx::query_as("SELECT source_id FROM onboarding_context_versions WHERE question_key=?").bind(&request.question_key).fetch_all(&mut *tx).await.map_err(|_| OnboardingError { code: "deleteFailed" })?;
    sqlx::query("DELETE FROM onboarding_context_versions WHERE question_key=?").bind(&request.question_key).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "deleteFailed" })?;
    for (source_id,) in sources { crate::persistence::delete_raw_user_turn_in_transaction(&mut tx, &source_id).await.map_err(|_| OnboardingError { code: "deleteFailed" })?; }
    sqlx::query("DELETE FROM onboarding_question_progress WHERE question_key=?").bind(&request.question_key).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "deleteFailed" })?;
    sqlx::query("UPDATE onboarding_workspace SET revision=revision+1,updated_at_ms=? WHERE id=1").bind(time).execute(&mut *tx).await.map_err(|_| OnboardingError { code: "deleteFailed" })?;
    tx.commit().await.map_err(|_| OnboardingError { code: "deleteFailed" })?; drop(connection); load(database).await
}

#[tauri::command]
pub(crate) async fn delete_onboarding_answer(
    window: tauri::WebviewWindow,
    authority: State<'_, crate::native_interaction::Authority>,
    data_session: Option<String>,
    database: State<'_, SharedSqlitePool>,
    request: DeleteAnswerRequest,
) -> Result<OnboardingWorkspace, OnboardingError> {
    let time = now_ms()?;
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            delete_answer_for_pool(database.inner(), request, time),
        )
        .await.map_err(|code| OnboardingError { code })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

    const MIGRATIONS: [&str; 12] = [
        include_str!("../migrations/0001_initialize.sql"), include_str!("../migrations/0002_create_self_model.sql"),
        include_str!("../migrations/0003_create_lived_experience_records.sql"), include_str!("../migrations/0004_create_evidence_links.sql"),
        include_str!("../migrations/0005_create_structured_corrections.sql"), include_str!("../migrations/0006_create_raw_user_turns.sql"),
        include_str!("../migrations/0007_create_structured_source_provenance.sql"), include_str!("../migrations/0008_candidate_review_workspace.sql"),
        include_str!("../migrations/0009_self_model_revision_workspace.sql"), include_str!("../migrations/0010_local_historical_retrieval.sql"),
        include_str!("../migrations/0011_beta_cognitive_loop.sql"), include_str!("../migrations/0012_first_time_calibration.sql"),
    ];

    async fn database(count: usize) -> (sqlx::SqlitePool, SharedSqlitePool) {
        let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::query("PRAGMA foreign_keys=ON").execute(&pool).await.unwrap();
        for migration in MIGRATIONS.iter().take(count) { sqlx::raw_sql(migration).execute(&pool).await.unwrap(); }
        (pool.clone(), SharedSqlitePool::from_test_pool(pool))
    }

    #[test]
    fn answers_are_raw_sources_revisions_keep_lineage_and_summary_is_not_evidence() {
        tauri::async_runtime::block_on(async {
            let (pool, database) = database(12).await;
            let fresh = load(&database).await.unwrap();
            assert_eq!(fresh.status, "PENDING"); assert_eq!(fresh.onboarding_version, 2); assert!(!fresh.independent_evidence);
            let first = save_answer_for_pool(&database, SaveAnswerRequest { question_key: "attention".into(), source_id: "first".into(), text: "课程占了很多注意力。".into() }, 10).await.unwrap();
            assert_eq!(first.answers[0].origin, ORIGIN); assert_eq!(first.answers[0].text, "课程占了很多注意力。");
            for (at, key) in QUESTIONS.iter().enumerate().skip(1) {
                advance_question_for_pool(&database, AdvanceQuestionRequest { question_key: (*key).into(), outcome: "SKIPPED".into() }, 11 + at as i64).await.unwrap();
            }
            let revised = save_answer_for_pool(&database, SaveAnswerRequest { question_key: "attention".into(), source_id: "second".into(), text: "课程和家人都很重要。".into() }, 20).await.unwrap();
            assert_eq!(revised.status, "COMPLETED"); assert_eq!(revised.answers[0].revision, 2);
            assert_eq!(revised.answers[0].supersedes_source_id.as_deref(), Some("first"));
            let evidence_count: i64 = sqlx::query_scalar("SELECT count(*) FROM evidence_links").fetch_one(&pool).await.unwrap();
            assert_eq!(evidence_count, 0, "onboarding summary must not create Evidence");
            delete_answer_for_pool(&database, DeleteAnswerRequest { question_key: "attention".into() }, 21).await.unwrap();
            let raw_count: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns").fetch_one(&pool).await.unwrap();
            assert_eq!(raw_count, 0, "explicit deletion removes all answer revisions");
        });
    }

    #[test]
    fn schema11_upgrade_offers_version2_once_without_touching_existing_content() {
        tauri::async_runtime::block_on(async {
            let (pool, database) = database(11).await;
            sqlx::query("INSERT INTO self_subjects(id,display_name,created_at_ms) VALUES('self','Self',1)").execute(&pool).await.unwrap();
            sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES('existing','self','existing experience',2)").execute(&pool).await.unwrap();
            sqlx::raw_sql(MIGRATIONS[11]).execute(&pool).await.unwrap();
            let upgraded = load(&database).await.unwrap();
            assert_eq!((upgraded.onboarding_version, upgraded.status.as_str()), (2, "PENDING"));
            for (at, key) in QUESTIONS.iter().enumerate() { advance_question_for_pool(&database, AdvanceQuestionRequest { question_key: (*key).into(), outcome: "SKIPPED".into() }, 10 + at as i64).await.unwrap(); }
            assert_eq!(load(&database).await.unwrap().status, "COMPLETED");
            assert_eq!(sqlx::query_scalar::<_,String>("SELECT text FROM raw_user_turns WHERE id='existing'").fetch_one(&pool).await.unwrap(), "existing experience");
        });
    }

    #[test]
    fn answered_and_skipped_calibration_survives_database_restart() {
        tauri::async_runtime::block_on(async {
            let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/onboarding-tests");
            std::fs::create_dir_all(&directory).unwrap();
            let path = directory.join(format!("restart-{}-{}.sqlite", std::process::id(), now_ms().unwrap()));
            let connect = || SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).create_if_missing(true).foreign_keys(true));
            let pool = connect().await.unwrap();
            for migration in MIGRATIONS { sqlx::raw_sql(migration).execute(&pool).await.unwrap(); }
            let database = SharedSqlitePool::from_test_pool(pool.clone());
            save_answer_for_pool(&database, SaveAnswerRequest { question_key: "attention".into(), source_id: "restart-source".into(), text: "重启后仍应存在。".into() }, 10).await.unwrap();
            for (at, key) in QUESTIONS.iter().enumerate().skip(1) { advance_question_for_pool(&database, AdvanceQuestionRequest { question_key: (*key).into(), outcome: "SKIPPED".into() }, 11 + at as i64).await.unwrap(); }
            pool.close().await; drop(database);
            let reopened_pool = connect().await.unwrap();
            let reopened = SharedSqlitePool::from_test_pool(reopened_pool.clone());
            let state = load(&reopened).await.unwrap();
            assert_eq!(state.status, "COMPLETED"); assert_eq!(state.answers[0].text, "重启后仍应存在。");
            reopened_pool.close().await; drop(reopened); std::fs::remove_file(path).unwrap();
        });
    }

    #[test]
    fn settings_preference_does_not_advance_calibration_and_revision_excludes_old_source() {
      tauri::async_runtime::block_on(async {
        let (pool,db)=database(12).await;
        let first=save_answer_impl(&db,SaveAnswerRequest{question_key:"interaction".into(),source_id:"pref-1".into(),text:"Please be concise.".into()},10,true).await.unwrap();
        assert_eq!(first.status,"PENDING");assert_eq!(first.current_question,0);
        let second=save_answer_impl(&db,SaveAnswerRequest{question_key:"interaction".into(),source_id:"pref-2".into(),text:"Ask fewer questions.".into()},20,true).await.unwrap();
        assert_eq!(second.current_question,0);assert_eq!(second.answers[0].revision,2);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT excluded FROM history_documents WHERE source_id='pref-1'").fetch_one(&pool).await.unwrap(),1);
        delete_answer_for_pool(&db,DeleteAnswerRequest{question_key:"interaction".into()},30).await.unwrap();
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM raw_user_turns").fetch_one(&pool).await.unwrap(),0);
      });
    }
}
