//! Task027: bounded local retrieval, not evidence selection or psychological reasoning.
use crate::persistence::{PersistenceError, SharedSqlitePool};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Connection, Row, Sqlite, Transaction};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;
use tauri::State;

const BATCH: i64 = 512;
const POOL_LIMIT: i64 = 96;
const SCHEMA: &str = include_str!("../../src/app/semantic_provider_assets/schema.json");
fn fail(s: &str) -> PersistenceError {
    PersistenceError::NotReady(s.into())
}
async fn single_owner(tx: &mut Transaction<'_, Sqlite>) -> Result<(), PersistenceError> {
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM self_subjects LIMIT 2")
        .fetch_all(&mut **tx)
        .await?;
    if ids.len() != 1 {
        return Err(fail("History is scoped to one current user"));
    }
    Ok(())
}

/// English words and CJK bigrams: no model, dictionary service, or hidden inference.
pub(crate) fn terms(text: &str) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    let mut word = String::new();
    let mut last_cjk = None;
    let flush = |w: &mut String, r: &mut BTreeSet<String>| {
        if w.len() >= 2
            && ![
                "the", "and", "was", "were", "this", "that", "with", "have", "had", "for", "but",
                "not", "my", "me", "to", "of", "it", "is", "in", "on", "am", "an", "as", "at",
                "be",
            ]
            .contains(&w.as_str())
        {
            r.insert(w.clone());
        }
        w.clear();
    };
    for c in text.chars().take(32768) {
        if ('\u{3400}'..='\u{9fff}').contains(&c) {
            flush(&mut word, &mut result);
            if let Some(p) = last_cjk {
                result.insert(format!("{p}{c}"));
            }
            last_cjk = Some(c);
        } else {
            last_cjk = None;
            if c.is_alphanumeric() {
                word.extend(c.to_lowercase());
            } else {
                flush(&mut word, &mut result);
            }
        }
    }
    flush(&mut word, &mut result);
    result
}

// The local retrieval vocabulary is shared with direct related-record search.
const TOPIC_WORDS: [(&str, &[&str]); 6] = [
    (
        "work",
        &["work", "job", "career", "工作", "职业"],
    ),
    (
        "study",
        &["course", "exam", "school", "学业", "课程", "考试"],
    ),
    (
        "exercise",
        &["exercise", "jog", "running", "锻炼", "跑步", "运动"],
    ),
    ("opportunity", &["opportunity", "offer", "机会", "邀约"]),
    ("sleep", &["sleep", "睡眠", "睡觉"]),
    ("pressure", &["pressure", "stress", "压力"]),
];

// The unqualified word "running" also describes operating equipment or software.
pub(crate) const RUNNING_ACTIVITY: &str = r"(?i:\b(?:went|go|gone|out)\s+running\b)";

/// Exact English token or Chinese phrase cues for a direct user lookup. The
/// interpretation matcher below retains its original prefix behavior.
pub(crate) fn record_topic_words(text: &str) -> Vec<&'static str> {
    let lexical = terms(text);
    let running_as_activity = text.eq_ignore_ascii_case("running")
        || (lexical.contains("running")
            && regex::Regex::new(RUNNING_ACTIVITY)
                .expect("valid activity cue")
                .is_match(text));
    TOPIC_WORDS
        .into_iter()
        .filter(|(_, words)| {
            words.iter().any(|word| {
                if word.is_ascii() {
                    lexical.contains(*word) && (*word != "running" || running_as_activity)
                } else {
                    text.contains(*word)
                }
            })
        })
        .flat_map(|(_, words)| words.iter().copied())
        .collect()
}

fn topics(t: &str) -> BTreeSet<String> {
    let x = t.to_lowercase();
    let lexical = terms(&x);
    // Small engineering vocabulary, not a psychological ontology. No user properties.
    TOPIC_WORDS
        .into_iter()
        .filter(|(_, words)| {
            words.iter().any(|w| {
                if w.is_ascii() {
                    lexical
                        .iter()
                        .any(|t| t == w || (w.len() >= 4 && t.starts_with(w)))
                } else {
                    x.contains(w)
                }
            })
        })
        .map(|(topic, _)| topic.to_string())
        .collect()
}

fn choice(wire: &Value) -> Option<&'static str> {
    let mut found = BTreeSet::new();
    for i in wire["items"].as_array().into_iter().flatten() {
        if i["kind"] != "decision" || i["perspective"] != "user" || i["modality"] != "reported" {
            continue;
        }
        let s = i["support"]["excerpt"]
            .as_str()
            .unwrap_or("")
            .to_lowercase();
        // Negation/ambiguous polarity remains unknown. Contrast is a search opportunity only.
        if s.contains("not ")
            || s.contains("didn't")
            || s.contains("没有")
            || s.contains("没接受")
            || s.contains("没拒绝")
        {
            continue;
        }
        if s.contains("i accepted") || s.contains("我接受") {
            found.insert("ACCEPTED");
        }
        if s.contains("i declined") || s.contains("i refused") || s.contains("我拒绝") {
            found.insert("DECLINED");
        }
    }
    if found.len() == 1 {
        found.into_iter().next()
    } else {
        None
    }
}

/// Shape validation against the *existing frozen schema*, plus mechanical grounding.
/// This rejects illegal results; it never repairs a model output.
fn shape(v: &Value, s: &Value) -> bool {
    if let Some(t) = s["type"].as_str() {
        if !match t {
            "object" => v.is_object(),
            "array" => v.is_array(),
            "string" => v.is_string(),
            "boolean" => v.is_boolean(),
            "integer" => v.as_i64().is_some(),
            "number" => v.is_number(),
            _ => false,
        } {
            return false;
        }
    }
    if let Some(e) = s["enum"].as_array() {
        if !e.contains(v) {
            return false;
        }
    }
    if let Some(min) = s["minLength"].as_u64() {
        if v.as_str()
            .is_some_and(|t| t.trim().chars().count() < min as usize)
        {
            return false;
        }
    }
    if let Some(min) = s["minimum"].as_i64() {
        if v.as_i64().is_some_and(|n| n < min) {
            return false;
        }
    }
    if let Some(a) = v.as_array() {
        if a.len() < s["minItems"].as_u64().unwrap_or(0) as usize {
            return false;
        }
        if !s["items"].is_null() && a.iter().any(|i| !shape(i, &s["items"])) {
            return false;
        }
    }
    if let Some(o) = v.as_object() {
        if s["required"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|k| !o.contains_key(k.as_str().unwrap_or("")))
        {
            return false;
        }
        for (k, value) in o {
            if let Some(spec) = s["properties"].get(k) {
                if !shape(value, spec) {
                    return false;
                }
            } else if s["additionalProperties"] == false {
                return false;
            }
        }
    }
    true
}
pub(crate) fn validate_wire(wire: &Value, id: &str, raw: &str) -> Result<(), PersistenceError> {
    let s: Value = serde_json::from_str(SCHEMA).map_err(|_| fail("Schema unavailable"))?;
    if wire.to_string().len() > 65536 || !shape(wire, &s) || wire["sourceTurnId"] != id {
        return Err(fail("Invalid semantic proposal"));
    }
    let clarify = wire["recommendedInteractionAction"] == "CLARIFY";
    if clarify != wire.get("clarification").is_some() {
        return Err(fail("Action invariant violated"));
    }
    let mut ids = BTreeSet::new();
    for i in wire["items"].as_array().into_iter().flatten() {
        if i["kind"]=="explicitBelief" && (i["perspective"]!="user" || i["modality"]!="reported" || i["endorsement"]!="explicit" || i.get("temporalScope").is_none()) {return Err(fail("Belief endorsement missing"));}
        if !ids.insert(i["id"].as_str().unwrap_or(""))
            || i["support"]["sourceTurnId"] != id
            || !raw.contains(i["support"]["excerpt"].as_str().unwrap_or("\0"))
        {
            return Err(fail("Semantic source grounding failed"));
        }
    }
    for r in wire["reportedRelations"].as_array().into_iter().flatten() {
        if wire["recommendedInteractionAction"]=="STOP_OR_LIMIT" || r["fromItemId"]==r["toItemId"] || !ids.contains(r["fromItemId"].as_str().unwrap_or("")) || !ids.contains(r["toItemId"].as_str().unwrap_or("")) || r["support"]["sourceTurnId"]!=id || !raw.contains(r["support"]["excerpt"].as_str().unwrap_or("\0")) {return Err(fail("Relation source grounding failed"));}
    }
    if clarify {
        let q = &wire["clarification"];
        let count = wire["unknowns"].as_array().map_or(0, Vec::len);
        if q["targetUnknownIndex"]
            .as_u64()
            .is_none_or(|n| n as usize >= count)
            || q["questionBasis"]["itemIds"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|i| !ids.contains(i.as_str().unwrap_or("")))
        {
            return Err(fail("Invalid clarification references"));
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SemanticRecord {
    pub source_id: String,
    pub wire: Value,
    pub provider_identity: Value,
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CorrectionRequest {
    pub source_id: String,
    pub correction_source_id: String,
    pub target_kind: String,
}
pub(crate) async fn correct(
    db: &SharedSqlitePool,
    r: CorrectionRequest,
) -> Result<(), PersistenceError> {
    if !["SOURCE", "INTERPRETATION"].contains(&r.target_kind.as_str())
        || r.source_id == r.correction_source_id
    {
        return Err(fail("Invalid correction target"));
    }
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    let owned:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns a JOIN raw_user_turns b ON a.subject_id=b.subject_id WHERE a.id=? AND b.id=?").bind(&r.source_id).bind(&r.correction_source_id).fetch_one(&mut *tx).await?;
    if owned != 1 {
        return Err(fail("Saved user correction source required"));
    }
    correct_in_transaction(&mut tx, &r.source_id, &r.correction_source_id, r.target_kind == "INTERPRETATION").await?;
    tx.commit().await?;
    Ok(())
}

/// Reused by explicit answer revision: correction and all dependent invalidation commit together.
pub(crate) async fn correct_in_transaction(tx: &mut Transaction<'_, Sqlite>, source_id: &str, correction_source_id: &str, interpretation_only: bool) -> Result<(), PersistenceError> {
    sqlx::query("INSERT OR IGNORE INTO history_corrections VALUES(?,?,?)")
        .bind(source_id)
        .bind(correction_source_id)
        .bind(if interpretation_only { "INTERPRETATION" } else { "SOURCE" })
        .execute(&mut **tx)
        .await?;
    sqlx::query("UPDATE history_semantics SET state='STALE',revision=revision+1 WHERE source_id=?")
        .bind(source_id)
        .execute(&mut **tx)
        .await?;
    index_one(tx, source_id).await?;
    if !interpretation_only {
        sqlx::query("UPDATE history_documents SET excluded=1,body='' WHERE source_id=?")
            .bind(source_id)
            .execute(&mut **tx)
            .await?;
        sqlx::query("DELETE FROM history_features WHERE source_id=?")
            .bind(source_id)
            .execute(&mut **tx)
            .await?;
    }
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| fail("Invalid clock"))?
        .as_millis() as i64;
    crate::candidate_review::invalidate_history_source(
        tx,
        source_id,
        interpretation_only,
        correction_source_id,
        at,
    )
    .await?;
    Ok(())
}

pub(crate) async fn invalidate_interpretation(tx: &mut Transaction<'_, Sqlite>, source_id: &str, review_id: &str, at: i64) -> Result<(), PersistenceError> {
    sqlx::query("UPDATE history_semantics SET state='STALE',revision=revision+1 WHERE source_id=?")
        .bind(source_id).execute(&mut **tx).await?;
    index_one(tx,source_id).await?;
    crate::candidate_review::invalidate_history_source(tx,source_id,true,review_id,at).await
}
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    pub current_experience_id: String,
    pub history_allowed: bool,
    #[serde(default)]
    pub excluded_sources: Vec<String>,
    #[serde(default)]
    pub excluded_topics: Vec<String>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub explicit_reference: Option<String>,
    pub selection_feedback_id: Option<String>,
    pub top_k: Option<usize>,
}
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct History {
    pub source: Value,
    pub semantic: Option<Value>,
    pub semantic_revision: Option<i64>,
    pub rank: usize,
    pub retrieval_score: f64,
    pub signals: Vec<String>,
    pub lane: &'static str,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResultSet {
    pub status: &'static str,
    pub index_state: &'static str,
    pub pending: i64,
    pub current: Option<History>,
    pub results: Vec<History>,
    pub trace: Value,
}

pub(crate) async fn record(
    db: &SharedSqlitePool,
    r: SemanticRecord,
) -> Result<(), PersistenceError> {
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    single_owner(&mut tx).await?;
    let raw: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?")
        .bind(&r.source_id)
        .fetch_one(&mut *tx)
        .await?;
    validate_wire(&r.wire, &r.source_id, &raw)?;
    if crate::semantic_safety::stance_conflict(&raw, &r.wire) {
        return Err(fail("SAFETY_SOURCE_STANCE_CONFLICT"));
    }
    if let Some(expected)=r.provider_identity.get("sourceBinding") {
        let current=crate::semantic_evidence::capture_tx(&mut tx,&r.source_id).await?;
        if expected!=&current {return Err(fail("SOURCE_CHANGED_BEFORE_SEMANTIC_SAVE"));}
    }
    if !r.provider_identity.is_object() || r.provider_identity.to_string().len() > 8192 {
        return Err(fail("Invalid provider identity"));
    }
    let excluded: Option<i64> =
        sqlx::query_scalar("SELECT excluded FROM history_documents WHERE source_id=?")
            .bind(&r.source_id)
            .fetch_optional(&mut *tx)
            .await?;
    if excluded == Some(1) {
        return Err(fail("Corrected source cannot be silently restored"));
    }
    let stale: Option<String> =
        sqlx::query_scalar("SELECT state FROM history_semantics WHERE source_id=?")
            .bind(&r.source_id)
            .fetch_optional(&mut *tx)
            .await?;
    if stale.as_ref().is_some_and(|s| s != "CURRENT") {
        return Err(fail(
            "Stale interpretation needs explicit correction, not silent resurrection",
        ));
    }
    sqlx::query("INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES(?,?,?,'CURRENT') ON CONFLICT(source_id) DO UPDATE SET wire=excluded.wire,provider_identity=excluded.provider_identity,state='CURRENT',revision=history_semantics.revision+1")
      .bind(&r.source_id).bind(r.wire.to_string()).bind(r.provider_identity.to_string()).execute(&mut *tx).await?;
    index_one(&mut tx, &r.source_id).await?;
    tx.commit().await?;
    Ok(())
}

async fn index_one(tx: &mut Transaction<'_, Sqlite>, id: &str) -> Result<(), PersistenceError> {
    let raw: Option<String> = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    let Some(raw) = raw else {
        return Ok(());
    };
    let wire: Option<String> = sqlx::query_scalar(
        "SELECT wire FROM history_semantics WHERE source_id=? AND state='CURRENT'",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    let wire: Value = wire
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    let mut all = terms(&raw);
    let mut features = BTreeSet::new();
    for t in topics(&raw) {
        features.insert(("TOPIC".to_string(), t));
    }
    for i in wire["items"].as_array().into_iter().flatten() {
        let item_terms = terms(i["meaning"].as_str().unwrap_or(""));
        all.extend(item_terms.clone());
        let kind = format!(
            "{}:{}:{}",
            i["perspective"].as_str().unwrap_or(""),
            i["modality"].as_str().unwrap_or(""),
            i["kind"].as_str().unwrap_or("")
        );
        for t in item_terms {
            features.insert((kind.clone(), t));
        }
        for t in topics(i["meaning"].as_str().unwrap_or("")) {
            features.insert(("TOPIC".into(), t));
        }
    }
    if let Some(c) = choice(&wire) {
        features.insert(("DECISION_POLARITY".into(), c.into()));
    }
    sqlx::query("INSERT INTO history_documents(source_id,body) VALUES(?,?) ON CONFLICT(source_id) DO UPDATE SET body=excluded.body")
      .bind(id).bind(all.into_iter().collect::<Vec<_>>().join(" ")).execute(&mut **tx).await?;
    sqlx::query("DELETE FROM history_features WHERE source_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    for (kind, term) in features {
        sqlx::query("INSERT INTO history_features VALUES(?,?,?)")
            .bind(id)
            .bind(kind)
            .bind(term)
            .execute(&mut **tx)
            .await?;
    }
    sqlx::query("DELETE FROM history_index_queue WHERE source_id=?")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn pump(db: &SharedSqlitePool) -> Result<i64, PersistenceError> {
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    import_legacy(&mut tx).await?;
    let ids: Vec<String> =
        sqlx::query_scalar("SELECT source_id FROM history_index_queue ORDER BY source_id LIMIT ?")
            .bind(BATCH)
            .fetch_all(&mut *tx)
            .await?;
    for id in ids {
        index_one(&mut tx, &id).await?;
    }
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM history_index_queue")
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(n)
}

// One-time import of already durable, native-validated Task024/025 proposals.
// This is an index migration, not new inference or reclassification of old data.
async fn import_legacy(tx: &mut Transaction<'_, Sqlite>) -> Result<(), PersistenceError> {
    let done: Option<String> =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='history_cr_imported'")
            .fetch_optional(&mut **tx)
            .await?;
    if done.is_some() {
        return Ok(());
    }
    if let Some(doc) = crate::candidate_review::snapshot(tx).await? {
        let graph = serde_json::to_value(doc).map_err(|_| fail("Graph serialization"))?;
        sync_current_graph(tx, &graph).await?;
        reconcile_graph(tx, &graph).await?;
    }
    sqlx::query("INSERT INTO app_metadata(key,value) VALUES('history_cr_imported','1')")
        .execute(&mut **tx)
        .await?;
    Ok(())
}
async fn sync_current_graph(
    tx: &mut Transaction<'_, Sqlite>,
    graph: &Value,
) -> Result<(), PersistenceError> {
    let nodes = graph["nodes"]
        .as_array()
        .ok_or_else(|| fail("Invalid graph"))?;
    let raw_roots = nodes
        .iter()
        .filter(|r| r["kind"] == "RAW_SOURCE" && r["validity"] == "CURRENT")
        .filter_map(|r| {
            r.pointer("/payload/raw/id")
                .and_then(Value::as_str)
                .map(|id| (id, r))
        })
        .collect::<BTreeMap<_, _>>();
    for n in nodes
        .iter()
        .filter(|n| n["kind"] == "SEMANTIC_PROPOSAL" && n["validity"] == "CURRENT")
    {
        let p = &n["payload"];
        let Some(id) = p["sourceId"].as_str() else {
            continue;
        };
        let root = raw_roots.get(id);
        let Some(root) = root else {
            continue;
        };
        let raw: Option<String> = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
        let Some(raw) = raw else {
            continue;
        };
        validate_wire(&p["wire"], id, &raw)?;
        if crate::semantic_safety::stance_conflict(&raw, &p["wire"]) {
            return Err(fail("SAFETY_SOURCE_STANCE_CONFLICT"));
        }
        let mut metadata = root["payload"].clone();
        metadata.as_object_mut().unwrap().remove("raw");
        let affected=sqlx::query("INSERT OR IGNORE INTO history_semantics(source_id,wire,provider_identity,source_metadata,state) VALUES(?,?,?,?,'CURRENT')")
          .bind(id).bind(p["wire"].to_string()).bind(p["providerIdentity"].to_string()).bind(metadata.to_string()).execute(&mut **tx).await?.rows_affected();
        // A native-validated comparison may establish previously unknown source
        // provenance. Retain that receipt; never infer it from retrieval scores.
        sqlx::query("UPDATE history_semantics SET source_metadata=? WHERE source_id=? AND state='CURRENT' AND json_extract(source_metadata,'$.origin')='UNKNOWN_ORIGIN'")
            .bind(metadata.to_string()).bind(id).execute(&mut **tx).await?;
        if affected > 0 {
            sqlx::query("INSERT OR IGNORE INTO history_index_queue VALUES(?)")
                .bind(id)
                .execute(&mut **tx)
                .await?;
        }
    }
    Ok(())
}

/// Called inside CR transactions. Only RAW/SEMANTIC invalidity matters; a rejected
/// Candidate is not history, and rejecting it does not destroy the user's raw event.
pub(crate) async fn reconcile_graph(
    tx: &mut Transaction<'_, Sqlite>,
    graph: &Value,
) -> Result<(), PersistenceError> {
    let exists: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_documents'")
            .fetch_one(&mut **tx)
            .await?;
    if exists == 0 {
        return Ok(());
    } // Old isolated Task025/026 fixtures.
    sync_current_graph(tx, graph).await?;
    let nodes = graph["nodes"]
        .as_array()
        .ok_or_else(|| fail("Invalid provenance graph"))?;
    for n in nodes.iter().filter(|n| n["validity"] != "CURRENT") {
        let id = if n["kind"] == "RAW_SOURCE" {
            n.pointer("/payload/raw/id").and_then(Value::as_str)
        } else if n["kind"] == "SEMANTIC_PROPOSAL" {
            n.pointer("/payload/sourceId").and_then(Value::as_str)
        } else {
            None
        };
        if let Some(id) = id {
            sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id=?")
                .bind(id)
                .execute(&mut **tx)
                .await?;
            if n["kind"] == "RAW_SOURCE" {
                // A disputed raw fact remains preserved, but is quarantined from normal retrieval.
                sqlx::query("INSERT INTO history_documents(source_id,body,excluded) SELECT id,'',1 FROM raw_user_turns WHERE id=? ON CONFLICT(source_id) DO UPDATE SET excluded=1,body=''").bind(id).execute(&mut **tx).await?;
                sqlx::query("DELETE FROM history_features WHERE source_id=?")
                    .bind(id)
                    .execute(&mut **tx)
                    .await?;
                sqlx::query("DELETE FROM history_index_queue WHERE source_id=?")
                    .bind(id)
                    .execute(&mut **tx)
                    .await?;
            } else {
                index_one(tx, id).await?;
            }
        }
    }
    Ok(())
}

/// Export canonical proposals and validity only. FTS/feature postings are derived,
/// sensitive user data in SQLite backups, rebuilt from raw+semantic records on import.
pub(crate) async fn export(
    tx: &mut Transaction<'_, Sqlite>,
) -> Result<Option<Value>, PersistenceError> {
    let exists: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_semantics'")
            .fetch_one(&mut **tx)
            .await?;
    if exists == 0 {
        let schema: Option<String> =
            sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
                .fetch_optional(&mut **tx)
                .await?;
        return if matches!(schema.as_deref(), Some("10" | "11" | "12" | "13" | "14" | "15")) {
            Err(fail("Missing history schema"))
        } else {
            Ok(None)
        };
    }
    let rows=sqlx::query("SELECT s.*,coalesce(d.excluded,0) AS excluded FROM history_semantics s LEFT JOIN history_documents d ON s.source_id=d.source_id ORDER BY s.source_id").fetch_all(&mut **tx).await?;
    let mut out = vec![];
    for r in rows {
        out.push(json!({"sourceId":r.get::<String,_>("source_id"),"wire":serde_json::from_str::<Value>(&r.get::<String,_>("wire")).map_err(|_|fail("Corrupt semantic record"))?,"providerIdentity":serde_json::from_str::<Value>(&r.get::<String,_>("provider_identity")).map_err(|_|fail("Corrupt identity"))?,"sourceMetadata":serde_json::from_str::<Value>(&r.get::<String,_>("source_metadata")).map_err(|_|fail("Corrupt source metadata"))?,"state":r.get::<String,_>("state"),"revision":r.get::<i64,_>("revision"),"excluded":r.get::<i64,_>("excluded")==1,"authority":"UNCONFIRMED"}));
    }
    let excluded: Vec<String> = sqlx::query_scalar(
        "SELECT source_id FROM history_documents WHERE excluded=1 ORDER BY source_id",
    )
    .fetch_all(&mut **tx)
    .await?;
    let corrections:Vec<(String,Option<String>,String)>=sqlx::query_as("SELECT target_id,correction_source_id,target_kind FROM history_corrections ORDER BY target_id,correction_source_id").fetch_all(&mut **tx).await?;
    Ok(Some(
        json!({"format":"LOCAL-HISTORY-v1","proposals":out,"corrections":corrections,"excludedSources":excluded,"indexRebuildRequiredOnImport":true}),
    ))
}
/// Remove tombstoned token segments from the *live logical database*, including
/// future SQLite backups. Rebuild from remaining token documents, not deleted raw
/// text. Deletion is less frequent than intake; this is intentionally O(index).
pub(crate) async fn compact_deleted_index(
    tx: &mut Transaction<'_, Sqlite>,
) -> Result<(), PersistenceError> {
    let exists: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_fts'")
            .fetch_one(&mut **tx)
            .await?;
    if exists > 0 {
        sqlx::query("INSERT INTO history_fts(history_fts) VALUES('rebuild')")
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub(crate) async fn history(tx: &mut Transaction<'_, Sqlite>, id: &str) -> Result<History, PersistenceError> {
    let (text, ms): (String, i64) =
        sqlx::query_as("SELECT text,submitted_at_ms FROM raw_user_turns WHERE id=?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    let sem:Option<(String,String,i64,String)>=sqlx::query_as("SELECT wire,provider_identity,revision,source_metadata FROM history_semantics WHERE source_id=? AND state='CURRENT'").bind(id).fetch_optional(&mut **tx).await?;
    let revision = sem.as_ref().map(|r| r.2);
    let mut source = json!({"origin":"UNKNOWN_ORIGIN"});
    let semantic = if let Some((w, p, _, m)) = sem {
        source = serde_json::from_str(&m).map_err(|_| fail("Corrupt source metadata"))?;
        let w: Value = serde_json::from_str(&w).map_err(|_| fail("Corrupt wire"))?;
        validate_wire(&w, id, &text)?;
        Some(
            json!({"sourceId":id,"wire":w,"providerIdentity":serde_json::from_str::<Value>(&p).map_err(|_|fail("Corrupt provider identity"))?,"authority":"UNCONFIRMED"}),
        )
    } else {
        None
    };
    let correction_target:Option<String>=sqlx::query_scalar("SELECT target_id FROM history_corrections WHERE correction_source_id=? ORDER BY target_id LIMIT 1").bind(id).fetch_optional(&mut **tx).await?;
    if let Some(target) = correction_target {
        source = json!({"origin":"USER_CORRECTED_INTERPRETATION","elicitedBy":{"sourceId":target,"questionOrProposalId":"USER_HISTORY_CORRECTION","neutral":false}});
    }
    source["raw"] = json!({"id":id,"text":text,"submittedAtMs":ms});
    let has_beta:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_clarification_answers'").fetch_one(&mut **tx).await?;
    if has_beta>0 {let answer:Option<(Option<String>,String)>=sqlx::query_as("SELECT parent_source_id,run_id FROM beta_clarification_answers WHERE source_id=?").bind(id).fetch_optional(&mut **tx).await?;if let Some((parent,run))=answer {source["origin"]=json!("USER_CLARIFICATION");source["elicitedBy"]=json!({"sourceId":parent,"questionOrProposalId":run,"neutral":true});source.as_object_mut().unwrap().remove("episodeId");}}
    if has_beta>0 && source["origin"]=="UNKNOWN_ORIGIN" {let meta:Option<(String,Option<String>)>=sqlx::query_as("SELECT origin,episode_id FROM beta_source_provenance WHERE source_id=?").bind(id).fetch_optional(&mut **tx).await?;if let Some((origin,episode))=meta {source["origin"]=json!(origin);if let Some(episode)=episode {source["episodeId"]=json!(episode);}}}
    Ok(History {
        source,
        semantic,
        semantic_revision: revision,
        rank: 0,
        retrieval_score: 0.0,
        signals: vec![],
        lane: "SIMILARITY_OPPORTUNITY",
    })
}

pub(crate) async fn check_source_origin(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
    origin: &str,
) -> Result<(), PersistenceError> {
    let exists: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_corrections'")
            .fetch_one(&mut **tx)
            .await?;
    if exists == 0 {
        return Ok(());
    }
    if origin=="USER_VOLUNTEERED" && calibration_source(tx,id).await? {return Err(fail("Calibration answers are elicited, not independent volunteered episodes"));}
    let corrected: i64 =
        sqlx::query_scalar("SELECT count(*) FROM history_corrections WHERE correction_source_id=?")
            .bind(id)
            .fetch_one(&mut **tx)
            .await?;
    if corrected > 0 && origin != "USER_CORRECTED_INTERPRETATION" {
        return Err(fail(
            "Correction source cannot be promoted to volunteered independent evidence",
        ));
    }
    let has_beta:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_clarification_answers'").fetch_one(&mut **tx).await?;
    if has_beta>0 {let answer:i64=sqlx::query_scalar("SELECT count(*) FROM beta_clarification_answers WHERE source_id=?").bind(id).fetch_one(&mut **tx).await?;if answer>0 && origin!="USER_CLARIFICATION" {return Err(fail("Answer is not independent volunteered evidence"));}}
    Ok(())
}
/// Current-turn freshness for Task020's existing loadSources seam. Indexed PK
/// lookup replaces whole-history loading; no retrieval permission is implied.
pub(crate) async fn load_source(
    db: &SharedSqlitePool,
    id: &str,
) -> Result<Option<Value>, PersistenceError> {
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin().await?;
    single_owner(&mut tx).await?;
    let row:Option<(String,i64)>=sqlx::query_as("SELECT r.text,r.submitted_at_ms FROM raw_user_turns r LEFT JOIN history_documents d ON d.source_id=r.id LEFT JOIN history_semantics s ON s.source_id=r.id WHERE r.id=? AND coalesce(d.excluded,0)=0 AND (s.state IS NULL OR s.state='CURRENT')").bind(id).fetch_optional(&mut *tx).await?;
    tx.commit().await?;
    Ok(row.map(|(text, ms)| json!({"id":id,"text":text,"submittedAtMs":ms})))
}

pub(crate) async fn retrieve(
    db: &SharedSqlitePool,
    r: Request,
) -> Result<ResultSet, PersistenceError> {
    let started = Instant::now();
    if r.excluded_sources.len() > 64
        || r.excluded_topics.len() > 16
        || r.explicit_reference
            .as_ref()
            .is_some_and(|s| s.len() > 2048)
        || r.from_ms.zip(r.to_ms).is_some_and(|(f, t)| f > t)
    {
        return Err(fail("Invalid retrieval scope"));
    }
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    single_owner(&mut tx).await?;
    if r.history_allowed {
        import_legacy(&mut tx).await?;
    }
    let current = history(&mut tx, &r.current_experience_id).await?;
    let raw = current.source["raw"]["text"].as_str().unwrap();
    let restriction_parts = restriction_parts(raw);
    let restricted_topics = restriction_parts
        .iter()
        .flat_map(|p| topics(p))
        .collect::<BTreeSet<_>>();
    let scoped_negative = !restricted_topics.is_empty();
    let blocked = !r.history_allowed
        || restriction_parts.iter().any(|p| topics(p).is_empty())
        || analysis_stopped(raw)
        || current
            .semantic
            .as_ref()
            .is_some_and(|s| s["wire"]["recommendedInteractionAction"] != "NO_QUESTION");
    if blocked {
        return Ok(ResultSet {
            status: "HISTORY_NOT_ALLOWED",
            index_state: "NOT_QUERIED",
            pending: 0,
            current: None,
            results: vec![],
            trace: json!({"retention":"SESSION_ONLY","queryPath":"RESTRICTION_GATE"}),
        });
    }
    let excluded: Option<i64> =
        sqlx::query_scalar("SELECT excluded FROM history_documents WHERE source_id=?")
            .bind(&r.current_experience_id)
            .fetch_optional(&mut *tx)
            .await?;
    if excluded == Some(1) {
        return Err(fail("Current source is corrected"));
    }
    let queued: Vec<String> =
        sqlx::query_scalar("SELECT source_id FROM history_index_queue ORDER BY source_id LIMIT ?")
            .bind(BATCH)
            .fetch_all(&mut *tx)
            .await?;
    for id in queued {
        index_one(&mut tx, &id).await?;
    }
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM history_index_queue")
        .fetch_one(&mut *tx)
        .await?;
    let mut ts = terms(raw);
    if let Some(s) = current.semantic.as_ref() {
        for i in s["wire"]["items"].as_array().into_iter().flatten() {
            ts.extend(terms(i["meaning"].as_str().unwrap_or("")));
        }
    }
    // Explicit text must literally be part of this current source, not caller-invented intent.
    let mut reference = r
        .explicit_reference
        .filter(|s| !s.trim().is_empty() && raw.contains(s));
    if let Some(feedback_id)=&r.selection_feedback_id {
        let selected:Option<String>=sqlx::query_scalar("SELECT f.selected_source_id FROM beta_feedback f JOIN beta_runs b ON f.run_id=b.id WHERE f.id=? AND f.category='RETRIEVAL_MISS' AND f.status<>'SOURCE_DELETED' AND b.source_id=? AND f.selected_source_id IS NOT NULL").bind(feedback_id).bind(&r.current_experience_id).fetch_optional(&mut *tx).await?;
        reference=Some(selected.ok_or_else(||fail("User-selected history must have durable feedback provenance"))?);
    }
    let explicit = reference.is_some()
        || ["以前", "去年", "上次", "previous", "last year", "before"]
            .iter()
            .any(|s| raw.to_lowercase().contains(s));
    let query = ts
        .iter()
        .take(32)
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" OR ");
    let mut candidates = BTreeMap::<String, BTreeSet<String>>::new();
    let mut denied = r.excluded_sources.into_iter().collect::<BTreeSet<_>>();
    denied.insert(r.current_experience_id.clone());
    let has_beta:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_disputed_relations'").fetch_one(&mut *tx).await?;
    if has_beta>0 {let disputed:Vec<String>=sqlx::query_scalar("SELECT historical_source_id FROM beta_disputed_relations WHERE current_source_id=?").bind(&r.current_experience_id).fetch_all(&mut *tx).await?;denied.extend(disputed);}
    let mut scope_terms = r
        .excluded_topics
        .iter()
        .flat_map(|s| {
            let mut t = topics(s);
            t.extend(terms(s));
            t
        })
        .collect::<BTreeSet<_>>();
    if scoped_negative {
        // Restriction segment only; topic mentions elsewhere do not narrow a global stop.
        scope_terms.extend(restricted_topics);
    }
    for t in &scope_terms {
        // Topic restrictions applied before any historical raw payload is materialized.
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT source_id FROM history_features WHERE kind='TOPIC' AND term=?",
        )
        .bind(t)
        .fetch_all(&mut *tx)
        .await?;
        denied.extend(ids);
        let q = format!("\"{}\"", t.replace('"', "\"\""));
        let ids:Vec<String>=sqlx::query_scalar("SELECT d.source_id FROM history_fts f JOIN history_documents d ON d.rowid=f.rowid WHERE history_fts MATCH ?").bind(q).fetch_all(&mut *tx).await?;
        denied.extend(ids);
    }
    let denied_json = serde_json::to_string(&denied).map_err(|_| fail("Scope serialization"))?;
    if let Some(reference) = reference.as_ref() {
        let ids:Vec<String>=sqlx::query_scalar("SELECT r.id FROM raw_user_turns r JOIN history_documents d ON r.id=d.source_id LEFT JOIN history_semantics s ON s.source_id=r.id WHERE r.id=? AND d.excluded=0 AND (s.state IS NULL OR s.state='CURRENT') AND (? IS NULL OR r.submitted_at_ms>=?) AND (? IS NULL OR r.submitted_at_ms<=?)").bind(reference).bind(r.from_ms).bind(r.from_ms).bind(r.to_ms).bind(r.to_ms).fetch_all(&mut *tx).await?;
        for id in ids {
            if !denied.contains(&id) {
                candidates
                    .entry(id)
                    .or_default()
                    .insert("EXPLICIT_SOURCE_REFERENCE".into());
            }
        }
    }
    if !query.is_empty() {
        let rows:Vec<String>=sqlx::query_scalar("SELECT d.source_id FROM history_fts f JOIN history_documents d ON d.rowid=f.rowid JOIN raw_user_turns r ON r.id=d.source_id LEFT JOIN history_semantics s ON s.source_id=r.id WHERE history_fts MATCH ? AND d.excluded=0 AND (s.state IS NULL OR s.state='CURRENT') AND d.source_id NOT IN (SELECT value FROM json_each(?)) AND (? IS NULL OR r.submitted_at_ms>=?) AND (? IS NULL OR r.submitted_at_ms<=?) ORDER BY bm25(history_fts),d.source_id LIMIT ?")
          .bind(&query).bind(&denied_json).bind(r.from_ms).bind(r.from_ms).bind(r.to_ms).bind(r.to_ms).bind(POOL_LIMIT).fetch_all(&mut *tx).await?;
        for id in rows {
            if !denied.contains(&id) {
                candidates
                    .entry(id)
                    .or_default()
                    .insert("LEXICAL_OVERLAP".into());
            }
        }
    }
    let features: Vec<(String, String)> = sqlx::query_as(
        "SELECT kind,term FROM history_features WHERE source_id=? ORDER BY kind,term LIMIT 64",
    )
    .bind(&r.current_experience_id)
    .fetch_all(&mut *tx)
    .await?;
    for (kind, term) in features.iter().filter(|(k, _)| k != "DECISION_POLARITY") {
        let rows:Vec<String>=sqlx::query_scalar("SELECT h.source_id FROM history_features h JOIN history_documents d ON h.source_id=d.source_id JOIN raw_user_turns r ON r.id=h.source_id LEFT JOIN history_semantics s ON s.source_id=r.id WHERE h.kind=? AND h.term=? AND d.excluded=0 AND (s.state IS NULL OR s.state='CURRENT') AND h.source_id NOT IN (SELECT value FROM json_each(?)) AND (? IS NULL OR r.submitted_at_ms>=?) AND (? IS NULL OR r.submitted_at_ms<=?) ORDER BY h.source_id LIMIT ?")
          .bind(kind).bind(term).bind(&denied_json).bind(r.from_ms).bind(r.from_ms).bind(r.to_ms).bind(r.to_ms).bind(POOL_LIMIT).fetch_all(&mut *tx).await?;
        for id in rows {
            if !denied.contains(&id) {
                candidates
                    .entry(id)
                    .or_default()
                    .insert(if kind == "TOPIC" {
                        format!("SHARED_TOPIC:{term}")
                    } else {
                        format!("STRUCTURED_OVERLAP:{kind}:{term}")
                    });
            }
        }
    }
    let polarity = current.semantic.as_ref().and_then(|s| choice(&s["wire"]));
    if let Some(p) = polarity {
        // Reserve contrast opportunities in candidate generation, so the lexical lane
        // cannot crowd them out. Similar topic plus different *explicit* choice only.
        for (_, t) in features.iter().filter(|(k, _)| k == "TOPIC") {
            let rows:Vec<String>=sqlx::query_scalar("SELECT a.source_id FROM history_features a JOIN history_features b ON a.source_id=b.source_id JOIN history_documents d ON a.source_id=d.source_id JOIN raw_user_turns r ON r.id=a.source_id JOIN history_semantics s ON s.source_id=r.id WHERE a.kind='TOPIC' AND a.term=? AND b.kind='DECISION_POLARITY' AND b.term<>? AND d.excluded=0 AND s.state='CURRENT' AND a.source_id NOT IN (SELECT value FROM json_each(?)) AND (? IS NULL OR r.submitted_at_ms>=?) AND (? IS NULL OR r.submitted_at_ms<=?) ORDER BY a.source_id LIMIT 32")
              .bind(t).bind(p).bind(&denied_json).bind(r.from_ms).bind(r.from_ms).bind(r.to_ms).bind(r.to_ms).fetch_all(&mut *tx).await?;
            for id in rows {
                if !denied.contains(&id) {
                    let signals = candidates.entry(id).or_default();
                    signals.insert(format!("SHARED_TOPIC:{t}"));
                    signals.insert("DIFFERENT_EXPLICIT_DECISION".into());
                }
            }
        }
    }
    // Bound materialization/analysis regardless of historical database size.
    let mut ranked = candidates
        .into_iter()
        .map(|(id, s)| {
            let pre = s
                .iter()
                .map(|s| {
                    if s == "EXPLICIT_SOURCE_REFERENCE" {
                        16.0
                    } else if s.starts_with("STRUCTURED") {
                        3.0
                    } else if s.starts_with("SHARED_TOPIC") {
                        2.0
                    } else {
                        1.0
                    }
                })
                .sum::<f64>();
            (id, s, pre)
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    let contrast = ranked
        .iter()
        .filter(|(_, s, _)| s.contains("DIFFERENT_EXPLICIT_DECISION"))
        .take(16)
        .cloned()
        .collect::<Vec<_>>();
    ranked.truncate(POOL_LIMIT as usize);
    for row in contrast {
        if !ranked.iter().any(|x| x.0 == row.0) {
            ranked.push(row);
        }
    }
    let candidate_count = ranked.len();
    let mut out = vec![];
    for (id, signals, pre) in ranked {
        let mut h = history(&mut tx, &id).await?;
        let ht = terms(h.source["raw"]["text"].as_str().unwrap());
        let overlap = ts.intersection(&ht).count() as f64;
        h.retrieval_score = pre + overlap.min(12.0);
        h.signals = signals.into_iter().collect();
        h.signals.extend(
            ts.intersection(&ht)
                .take(12)
                .map(|t| format!("LEXICAL_TOKEN:{t}")),
        );
        if h.signals.iter().any(|s| s == "DIFFERENT_EXPLICIT_DECISION") {
            h.lane = "CONTRAST_OPPORTUNITY";
        }
        if explicit {
            h.signals.push("EXPLICIT_HISTORICAL_INTENT".into());
            // Capture year is a weak heuristic and explicitly not reported event time.
            let ms = h.source["raw"]["submittedAtMs"].as_i64().unwrap_or(0);
            let now_ms = current.source["raw"]["submittedAtMs"].as_i64().unwrap_or(0);
            if (raw.contains("去年") || raw.to_lowercase().contains("last year"))
                && now_ms - ms > 180 * 86400000
                && now_ms - ms < 550 * 86400000
            {
                h.retrieval_score += 2.0;
                h.signals
                    .push("PREVIOUS_YEAR_CAPTURE_WINDOW_NOT_EVENT_DATE".into());
            }
            if reference.as_ref().is_some_and(|s| s.contains(&id)) {
                h.retrieval_score += 8.0;
                h.signals.push("EXPLICIT_SOURCE_REFERENCE".into());
            }
        }
        // No recency-only candidates or psychological similarity probabilities.
        out.push(h);
    }
    out.sort_by(|a, b| {
        b.retrieval_score.total_cmp(&a.retrieval_score).then(
            a.source["raw"]["id"]
                .as_str()
                .cmp(&b.source["raw"]["id"].as_str()),
        )
    });
    let k = r.top_k.unwrap_or(6).clamp(1, 12);
    let reserved = out
        .iter()
        .filter(|h| h.lane == "CONTRAST_OPPORTUNITY")
        .take(k.min(2))
        .cloned()
        .collect::<Vec<_>>();
    out.truncate(k);
    for h in reserved {
        if !out
            .iter()
            .any(|a| a.source["raw"]["id"] == h.source["raw"]["id"])
        {
            out.pop();
            out.push(h);
        }
    }
    out.sort_by(|a, b| b.retrieval_score.total_cmp(&a.retrieval_score));
    for (n, h) in out.iter_mut().enumerate() {
        h.rank = n + 1;
    }
    let status = if pending > 0 {
        "INDEX_BUILDING"
    } else if out.is_empty() {
        "NO_RELEVANT_HISTORY"
    } else {
        "POTENTIALLY_RELEVANT_HISTORY"
    };
    tx.commit().await?;
    Ok(ResultSet {
        status,
        index_state: if pending > 0 { "BUILDING" } else { "READY" },
        pending,
        current: Some(current),
        results: out,
        trace: json!({"retention":"SESSION_ONLY","queryPath":"FTS5_OR + STRUCTURED_POSTINGS + CONTRAST_LANE","queryTermCount":ts.len().min(32),"materializedCandidates":candidate_count,"maxCandidateMaterialization":112,"elapsedMs":started.elapsed().as_secs_f64()*1000.0,"evidenceRole":"UNASSESSED","selfModelUsed":false}),
    })
}

#[tauri::command]
pub(crate) async fn record_history_semantic(
    database: State<'_, SharedSqlitePool>,
    request: SemanticRecord,
) -> Result<(), String> {
    record(&database, request)
        .await
        .map_err(|_| "historySemanticUnavailable".into())
}
#[tauri::command]
pub(crate) async fn retrieve_local_history(
    database: State<'_, SharedSqlitePool>,
    request: Request,
) -> Result<ResultSet, String> {
    retrieve(&database, request)
        .await
        .map_err(|_| "historyRetrievalUnavailable".into())
}
#[tauri::command]
pub(crate) async fn advance_history_index(
    database: State<'_, SharedSqlitePool>,
) -> Result<i64, String> {
    pump(&database)
        .await
        .map_err(|_| "historyIndexUnavailable".into())
}
#[tauri::command]
pub(crate) async fn correct_history_interpretation(
    database: State<'_, SharedSqlitePool>,
    request: CorrectionRequest,
) -> Result<(), String> {
    correct(&database, request)
        .await
        .map_err(|_| "historyCorrectionUnavailable".into())
}
#[tauri::command]
pub(crate) async fn load_connect_source(
    database: State<'_, SharedSqlitePool>,
    source_id: String,
) -> Result<Option<Value>, String> {
    load_source(&database, &source_id)
        .await
        .map_err(|_| "sourceUnavailable".into())
}

#[cfg(test)]
#[path = "historical_retrieval_tests.rs"]
mod tests;

// Read-only visual projection of already validated, current local semantics.
// This does not invoke a model, index new sources, or create evidence.
pub(crate) async fn living_materials(database: &SharedSqlitePool) -> Result<Vec<Value>, PersistenceError> {
    let mut connection = database.acquire_verified_connection().await?;
    let has_reviews: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='interpretation_reviews'").fetch_one(&mut **connection.connection()).await?;
    // A challenged extraction is excluded from reasoning, but its other display
    // nodes remain inspectable and are visibly marked for review by the client.
    let rows = sqlx::query(if has_reviews>0 {"SELECT r.id,r.text,r.submitted_at_ms,s.wire,s.state FROM history_semantics s JOIN raw_user_turns r ON r.id=s.source_id LEFT JOIN history_documents d ON d.source_id=r.id WHERE (s.state='CURRENT' OR EXISTS(SELECT 1 FROM interpretation_reviews v WHERE v.source_id=r.id)) AND coalesce(d.excluded,0)=0 AND NOT EXISTS(SELECT 1 FROM history_corrections c WHERE c.target_id=r.id) ORDER BY r.submitted_at_ms DESC,r.id"} else {"SELECT r.id,r.text,r.submitted_at_ms,s.wire,s.state FROM history_semantics s JOIN raw_user_turns r ON r.id=s.source_id LEFT JOIN history_documents d ON d.source_id=r.id WHERE s.state='CURRENT' AND coalesce(d.excluded,0)=0 AND NOT EXISTS(SELECT 1 FROM history_corrections c WHERE c.target_id=r.id) ORDER BY r.submitted_at_ms DESC,r.id"})
        .fetch_all(&mut **connection.connection()).await?;
    Ok(rows.into_iter().filter_map(|row| {
        let wire: Value = serde_json::from_str(row.get::<&str,_>("wire")).ok()?;
        Some(json!({"source":{"id":row.get::<String,_>("id"),"text":row.get::<String,_>("text"),"submittedAtMs":row.get::<i64,_>("submitted_at_ms")},"wire":wire,"state":row.get::<String, _>("state")}))
    }).collect())
}
#[tauri::command]
pub(crate) async fn load_living_materials(database: State<'_,SharedSqlitePool>) -> Result<Vec<Value>,String> {
    living_materials(database.inner()).await.map_err(|_|"materialsUnavailable".into())
}

// Task043: explicit user review reads existing source semantics, without pumping the index.
pub(crate) async fn calibration_source(tx: &mut Transaction<'_, Sqlite>, id: &str) -> Result<bool,PersistenceError> {
    for table in ["story_calibration_versions","onboarding_context_versions"] {
        let exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?").bind(table).fetch_one(&mut **tx).await?;
        if exists>0 {
            let count:i64=sqlx::query_scalar(&format!("SELECT count(*) FROM {table} WHERE source_id=?")).bind(id).fetch_one(&mut **tx).await?;
            if count>0 {return Ok(true);}
        }
    }
    Ok(false)
}
/// Resolve one selected native source and its version in the same read snapshot.
pub(crate) async fn perspective_record(db: &SharedSqlitePool, id: &str) -> Result<Option<(Value, Value)>, PersistenceError> {
    let mut connection = db.acquire_verified_connection().await?;
    let mut tx = connection.connection().begin().await?;
    let source = perspective_record_in(&mut tx, id).await?;
    tx.rollback().await?;
    Ok(source)
}

pub(crate) async fn perspective_record_in(tx: &mut Transaction<'_, Sqlite>, id: &str) -> Result<Option<(Value, Value)>, PersistenceError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM raw_user_turns r JOIN history_semantics s ON s.source_id=r.id WHERE r.id=? AND s.state='CURRENT')")
        .bind(id).fetch_one(&mut **tx).await?;
    if !exists || calibration_source(tx, id).await? { return Ok(None) }
    single_owner(tx).await?;
    let binding = match crate::semantic_evidence::reflection_binding(tx, id).await {
        Ok(binding) => binding,
        Err(PersistenceError::NotReady(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    let record = serde_json::to_value(history(tx, id).await?).map_err(|_| fail("Reflection source encoding"))?;
    Ok(Some((record, binding)))
}

pub(crate) async fn review_materials(db:&SharedSqlitePool,page:u32)->Result<Value,PersistenceError> {
    if page>10000 {return Err(fail("Review page out of bounds"));}
    let mut connection=db.acquire_verified_connection().await?;
    let mut tx=(**connection.connection()).begin().await?;
    let raw:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns").fetch_one(&mut *tx).await?;
    let owners:i64=sqlx::query_scalar("SELECT count(*) FROM self_subjects").fetch_one(&mut *tx).await?;
    // Capture creates the first owner lazily. An untouched store has no review material.
    if raw == 0 && owners == 0 {
        tx.commit().await?;
        return Ok(json!({"materials":[],"page":page,"hasMore":false,"coverage":{"raw":0,"current":0,"stale":0,"withoutSemantics":0},"automaticInference":false}));
    }
    single_owner(&mut tx).await?;
    let current:i64=sqlx::query_scalar("SELECT count(*) FROM history_semantics WHERE state='CURRENT'").fetch_one(&mut *tx).await?;
    let any:i64=sqlx::query_scalar("SELECT count(*) FROM history_semantics").fetch_one(&mut *tx).await?;
    let ids:Vec<String>=sqlx::query_scalar("SELECT r.id FROM raw_user_turns r JOIN history_semantics s ON s.source_id=r.id LEFT JOIN history_documents d ON d.source_id=r.id WHERE s.state='CURRENT' AND coalesce(d.excluded,0)=0 AND NOT EXISTS(SELECT 1 FROM history_corrections c WHERE c.target_id=r.id) ORDER BY r.submitted_at_ms DESC,r.id LIMIT 81 OFFSET ?").bind(i64::from(page)*80).fetch_all(&mut *tx).await?;
    let has_more=ids.len()>80;let mut materials=vec![];
    for id in ids.into_iter().take(80) {
        let h=history(&mut tx,&id).await?;
        let j=serde_json::to_value(h).map_err(|_|fail("Review source encoding"))?;
        if j["semantic"]["wire"]["recommendedInteractionAction"]=="STOP_OR_LIMIT" {continue;}
        materials.push(json!({"record":j,"provenanceLocked":calibration_source(&mut tx,&id).await?}));
    }
    tx.commit().await?;
    Ok(json!({"materials":materials,"page":page,"hasMore":has_more,"coverage":{"raw":raw,"current":current,"stale":any-current,"withoutSemantics":raw-any},"automaticInference":false}))
}
#[tauri::command]
pub(crate) async fn load_model_review_materials(database:State<'_,SharedSqlitePool>,page:u32)->Result<Value,String> {
    review_materials(database.inner(),page).await.map_err(|_|"modelReviewMaterialsUnavailable".into())
}

fn restriction_parts(raw:&str)->Vec<&str> {
    raw
        .split(['。', '.', ',', '，', ';', '；'])
        .filter(|p| {
            [
                "别翻",
                "不要翻",
                "不要看过去",
                "don't retrieve",
                "don't look back",
                "do not look back",
            ]
            .iter()
            .any(|s| p.to_lowercase().contains(s))
        })
        .collect::<Vec<_>>()

}

fn analysis_stopped(raw:&str)->bool {
    ["只记录","不分析","别问了","record only","do not analyze"].iter().any(|s|raw.to_lowercase().contains(s))
}
/// Discovery does not attempt to relax a topic-scoped historical restriction.
pub(crate) fn discovery_allowed(raw:&str)->bool {restriction_parts(raw).is_empty()&&!analysis_stopped(raw)}
