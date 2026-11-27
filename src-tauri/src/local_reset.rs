//! Confirmed D020 deletion of the single local Self Model, with schema and preferences intact.
use crate::{
    native_interaction::Authority,
    persistence::{PersistenceError, SharedSqlitePool},
    semantic_provider::LocalSemanticProvider,
};
use serde::Serialize;
use sqlx::Connection;
use tauri::{State, WebviewWindow};

// Dependent rows precede parents. Evidence links and correction origins use
// RESTRICT. Several diagnostic references use SET NULL and would otherwise
// retain rows after the last source was deleted.
const PERSONAL_TABLES: &[&str] = &[
    "evidence_links",
    "beta_disputed_relations",
    "beta_feedback_authored_sources",
    "beta_feedback_sources",
    "beta_feedback",
    "beta_clarification_answers",
    "beta_run_sources",
    "beta_runs",
    "beta_source_provenance",
    "interpretation_reviews",
    "situation_source_references",
    "observation_source_references",
    "thought_source_references",
    "situation_representation_origins",
    "observation_representation_origins",
    "thought_representation_origins",
    "situation_corrections",
    "observation_corrections",
    "thought_corrections",
    "onboarding_context_versions",
    "onboarding_question_progress",
    "story_calibration_versions",
    "story_calibration_progress",
    "history_corrections",
    "history_semantics",
    "history_documents",
    "history_features",
    "history_index_queue",
    "raw_user_turns",
    "decision_outcome_revisions",
    "outcomes",
    "decisions",
    "memories",
    "emotions",
    "thoughts",
    "observations",
    "situations",
    "person_references",
    "belief_revisions",
    "beliefs",
    "value_revisions",
    "values",
    "self_subjects",
];
const WORKSPACES: &[(&str, &str)] = &[
    (
        "candidate_review_workspace",
        "UPDATE candidate_review_workspace SET revision=revision+1,
         document=json_object('format','CR-v1','revision',revision+1,'nodes',json('[]'),
         'versions',json('[]'),'reviews',json('[]'))",
    ),
    (
        "self_model_revision_workspace",
        "UPDATE self_model_revision_workspace SET revision=revision+1,
         document=json_object('format','SM-v1','revision',revision+1,'proposals',json('[]'),
         'versions',json('[]'),'authorizations',json('[]'),'authoredSources',json('[]'),
         'events',json('[]'),'relations',json('[]'))",
    ),
    (
        "onboarding_workspace",
        "UPDATE onboarding_workspace SET status='SKIPPED',current_question=0,
         revision=revision+1,updated_at_ms=0,completed_at_ms=NULL",
    ),
    (
        "story_calibration_workspace",
        "UPDATE story_calibration_workspace SET status='SKIPPED',current_question=0,
         revision=revision+1,updated_at_ms=0",
    ),
];
// FTS shadow tables are managed only through the virtual table's rebuild.
const STORAGE_TABLES: &[&str] = &[
    "_sqlx_migrations",
    "app_metadata",
    "history_fts",
    "history_fts_config",
    "history_fts_data",
    "history_fts_docsize",
    "history_fts_idx",
];

fn unsupported() -> PersistenceError {
    PersistenceError::DataInconsistent("Unrecognized local reset scope".into())
}

pub(crate) async fn clear(database: &SharedSqlitePool) -> Result<(), PersistenceError> {
    let mut connection = database.acquire_verified_connection().await?;
    let mut tx = connection
        .connection()
        .begin_with("BEGIN IMMEDIATE")
        .await?;
    let schema: String =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_one(&mut *tx)
            .await?;
    let subject_count: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(&mut *tx)
        .await?;
    let unknown_metadata: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM app_metadata WHERE key NOT IN ('schema_version','automatic_understanding','history_cr_imported')",
    ).fetch_one(&mut *tx).await?;
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type='table' AND substr(name,1,7) <> 'sqlite_'",
    )
    .fetch_all(&mut *tx)
    .await?;
    for table in &tables {
        let qa_identity =
            cfg!(any(test, feature = "isolated-qa")) && table == "qa_sandbox_identity";
        if !qa_identity
            && !PERSONAL_TABLES.contains(&table.as_str())
            && !WORKSPACES.iter().any(|(name, _)| name == table)
            && !STORAGE_TABLES.contains(&table.as_str())
        {
            return Err(unsupported());
        }
    }
    if schema != "15" || subject_count > 1 || unknown_metadata != 0 {
        return Err(unsupported());
    }

    for table in PERSONAL_TABLES {
        sqlx::query(&format!("DELETE FROM \"{table}\""))
            .execute(&mut *tx)
            .await?;
    }
    for (_, statement) in WORKSPACES {
        // Advancing the revision also rejects a stale pre-clear review receipt.
        let statement = format!(
            "{statement} WHERE id=1 AND typeof(revision)='integer' AND revision<9007199254740991"
        );
        if sqlx::query(&statement)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            != 1
        {
            return Err(unsupported());
        }
    }
    sqlx::query("DELETE FROM app_metadata WHERE key='history_cr_imported'")
        .execute(&mut *tx)
        .await?;
    crate::historical_retrieval::compact_deleted_index(&mut tx).await?;

    for table in PERSONAL_TABLES {
        let remaining: i64 =
            sqlx::query_scalar(&format!("SELECT EXISTS(SELECT 1 FROM \"{table}\")"))
                .fetch_one(&mut *tx)
                .await?;
        if remaining != 0 {
            return Err(unsupported());
        }
    }
    if sqlx::query("PRAGMA foreign_key_check")
        .fetch_optional(&mut *tx)
        .await?
        .is_some()
    {
        return Err(unsupported());
    }
    tx.commit().await.map_err(PersistenceError::from)
}

#[derive(Debug, Serialize)]
pub(crate) struct ClearError {
    code: &'static str,
}

#[tauri::command]
pub(crate) async fn clear_local_self_model(
    window: WebviewWindow,
    authority: State<'_, Authority>,
    database: State<'_, SharedSqlitePool>,
    provider: State<'_, LocalSemanticProvider>,
    data_session: String,
    confirmed: bool,
) -> Result<(), ClearError> {
    if window.label() != "main" || !confirmed {
        return Err(ClearError {
            code: "clearConfirmationRequired",
        });
    }
    authority
        .with_model_reset(window.label(), &data_session, async {
            clear(&database).await?;
            // Stop active requests on the owned runtime. Its configuration and files remain.
            provider.shutdown();
            Ok::<_, PersistenceError>(())
        })
        .await
        .map_err(|code| ClearError { code })?
        .map_err(|_| ClearError {
            code: "clearFailed",
        })
}

#[cfg(test)]
#[path = "local_reset_tests.rs"]
mod tests;
