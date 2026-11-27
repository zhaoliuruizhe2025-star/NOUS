//! Explicit record recall over the Owner's live source text.
use crate::persistence::SharedSqlitePool;
use crate::{
    care_native, contextual_philosophy,
    historical_retrieval::{record_topic_words, RUNNING_ACTIVITY},
};
use regex::Regex;
use serde::Serialize;
use sqlx::{Connection, SqliteConnection};
use std::collections::HashMap;
use tauri::State;

const UNAVAILABLE: &str = "recordRecallUnavailable";
const PAGE_SIZE: usize = 50;
const RELATED_PAGE_SIZE: usize = 12;
const MAX_RELATED_CANDIDATES: usize = 192;
const MAX_REPORT_SCOPE_ROWS: usize = 64;

const ELIGIBLE_RAW: &str = "
    SELECT r.id, r.text, r.submitted_at_ms
    FROM raw_user_turns r
    WHERE r.subject_id = (SELECT id FROM owner)
      AND NOT EXISTS (SELECT 1 FROM story_calibration_versions v WHERE v.source_id = r.id)
      AND NOT EXISTS (SELECT 1 FROM onboarding_context_versions v WHERE v.source_id = r.id)
      AND NOT EXISTS (SELECT 1 FROM history_documents d WHERE d.source_id = r.id AND d.excluded = 1)
      AND NOT EXISTS (SELECT 1 FROM history_corrections c WHERE c.target_id = r.id AND c.target_kind = 'SOURCE')
";
const OWNER: &str = "WITH owner AS (
    SELECT id FROM self_subjects WHERE (SELECT count(*) FROM self_subjects) = 1
)";

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawRecord {
    id: String,
    text: String,
    submitted_at_ms: i64,
}

fn source_query(tail: &str) -> String {
    let sources = include_str!("record_recall_sources.sql");
    format!("{OWNER}, raw AS ({ELIGIBLE_RAW}) {sources} {tail}")
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct Hit {
    kind: String,
    id: String,
    revision: i64,
    status: String,
    recorded_at_ms: i64,
    reported_date: Option<String>,
    excerpt: String,
    omitted_before: bool,
    omitted_after: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecallResults {
    hits: Vec<Hit>,
    has_more: bool,
}

async fn search(database: &SharedSqlitePool, phrase: &str) -> Result<RecallResults, &'static str> {
    let phrase = phrase.trim();
    if phrase.is_empty() || phrase.chars().count() > 200 {
        return Ok(RecallResults {
            hits: Vec::new(),
            has_more: false,
        });
    }

    let mut connection = database
        .acquire_verified_connection()
        .await
        .map_err(|_| UNAVAILABLE)?;
    let sql = source_query(include_str!("record_recall.sql"));
    let mut hits: Vec<Hit> = sqlx::query_as(&sql)
        .bind(phrase)
        .bind((PAGE_SIZE + 1) as i64)
        .fetch_all(&mut **connection.connection())
        .await
        .map_err(|_| UNAVAILABLE)?;
    let has_more = hits.len() > PAGE_SIZE;
    hits.truncate(PAGE_SIZE);
    Ok(RecallResults { hits, has_more })
}

#[tauri::command]
pub(crate) async fn search_saved_records(
    database: State<'_, SharedSqlitePool>,
    phrase: String,
) -> Result<RecallResults, &'static str> {
    search(&database, &phrase).await
}

#[derive(sqlx::FromRow)]
struct RelatedCandidate {
    kind: String,
    id: String,
    text: String,
    revision: i64,
    status: String,
    recorded_at_ms: i64,
    reported_date: Option<String>,
}

impl RelatedCandidate {
    fn anchored_hit(self, matcher: &Regex) -> Option<Hit> {
        let cue = matcher.find(&self.text)?;
        if !permits_related_text(&self.text) {
            return None;
        }

        let before = &self.text[..cue.start()];
        let start = before.char_indices().rev().nth(35).map_or(0, |(i, _)| i);
        let end = cue.end()
            + self.text[cue.end()..]
                .char_indices()
                .nth(54)
                .map_or(self.text.len() - cue.end(), |(i, _)| i);
        let excerpt = self.text[start..end].to_owned();
        Some(Hit {
            kind: self.kind,
            id: self.id,
            revision: self.revision,
            status: self.status,
            recorded_at_ms: self.recorded_at_ms,
            reported_date: self.reported_date,
            excerpt,
            omitted_before: start > 0,
            omitted_after: end < self.text.len(),
        })
    }
}

fn permits_related_text(text: &str) -> bool {
    contextual_philosophy::permits_exploration(text)
        && !care_native::reply(text).pauses_analysis()
}

// Use the same whole-report boundary as Life Paths, including optional meanings.
// The report ID came from the Owner-scoped candidate query in this read snapshot.
async fn report_permits_related(
    connection: &mut SqliteConnection,
    hit: &Hit,
) -> Result<bool, &'static str> {
    let scope: Vec<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT description, NULL AS user_meaning FROM decisions WHERE ?1 = 'decision' AND id = ?2
         UNION ALL
         SELECT description, NULL FROM outcomes WHERE ?1 = 'outcome' AND id = ?2
         UNION ALL
         SELECT description, user_meaning FROM decision_outcome_revisions
         WHERE (?1 = 'decision' AND decision_id = ?2) OR (?1 = 'outcome' AND outcome_id = ?2)
         LIMIT ?3",
    )
    .bind(&hit.kind)
    .bind(&hit.id)
    .bind((MAX_REPORT_SCOPE_ROWS + 1) as i64)
    .fetch_all(connection)
    .await
    .map_err(|_| UNAVAILABLE)?;
    Ok(!scope.is_empty()
        && scope.len() <= MAX_REPORT_SCOPE_ROWS
        && scope.iter().all(|(wording, meaning)| {
            wording.as_deref().is_none_or(permits_related_text)
                && meaning.as_deref().is_none_or(permits_related_text)
        }))
}

async fn search_related(
    database: &SharedSqlitePool,
    phrase: &str,
) -> Result<RecallResults, &'static str> {
    let phrase = phrase.trim();
    if phrase.is_empty() || phrase.chars().count() > 200 {
        return Ok(RecallResults {
            hits: Vec::new(),
            has_more: false,
        });
    }
    let words = record_topic_words(phrase);
    if words.is_empty() {
        return Ok(RecallResults {
            hits: Vec::new(),
            has_more: false,
        });
    }

    // The SQL substring filter limits materialization. Require a full English
    // word or an exact Chinese cue in the original before returning any hit.
    let pattern = words
        .iter()
        .map(|word| {
            let escaped = regex::escape(word);
            match *word {
                "running" => RUNNING_ACTIVITY.to_owned(),
                _ if word.is_ascii() => format!(r"(?i:\b{escaped}\b)"),
                _ => escaped,
            }
        })
        .collect::<Vec<_>>()
        .join("|");
    let matcher = Regex::new(&pattern).map_err(|_| UNAVAILABLE)?;
    let cues = serde_json::to_string(&words).map_err(|_| UNAVAILABLE)?;
    let mut connection = database
        .acquire_verified_connection()
        .await
        .map_err(|_| UNAVAILABLE)?;
    let mut snapshot = connection
        .connection()
        .begin()
        .await
        .map_err(|_| UNAVAILABLE)?;
    let sql = source_query(include_str!("record_recall_related.sql"));
    let candidates: Vec<RelatedCandidate> = sqlx::query_as(&sql)
        .bind(cues)
        .bind(phrase)
        .bind((MAX_RELATED_CANDIDATES + 1) as i64)
        .fetch_all(&mut *snapshot)
        .await
        .map_err(|_| UNAVAILABLE)?;

    let scope_limited = candidates.len() > MAX_RELATED_CANDIDATES;
    let mut hits = Vec::new();
    let mut report_permissions = HashMap::new();
    for candidate in candidates.into_iter().take(MAX_RELATED_CANDIDATES) {
        let Some(hit) = candidate.anchored_hit(&matcher) else {
            continue;
        };
        if matches!(hit.kind.as_str(), "decision" | "outcome") {
            let key = (hit.kind.clone(), hit.id.clone());
            let allowed = match report_permissions.get(&key) {
                Some(&allowed) => allowed,
                None => {
                    let allowed = report_permits_related(&mut snapshot, &hit).await?;
                    report_permissions.insert(key, allowed);
                    allowed
                }
            };
            if !allowed {
                continue;
            }
        }
        hits.push(hit);
        if hits.len() > RELATED_PAGE_SIZE {
            break;
        }
    }
    snapshot.commit().await.map_err(|_| UNAVAILABLE)?;
    let has_more = scope_limited || hits.len() > RELATED_PAGE_SIZE;
    hits.truncate(RELATED_PAGE_SIZE);
    Ok(RecallResults { hits, has_more })
}

#[tauri::command]
pub(crate) async fn search_related_saved_records(
    database: State<'_, SharedSqlitePool>,
    phrase: String,
) -> Result<RecallResults, &'static str> {
    search_related(&database, &phrase).await
}

async fn read_raw(
    database: &SharedSqlitePool,
    id: &str,
) -> Result<Option<RawRecord>, &'static str> {
    let mut connection = database
        .acquire_verified_connection()
        .await
        .map_err(|_| UNAVAILABLE)?;
    sqlx::query_as(&format!("{OWNER} {ELIGIBLE_RAW} AND r.id = ?"))
        .bind(id)
        .fetch_optional(&mut **connection.connection())
        .await
        .map_err(|_| UNAVAILABLE)
}

#[tauri::command]
pub(crate) async fn load_recalled_raw_record(
    database: State<'_, SharedSqlitePool>,
    id: String,
) -> Result<Option<RawRecord>, &'static str> {
    read_raw(&database, &id).await
}

#[cfg(test)]
#[path = "record_recall_tests.rs"]
mod tests;
