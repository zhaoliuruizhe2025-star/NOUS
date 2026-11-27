//! Explicit user reports. No semantic inference, Candidate or EvidenceLink writes.
use crate::{
    application::{BOOTSTRAP_SUBJECT_DISPLAY_NAME, BOOTSTRAP_SUBJECT_ID},
    care_native, contextual_philosophy,
    domain::{Decision, DecisionId, Outcome, OutcomeId, SelfSubjectId},
    native_interaction::Authority,
    persistence::{PersistenceError, SharedSqlitePool, SqliteSelfModelRepository},
};
use chrono::{Local, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Connection, SqliteConnection};
use tauri::{State, WebviewWindow};

const UNAVAILABLE: &str = "decisionRecordsUnavailable";
const INVALID: &str = "invalidDecisionRecord";
const CHANGED: &str = "decisionRecordChanged";
const DEPENDENCIES: &str = "decisionRecordInUse";

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoredRevision {
    decision_id: Option<String>,
    outcome_id: Option<String>,
    revision: i64,
    description: Option<String>,
    reported_date: Option<String>,
    user_meaning: Option<String>,
    recorded_at_ms: i64,
}

pub(crate) async fn export(
    connection: &mut SqliteConnection,
) -> Result<Vec<StoredRevision>, PersistenceError> {
    sqlx::query_as(
        "SELECT decision_id, outcome_id, revision, description, reported_date,
                           user_meaning, recorded_at_ms FROM decision_outcome_revisions
                    ORDER BY decision_id, outcome_id, revision",
    )
    .fetch_all(connection)
    .await
    .map_err(PersistenceError::from)
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Wording {
    description: String,
    reported_date: Option<String>,
    user_meaning: Option<String>,
}

impl Wording {
    fn validate(&self) -> Result<(), &'static str> {
        if self.description.trim().is_empty()
            || self.description.len() > 16_000
            || self
                .user_meaning
                .as_ref()
                .is_some_and(|text| text.trim().is_empty() || text.len() > 16_000)
        {
            return Err(INVALID);
        }
        if let Some(text) = &self.reported_date {
            let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| INVALID)?;
            if date.format("%Y-%m-%d").to_string() != *text
                || text.starts_with("0000")
                || date > Local::now().date_naive()
            {
                return Err(INVALID);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Version {
    revision: i64,
    recorded_at_ms: i64,
    #[serde(flatten)]
    wording: Wording,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryRecord {
    id: String,
    decision_id: Option<String>,
    versions: Vec<Version>,
    pub(crate) exploration_allowed: bool,
}

#[derive(sqlx::FromRow)]
struct HistoryRow {
    id: String,
    decision_id: Option<String>,
    description: String,
    revision: i64,
    recorded_at_ms: i64,
    reported_date: Option<String>,
    user_meaning: Option<String>,
}

pub(crate) async fn load_records(
    database: &SharedSqlitePool,
    for_life_paths: bool,
) -> Result<Vec<HistoryRecord>, &'static str> {
    let mut connection = database
        .acquire_verified_connection()
        .await
        .map_err(|_| UNAVAILABLE)?;
    // One snapshot, scoped to the single current subject. The existing Life Paths
    // limits still apply by storage time, before text eligibility is checked.
    let rows: Vec<HistoryRow> = sqlx::query_as(
        "WITH selected AS (
             SELECT id, subject_id, description, created_at_ms FROM decisions
             WHERE subject_id = (SELECT id FROM self_subjects WHERE (SELECT count(*) FROM self_subjects) = 1)
             ORDER BY created_at_ms DESC, id LIMIT ?
         ), linked AS (
             SELECT o.id, o.decision_id, o.description, o.created_at_ms,
                    row_number() OVER (PARTITION BY o.decision_id ORDER BY o.created_at_ms DESC, o.id) AS position
             FROM outcomes o JOIN selected d ON d.id = o.decision_id AND d.subject_id = o.subject_id
         ), records AS (
             SELECT id, NULL AS decision_id, description, created_at_ms FROM selected
             UNION ALL
             SELECT id, decision_id, description, created_at_ms FROM linked WHERE ? OR position <= 3
         ), history AS (
             SELECT r.id, r.decision_id, COALESCE(v.description, r.description) AS description,
                    COALESCE(v.revision, 0) AS revision, COALESCE(v.recorded_at_ms, r.created_at_ms) AS recorded_at_ms,
                    v.reported_date, v.user_meaning, r.created_at_ms
             FROM records r LEFT JOIN decision_outcome_revisions v
                ON v.revision = 0 AND ((r.decision_id IS NULL AND v.decision_id = r.id)
                                   OR (r.decision_id IS NOT NULL AND v.outcome_id = r.id))
             UNION ALL
             SELECT r.id, r.decision_id, v.description, v.revision, v.recorded_at_ms,
                    v.reported_date, v.user_meaning, r.created_at_ms
             FROM records r JOIN decision_outcome_revisions v
                ON v.revision > 0 AND ((r.decision_id IS NULL AND v.decision_id = r.id)
                                   OR (r.decision_id IS NOT NULL AND v.outcome_id = r.id))
         )
         SELECT * FROM history ORDER BY decision_id IS NOT NULL, created_at_ms DESC, id, revision",
    )
    .bind(if for_life_paths { 12 } else { -1 })
    .bind(!for_life_paths)
    .fetch_all(&mut **connection.connection())
    .await
    .map_err(|_| UNAVAILABLE)?;
    let mut records: Vec<HistoryRecord> = Vec::new();
    for row in rows {
        if row.revision == 0 {
            records.push(HistoryRecord {
                id: row.id,
                decision_id: row.decision_id,
                versions: Vec::new(),
                exploration_allowed: true,
            });
        }
        let record = records.last_mut().ok_or(UNAVAILABLE)?;
        // Retained versions and the author's optional meanings share the source boundary.
        record.exploration_allowed = record.exploration_allowed
            && permits_exploration(&row.description)
            && row.user_meaning.as_deref().is_none_or(permits_exploration);
        record.versions.push(Version {
            revision: row.revision,
            recorded_at_ms: row.recorded_at_ms,
            wording: Wording {
                description: row.description,
                reported_date: row.reported_date,
                user_meaning: row.user_meaning,
            },
        });
    }
    Ok(records)
}

fn permits_exploration(text: &str) -> bool {
    contextual_philosophy::permits_exploration(text)
        && !care_native::reply(text).pauses_analysis()
}

impl HistoryRecord {
    pub(crate) fn into_current(self) -> (String, Option<String>, String, i64, Option<String>) {
        let original_at = self.versions[0].recorded_at_ms;
        let current = self
            .versions
            .into_iter()
            .last()
            .expect("record has an original");
        (
            self.id,
            self.decision_id,
            current.wording.description,
            original_at,
            current.wording.reported_date,
        )
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Kind {
    Decision,
    Outcome,
}

impl Kind {
    fn table(self) -> &'static str {
        match self {
            Self::Decision => "decisions",
            Self::Outcome => "outcomes",
        }
    }

    fn column(self) -> &'static str {
        match self {
            Self::Decision => "decision_id",
            Self::Outcome => "outcome_id",
        }
    }

    fn ids(self, id: &str) -> (Option<&str>, Option<&str>) {
        match self {
            Self::Decision => (Some(id), None),
            Self::Outcome => (None, Some(id)),
        }
    }
}

#[derive(Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Change {
    Decision {
        id: DecisionId,
        wording: Wording,
    },
    Outcome {
        id: OutcomeId,
        decision_id: DecisionId,
        wording: Wording,
    },
    Correct {
        kind: Kind,
        id: String,
        expected_revision: i64,
        wording: Wording,
    },
    Delete {
        kind: Kind,
        id: String,
        expected_revision: i64,
    },
}

async fn record_version(
    connection: &mut SqliteConnection,
    kind: Kind,
    id: &str,
    revision: i64,
    wording: Wording,
    now: i64,
) -> Result<(), &'static str> {
    let (decision_id, outcome_id) = kind.ids(id);
    sqlx::query("INSERT INTO decision_outcome_revisions
                 (decision_id, outcome_id, revision, description, reported_date, user_meaning, recorded_at_ms)
                 VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(decision_id).bind(outcome_id).bind(revision)
        .bind((revision > 0).then_some(wording.description))
        .bind(wording.reported_date).bind(wording.user_meaning).bind(now)
        .execute(connection).await.map_err(|_| UNAVAILABLE)?;
    Ok(())
}

async fn require_current(
    connection: &mut SqliteConnection,
    kind: Kind,
    id: &str,
    subject: &SelfSubjectId,
    expected: i64,
) -> Result<(), &'static str> {
    let current: Option<i64> =
        sqlx::query_scalar(&format!(
        "SELECT COALESCE((SELECT max(revision) FROM decision_outcome_revisions WHERE {} = ?), 0)
         FROM {} WHERE id = ? AND subject_id = ?", kind.column(), kind.table(),
    ))
        .bind(id)
        .bind(id)
        .bind(subject.as_str())
        .fetch_optional(connection)
        .await
        .map_err(|_| UNAVAILABLE)?;
    if current != Some(expected) {
        return Err(CHANGED);
    }
    Ok(())
}

async fn change(
    database: &SharedSqlitePool,
    request: Change,
    now: i64,
) -> Result<(), &'static str> {
    let mut connection = database
        .acquire_verified_connection()
        .await
        .map_err(|_| UNAVAILABLE)?;
    let mut tx = connection
        .connection()
        .begin_with("BEGIN IMMEDIATE")
        .await
        .map_err(|_| UNAVAILABLE)?;
    let subjects: Vec<String> = sqlx::query_scalar("SELECT id FROM self_subjects LIMIT 2")
        .fetch_all(&mut *tx)
        .await
        .map_err(|_| UNAVAILABLE)?;
    let id = match subjects.as_slice() {
        [id] => id.as_str(),
        [] if matches!(request, Change::Decision { .. }) => {
            sqlx::query(
                "INSERT INTO self_subjects (id, display_name, created_at_ms) VALUES (?, ?, ?)",
            )
            .bind(BOOTSTRAP_SUBJECT_ID)
            .bind(BOOTSTRAP_SUBJECT_DISPLAY_NAME)
            .bind(now)
            .execute(&mut *tx)
            .await
            .map_err(|_| UNAVAILABLE)?;
            BOOTSTRAP_SUBJECT_ID
        }
        _ => return Err(UNAVAILABLE),
    };
    let subject = SelfSubjectId::new(id).map_err(|_| UNAVAILABLE)?;
    match request {
        Change::Decision { id, wording } => {
            wording.validate()?;
            let decision = Decision::new(id, subject, None, wording.description.clone())
                .map_err(|_| INVALID)?;
            SqliteSelfModelRepository::insert_decision(&mut tx, &decision, now)
                .await
                .map_err(|_| UNAVAILABLE)?;
            record_version(
                &mut tx,
                Kind::Decision,
                decision.id().as_str(),
                0,
                wording,
                now,
            )
            .await?;
        }
        Change::Outcome {
            id,
            decision_id,
            wording,
        } => {
            wording.validate()?;
            let outcome = Outcome::new(id, subject, decision_id, wording.description.clone())
                .map_err(|_| INVALID)?;
            SqliteSelfModelRepository::insert_outcome(&mut tx, &outcome, now)
                .await
                .map_err(|_| CHANGED)?;
            record_version(
                &mut tx,
                Kind::Outcome,
                outcome.id().as_str(),
                0,
                wording,
                now,
            )
            .await?;
        }
        Change::Correct {
            kind,
            id,
            expected_revision,
            wording,
        } => {
            wording.validate()?;
            require_current(&mut tx, kind, &id, &subject, expected_revision).await?;
            let revision = expected_revision.checked_add(1).ok_or(INVALID)?;
            record_version(&mut tx, kind, &id, revision, wording, now).await?;
        }
        Change::Delete {
            kind,
            id,
            expected_revision,
        } => {
            require_current(&mut tx, kind, &id, &subject, expected_revision).await?;
            sqlx::query(&format!(
                "DELETE FROM {} WHERE id = ? AND subject_id = ?",
                kind.table()
            ))
            .bind(id)
            .bind(subject.as_str())
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                // SQLite uses trigger code 1811 for ON DELETE RESTRICT.
                if err.as_database_error().is_some_and(|error| {
                    error.is_foreign_key_violation() || error.code().as_deref() == Some("1811")
                }) {
                    DEPENDENCIES
                } else {
                    UNAVAILABLE
                }
            })?;
        }
    }
    tx.commit().await.map_err(|_| UNAVAILABLE)
}

#[tauri::command]
pub(crate) async fn load_decision_records(
    database: State<'_, SharedSqlitePool>,
) -> Result<Vec<HistoryRecord>, &'static str> {
    load_records(database.inner(), false).await
}

#[tauri::command]
pub(crate) async fn change_decision_record(
    window: WebviewWindow,
    authority: State<'_, Authority>,
    database: State<'_, SharedSqlitePool>,
    data_session: Option<String>,
    request: Change,
) -> Result<(), &'static str> {
    authority
        .with_source_write(
            window.label(),
            data_session.as_deref(),
            change(database.inner(), request, Utc::now().timestamp_millis()),
        )
        .await
        .map_err(|_| CHANGED)?
}

#[cfg(test)]
#[path = "decision_history_tests.rs"]
mod tests;
