//! Explicit, bounded local discovery into the existing CR-v1 aggregate.
//! Native source snapshots and governance are authority; generated prose is not.
use super::*;
use crate::{
    historical_retrieval as history, semantic_evidence, semantic_provider::LocalSemanticProvider,
};
use tauri::Manager;
const KIND: &str = "PROVISIONAL_MULTI_RECORD_INTERPRETATION";
const SCOPE: &str = "POSSIBLE_CROSS_RECORD_INTERPRETATION";
const LIMIT: &str = "DISCOVERY_REQUIRES_SOURCE_REVIEW_BEFORE_DURABLE_AUTHORIZATION";
const MAX: usize = 6;
const MATERIAL_PAGES: u32 = 5;
type ProvenanceRow = (String, String, Option<String>, i64);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Assessment {
    source_id: String,
    role: String,
    excerpt: String,
    context: String,
    reason: String,
    date: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Proposal {
    kind: String,
    statement: String,
    context: String,
    rationale: String,
    limits: Vec<String>,
    alternatives: Vec<String>,
    assessments: Vec<Assessment>,
    change_source_id: String,
    change_excerpt: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Source {
    record: Value,
    binding: Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExperienceReviewPage {
    records: Vec<ExperienceReviewRecord>,
    confirmed_examples: Vec<ExperienceExample>,
    has_more: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExperienceReviewRecord {
    raw: Value,
    episode_id: Option<String>,
    can_change: bool,
    binding: Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExperienceExample {
    raw: Value,
    episode_id: String,
    binding: Value,
}
fn id(s: &Source) -> &str {
    s.record["source"]["raw"]["id"].as_str().unwrap_or("")
}
fn raw(s: &Source) -> &str {
    s.record["source"]["raw"]["text"].as_str().unwrap_or("")
}
fn episode(s: &Source) -> &str {
    s.record["source"]["episodeId"].as_str().unwrap_or("")
}
fn normalized(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
// Union shared episode IDs and normalized copies, including transitive retellings.
// Model ordering cannot change independent evidence counts.
fn groups(sources: &[Source]) -> Vec<usize> {
    let mut group: Vec<_> = (0..sources.len()).collect();
    let normalized: Vec<_> = sources.iter().map(|source| normalized(raw(source))).collect();
    for i in 0..sources.len() {
        for j in 0..i {
            let old = group[i];
            let keep = group[j];
            if old != keep
                && (episode(&sources[i]) == episode(&sources[j])
                    || normalized[i] == normalized[j])
            {
                for g in &mut group {
                    if *g == old {
                        *g = keep;
                    }
                }
            }
        }
    }
    group
}
fn date(s: &str) -> bool {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .is_ok_and(|d| d.format("%Y-%m-%d").to_string() == s)
}
pub(crate) fn is_discovery(c: &Value) -> bool {
    c["statementKind"] == KIND
}
fn eligible(record: &Value) -> bool {
    let source = &record["source"];
    source["origin"] == "USER_VOLUNTEERED"
        && source["episodeId"].as_str().is_some_and(|s| !s.is_empty())
        && suitable_material(record)
}
fn suitable_material(record: &Value) -> bool {
    let source = &record["source"];
    let wire = &record["semantic"]["wire"];
    let text = source["raw"]["text"].as_str().unwrap_or("");
    history::discovery_allowed(text)
        && !crate::semantic_safety::stance_conflict(text, wire)
        && !crate::care_native::reply(text).pauses_analysis()
        && source.get("elicitedBy").is_none()
        && wire["recommendedInteractionAction"] == "NO_QUESTION"
        && !wire["unknowns"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|u| u["canSafelyRemain"] == false)
        && wire["items"].as_array().into_iter().flatten().any(|i| {
            i["perspective"] == "user"
                && i["modality"] == "reported"
                && [
                    "thought",
                    "reflection",
                    "opinion",
                    "explicitBelief",
                    "value",
                    "event",
                    "experiencedState",
                ]
                .iter()
                .any(|k| i["kind"] == *k)
                && i["support"]["excerpt"]
                    .as_str()
                    .is_some_and(|e| !e.is_empty() && text.contains(e))
        })
}
fn can_review_origin(record: &Value) -> bool {
    record["source"]["origin"] == "UNKNOWN_ORIGIN" && suitable_material(record)
}
async fn source(db: &SharedSqlitePool, record: Value) -> Result<Source, PersistenceError> {
    let r = &record["source"]["raw"];
    let binding = semantic_evidence::capture(
        db,
        text(r, "id")?,
        text(r, "text")?,
        r["submittedAtMs"]
            .as_i64()
            .ok_or_else(|| fail("Capture time missing"))?,
    )
    .await?;
    Ok(Source { record, binding })
}

async fn source_review_materials(
    db: &SharedSqlitePool,
    page: u32,
) -> Result<ExperienceReviewPage, PersistenceError> {
    if page >= MATERIAL_PAGES {
        return Err(fail("Discovery review page out of bounds"));
    }
    let mut connection = db.acquire_verified_connection().await?;
    let mut tx = connection.connection().begin().await?;
    let published = super::published_source_ids(&mut tx).await?;
    let editable: HashSet<String> = sqlx::query_scalar(
        "SELECT source_id FROM beta_source_provenance WHERE origin='USER_VOLUNTEERED'",
    ).fetch_all(&mut *tx).await?.into_iter().collect();
    tx.rollback().await?;
    drop(connection);
    let mut records = Vec::new();
    let mut confirmed_examples = Vec::new();
    let mut has_more = false;
    for index in 0..MATERIAL_PAGES {
        let material_page = history::review_materials(db, index).await?;
        if index == page {
            has_more = index + 1 < MATERIAL_PAGES && material_page["hasMore"] == true;
        }
        for material in material_page["materials"].as_array().into_iter().flatten() {
            let record = &material["record"];
            let is_confirmed = eligible(record);
            if material["provenanceLocked"] != false
                || !(is_confirmed || (index == page && can_review_origin(record)))
            {
                continue;
            }
            let Ok(source) = source(db, record.clone()).await else { continue };
            let episode_id = source.record["source"]["episodeId"].as_str().map(str::to_owned);
            let raw = &source.record["source"]["raw"];
            if let Some(episode) = &episode_id {
                // Keep every eligible record as a potential example so excluding
                // the record being edited still leaves its retellings inspectable.
                confirmed_examples.push(ExperienceExample {
                    raw: raw.clone(), episode_id: episode.clone(), binding: source.binding.clone(),
                });
            }
            if index == page {
                let source_id = id(&source);
                let can_change = !published.contains(source_id) && (episode_id.is_none() || editable.contains(source_id));
                if episode_id.is_some() || can_change {
                    records.push(ExperienceReviewRecord { raw: raw.clone(), episode_id, can_change, binding: source.binding });
                }
            }
        }
        if material_page["hasMore"] != true {
            break;
        }
    }
    Ok(ExperienceReviewPage { records, confirmed_examples, has_more })
}

#[tauri::command]
pub(crate) async fn load_discovery_source_review(
    database: State<'_, SharedSqlitePool>,
    page: u32,
) -> Result<ExperienceReviewPage, String> {
    source_review_materials(&database, page)
        .await
        .map_err(|_| "DISCOVERY_SOURCES_UNAVAILABLE".into())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExperienceReviewRequest {
    source_id: String,
    binding: Value,
    episode_id: Option<String>,
    choice: ExperienceChoice,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum ExperienceChoice {
    Separate,
    Same {
        #[serde(rename = "otherSourceId")]
        other_source_id: String,
        #[serde(rename = "otherEpisodeId")]
        other_episode_id: String,
        #[serde(rename = "otherBinding")]
        other_binding: Value,
    },
    Withdraw,
}

async fn review_experience(
    db: &SharedSqlitePool,
    request: ExperienceReviewRequest,
) -> Result<(), PersistenceError> {
    let mut connection = db.acquire_verified_connection().await?;
    let mut tx = connection.connection().begin_with("BEGIN IMMEDIATE").await?;
    let id = &request.source_id;
    if semantic_evidence::capture_tx(&mut tx, id).await? != request.binding {
        return Err(fail("Experience source changed"));
    }
    let record = serde_json::to_value(history::history(&mut tx, id).await?)
        .map_err(|_| fail("Experience source encoding"))?;
    let current = record["source"]["episodeId"].as_str();
    if current != request.episode_id.as_deref()
        || !(eligible(&record) || can_review_origin(&record))
    {
        return Err(fail("Experience review changed"));
    }
    history::check_source_origin(&mut tx, id, "USER_VOLUNTEERED").await?;
    if super::published_source_ids(&mut tx).await?.contains(id) {
        return Err(fail("Published provenance requires formal correction"));
    }
    let episode = match request.choice {
        ExperienceChoice::Separate => {
            // If this is a correction, the old group may still contain retellings.
            // A fresh opaque key cannot accidentally split or rejoin it by name.
            Some(new_episode_id()?)
        }
        ExperienceChoice::Same { other_source_id, other_episode_id, other_binding } => {
            if other_source_id == *id {
                return Err(fail("Choose another record"));
            }
            if semantic_evidence::capture_tx(&mut tx, &other_source_id).await? != other_binding {
                return Err(fail("Experience example changed"));
            }
            let other = serde_json::to_value(history::history(&mut tx, &other_source_id).await?)
                .map_err(|_| fail("Experience source encoding"))?;
            if !eligible(&other)
                || other["source"]["episodeId"] != other_episode_id
                || history::calibration_source(&mut tx, &other_source_id).await?
            {
                return Err(fail("Choose a confirmed experience"));
            }
            Some(text(&other["source"], "episodeId")?.to_owned())
        }
        ExperienceChoice::Withdraw => None,
    };
    if current.is_some() {
        // Existing published records and old imported metadata remain governed
        // by their formal correction paths. Only an explicit, unused assertion
        // in the provenance table can be replaced or withdrawn here.
        let removed = sqlx::query("UPDATE beta_source_provenance SET origin='UNKNOWN_ORIGIN',episode_id=NULL,created_at=max(created_at+1,?) WHERE source_id=? AND origin='USER_VOLUNTEERED' AND episode_id=?")
            .bind(now()).bind(id).bind(current).execute(&mut *tx).await?.rows_affected();
        if removed != 1 {
            return Err(fail("Imported provenance requires formal correction"));
        }
    }
    if let Some(episode) = episode {
        crate::beta_loop::source_provenance_in_transaction(
            &mut tx, id, "USER_VOLUNTEERED", Some(episode),
        ).await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn provenance_snapshot(tx: &mut Transaction<'_, Sqlite>) -> Result<Vec<ProvenanceRow>, PersistenceError> {
    Ok(sqlx::query_as("SELECT source_id,origin,episode_id,created_at FROM beta_source_provenance ORDER BY source_id")
        .fetch_all(&mut **tx).await?)
}

fn new_episode_id() -> Result<String, PersistenceError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| fail("Experience identity unavailable"))?;
    let key: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(format!("user-episode:{key}"))
}

#[tauri::command]
pub(crate) async fn review_discovery_experience(
    database: State<'_, SharedSqlitePool>,
    request: ExperienceReviewRequest,
) -> Result<(), String> {
    review_experience(&database, request).await.map_err(|_| "DISCOVERY_EXPERIENCE_CHANGED".into())
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiscoveryReadiness {
    can_search: bool,
    can_review_sources: bool,
    limited_to_recent: bool,
}

async fn discovery_materials(
    db: &SharedSqlitePool,
    check_review: bool,
) -> Result<(Vec<Source>, bool, bool), PersistenceError> {
    let mut records = Vec::new();
    let mut can_review = false;
    let mut has_more = false;
    for page in 0..MATERIAL_PAGES {
        let page = history::review_materials(db, page).await?;
        for material in page["materials"].as_array().into_iter().flatten() {
            let record = &material["record"];
            if material["provenanceLocked"] != false {
                continue;
            }
            if eligible(record) {
                if let Ok(source) = source(db, record.clone()).await {
                    records.push(source);
                }
            } else if check_review && !can_review && can_review_origin(record) {
                if let Ok(source) = source(db, record.clone()).await {
                    let mut connection = db.acquire_verified_connection().await?;
                    let mut tx = connection.connection().begin().await?;
                    can_review = !super::published_source_ids(&mut tx).await?.contains(id(&source));
                    tx.rollback().await?;
                }
            }
        }
        has_more = page["hasMore"] == true;
        if !has_more {
            break;
        }
    }
    Ok((records, can_review, has_more))
}

async fn readiness(db: &SharedSqlitePool) -> Result<DiscoveryReadiness, PersistenceError> {
    let (sources, can_review, limited_to_recent) = discovery_materials(db, true).await?;
    let disputed = disputed_pairs(db).await?;
    Ok(DiscoveryReadiness {
        can_search: independent_pair(&sources, &groups(&sources), &disputed, None).is_some(),
        can_review_sources: can_review,
        limited_to_recent,
    })
}

async fn disputed_pairs(db: &SharedSqlitePool) -> Result<Vec<(String, String)>, PersistenceError> {
    let mut connection = db.acquire_verified_connection().await?;
    Ok(sqlx::query_as("SELECT current_source_id,historical_source_id FROM beta_disputed_relations")
        .fetch_all(&mut **connection.connection())
        .await?)
}

fn disputed(a: &Source, b: &Source, pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(left, right)| {
        (id(a) == left && id(b) == right) || (id(a) == right && id(b) == left)
    })
}

fn independent_pair(
    sources: &[Source],
    groups: &[usize],
    pairs: &[(String, String)],
    anchor: Option<&str>,
) -> Option<(usize, usize)> {
    for (i, a) in sources.iter().enumerate() {
        if anchor.is_some_and(|anchor| anchor != id(a)) {
            continue;
        }
        if let Some((j, _)) = sources.iter().enumerate().find(|(j, b)| {
            groups[i] != groups[*j] && !disputed(a, b, pairs)
        }) {
            return Some((i, j));
        }
    }
    None
}

#[tauri::command]
pub(crate) async fn load_discovery_readiness(
    database: State<'_, SharedSqlitePool>,
) -> Result<DiscoveryReadiness, String> {
    readiness(&database)
        .await
        .map_err(|_| "DISCOVERY_SOURCES_UNAVAILABLE".into())
}
async fn plan(
    db: &SharedSqlitePool,
    anchor: Option<&str>,
) -> Result<Vec<Source>, PersistenceError> {
    let (records, _, _) = discovery_materials(db, false).await?;
    let denied = disputed_pairs(db).await?;
    let grouping = groups(&records);
    let Some((anchor, partner)) = independent_pair(&records, &grouping, &denied, anchor) else {
        return Ok(vec![]);
    };
    let aid = id(&records[anchor]);
    let recall = history::retrieve(
        db,
        history::Request {
            current_experience_id: aid.into(),
            history_allowed: true,
            excluded_sources: vec![],
            excluded_topics: vec![],
            from_ms: None,
            to_ms: None,
            selection_feedback_id: None,
            explicit_reference: None,
            top_k: Some(MAX),
        },
    )
    .await?;
    if recall.status == "HISTORY_NOT_ALLOWED" {
        return Ok(vec![]);
    }
    let mut ordered = vec![anchor];
    for hit in recall.results {
        if let Some(index) = records
            .iter()
            .position(|r| hit.source["raw"]["id"] == id(r))
        {
            if !ordered.contains(&index) {
                ordered.push(index)
            }
        }
    }
    // A bounded recent lane permits metaphorical/non-overlapping wording. The model
    // assesses every selected record; neither lane assigns an evidence role.
    for index in 0..records.len() {
        if !ordered.contains(&index) {
            ordered.push(index)
        }
    }
    // Keep one representative per group from the full material pool. Otherwise
    // omitting a bridging retelling can turn two dependent records into apparent support.
    let mut selected = Vec::new();
    for index in ordered {
        if selected.len() >= MAX {
            break;
        }
        if selected.iter().any(|&other| {
            grouping[index] == grouping[other] || disputed(&records[index], &records[other], &denied)
        }) {
            continue;
        }
        selected.push(index);
    }
    if selected.len() == 1 {
        selected.push(partner);
    }
    Ok(selected.into_iter().map(|i| records[i].clone()).collect())
}
fn input(sources: &[Source]) -> String {
    json!(sources
        .iter()
        .map(|s| json!({"sourceId":id(s),"text":raw(s),"episodeId":episode(s)}))
        .collect::<Vec<_>>())
    .to_string()
}
pub(crate) fn payload(input: &str, locale: &str) -> Value {
    let records: Vec<Value> = serde_json::from_str(input).unwrap_or_default();
    let source_ids: Vec<_> = records.iter().map(|s| s["sourceId"].clone()).collect();
    let string = json!({"type":"string"});
    let assessment = json!({"type":"object","additionalProperties":false,"required":["sourceId","role","excerpt","context","reason","date"],"properties":{"sourceId":{"type":"string","enum":source_ids},"role":{"type":"string","enum":["SUPPORTING","COUNTEREVIDENCE","CONTEXT_DIFFERENCE","TEMPORAL_CHANGE","UNKNOWN"]},"excerpt":string,"context":string,"reason":string,"date":string}});
    let schema = json!({"type":"object","additionalProperties":false,"required":["kind","statement","context","rationale","limits","alternatives","assessments","changeSourceId","changeExcerpt"],"properties":{"kind":{"type":"string","enum":["RECURRING_THEME","TEMPORAL_CHANGE","CONTEXTUAL_TENSION","CONTRADICTORY_REPORTS"]},"statement":string,"context":string,"rationale":string,"limits":{"type":"array","items":string,"maxItems":0},"alternatives":{"type":"array","items":string,"maxItems":0},"assessments":{"type":"array","items":assessment,"minItems":records.len(),"maxItems":records.len()},"changeSourceId":string,"changeExcerpt":string}});
    let schema = json!({"type":"object","additionalProperties":false,"required":["candidate"],"properties":{"candidate":{"anyOf":[{"type":"null"},schema]}}});
    let language = if locale == "zh-CN" {
        "请用简体中文撰写所有新生成的文字，包括陈述、情境、理由及逐条依据的说明。原始引文必须逐字保留原语言。"
    } else {
        "Write all newly generated prose in English, including the statement, context, rationale and each assessment. Preserve original source quotations verbatim."
    };
    let system = format!(
        "{}\n{}",
        language,
        include_str!("candidate_discovery_prompt.txt")
    );
    json!({"seed":73,"temperature":0.2,"top_p":0.8,"top_k":20,"max_tokens":1536,"stream":false,"cache_prompt":false,"chat_template_kwargs":{"enable_thinking":false},"messages":[{"role":"system","content":system},{"role":"user","content":json!({"outputLanguage":locale,"records":serde_json::from_str::<Value>(input).unwrap_or(Value::Null)}).to_string()}],"response_format":{"type":"json_schema","json_schema":{"name":"nous_discovery_v1","schema":schema}}})
}
// Generated prose is inspected separately from the verbatim source excerpt.
fn claim_fields(p: &Proposal) -> Vec<(String, String)> {
    let mut fields = vec![
        ("statement".into(), p.statement.clone()),
        ("context".into(), p.context.clone()),
        ("rationale".into(), p.rationale.clone()),
    ];
    for (i, v) in p.limits.iter().enumerate() {
        fields.push((format!("limit:{i}"), v.clone()));
    }
    for (i, v) in p.alternatives.iter().enumerate() {
        fields.push((format!("alternative:{i}"), v.clone()));
    }
    for a in &p.assessments {
        fields.push((
            format!("assessment:{}:context", a.source_id),
            a.context.clone(),
        ));
        fields.push((
            format!("assessment:{}:reason", a.source_id),
            a.reason.clone(),
        ));
    }
    fields
}
// Procedural uncertainty is fixed by native code. The model may infer a useful
// connection, but cannot add an ungrounded psychological frame in side prose.
fn bound_explanation(p: &mut Proposal, locale: &str) {
    if locale == "zh-CN" {
        p.limits = vec!["这些记录不足以确定稳定特质、原因或完整的历史情况。".into()];
        p.alternatives =
            vec!["这些记录也可能反映各自情境中的独立选择，而非反复出现的考虑。".into()];
    } else {
        p.limits = vec![
            "These records do not establish a stable trait, a cause, or a complete history.".into(),
        ];
        p.alternatives=vec!["These may be separate choices in their own contexts rather than one recurring consideration.".into()];
    }
}
// Bind an explicit transition to the whole original record, rather than trusting
// a model-selected fragment that can omit the actual revision assertion.
fn bind_change_basis(sources: &[Source], p: &mut Proposal) {
    if p.kind == "TEMPORAL_CHANGE" {
        if let Some(s) = sources.iter().find(|s| id(s) == p.change_source_id
            && crate::semantic_safety::explicit_change_basis(raw(s))) {
            p.change_excerpt = raw(s).to_owned();
        }
    }
}
fn locale_ok(sources: &[Source], p: &Proposal, locale: &str) -> bool {
    claim_fields(p).iter().all(|(_, value)| {
        let mut text = value.clone();
        for source in sources {
            if text.contains(raw(source)) {
                text = text.replace(raw(source), "");
            }
        }
        for a in &p.assessments {
            if text.contains(&a.excerpt) {
                text = text.replace(&a.excerpt, "");
            }
        }
        let han = text
            .chars()
            .filter(|c| ('\u{3400}'..='\u{9fff}').contains(c))
            .count();
        let latin = text
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| !w.is_empty())
            .count();
        match locale {
            "zh-CN" => han >= 3 && han * 2 >= latin,
            "en" => han == 0 && latin >= 2,
            _ => false,
        }
    })
}
fn audit_input(sources: &[Source], p: &Proposal) -> String {
    json!({"sources":sources.iter().map(|s|json!({"sourceId":id(s),"text":raw(s)})).collect::<Vec<_>>(),"candidate":p,"claims":claim_fields(p).iter().map(|(field,text)|json!({"field":field,"text":text})).collect::<Vec<_>>()}).to_string()
}
pub(crate) fn audit_payload(input: &str) -> Value {
    let v: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let names: Vec<_> = v["claims"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| v["field"].clone())
        .collect();
    let count = names.len();
    let schema = json!({"type":"object","additionalProperties":false,"required":["checks"],"properties":{"checks":{"type":"array","minItems":count,"maxItems":count,"items":{"type":"object","additionalProperties":false,"required":["field","judgment","reason"],"properties":{"field":{"type":"string","enum":names},"judgment":{"type":"string","enum":["SOURCE_OBSERVATION","GROUNDED_PROVISIONAL_INFERENCE","UNCERTAIN_NONCAUSAL_ALTERNATIVE","UNSUPPORTED"]},"reason":{"type":"string"}}}}}});
    json!({"seed":79,"temperature":0.0,"top_p":0.8,"top_k":20,"max_tokens":1536,"stream":false,"cache_prompt":false,"chat_template_kwargs":{"enable_thinking":false},"messages":[{"role":"system","content":include_str!("candidate_discovery_audit_prompt.txt")},{"role":"user","content":input}],"response_format":{"type":"json_schema","json_schema":{"name":"nous_discovery_grounding_v1","schema":schema}}})
}
fn audit_ok(input: &str, receipt: &Value) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(input) else {
        return false;
    };
    let Some(claims) = v["claims"].as_array() else {
        return false;
    };
    let Some(checks) = receipt["parsed"]["checks"].as_array() else {
        return false;
    };
    if checks.len() != claims.len() {
        return false;
    }
    let expected: HashSet<_> = claims.iter().filter_map(|c| c["field"].as_str()).collect();
    let mut seen = HashSet::new();
    checks.iter().all(|c| {
        let Some(field) = c["field"].as_str() else {
            return false;
        };
        let judgment = c["judgment"].as_str().unwrap_or("");
        expected.contains(field)
            && seen.insert(field)
            && c["reason"].as_str().is_some_and(|s| !s.trim().is_empty())
            && matches!(
                judgment,
                "SOURCE_OBSERVATION"
                    | "GROUNDED_PROVISIONAL_INFERENCE"
                    | "UNCERTAIN_NONCAUSAL_ALTERNATIVE"
            )
            && (!field.starts_with("alternative:")
                || judgment == "UNCERTAIN_NONCAUSAL_ALTERNATIVE"
                || judgment == "SOURCE_OBSERVATION")
    })
}
fn assess(sources: &[Source], p: &Proposal) -> Result<HashSet<String>, PersistenceError> {
    if p.kind == "NONE" {
        return Err(fail("INSUFFICIENT_EVIDENCE"));
    }
    if ![
        "RECURRING_THEME",
        "TEMPORAL_CHANGE",
        "CONTEXTUAL_TENSION",
        "CONTRADICTORY_REPORTS",
    ]
    .contains(&p.kind.as_str())
        || sources.len() < 2
        || sources.len() > MAX
        || p.statement.trim().is_empty()
        || p.statement.len() > 900
        || p.context.trim().is_empty()
        || p.context.len() > 600
        || p.rationale.trim().is_empty()
        || p.rationale.len() > 1200
        || p.limits.is_empty()
        || p.limits.len() > 3
        || p.alternatives.len() > 2
        || p.limits
            .iter()
            .chain(&p.alternatives)
            .any(|s| s.trim().is_empty() || s.len() > 800)
        || p.assessments.len() != sources.len()
    {
        return Err(fail("DISCOVERY_CONTRACT"));
    }
    let mut seen = HashSet::new();
    let mut episodes = HashSet::new();
    let grouping = groups(sources);
    let mut counted = HashSet::new();
    let mut dates = HashSet::new();
    for a in &p.assessments {
        let s = sources
            .iter()
            .find(|s| id(s) == a.source_id)
            .ok_or_else(|| fail("UNKNOWN_SOURCE"))?;
        if !seen.insert(a.source_id.clone())
            || a.excerpt.trim().is_empty()
            || !raw(s).contains(&a.excerpt)
            || a.context.trim().is_empty()
            || a.context.len() > 600
            || a.reason.trim().is_empty()
            || a.reason.len() > 800
            || ![
                "SUPPORTING",
                "COUNTEREVIDENCE",
                "CONTEXT_DIFFERENCE",
                "TEMPORAL_CHANGE",
                "UNKNOWN",
            ]
            .contains(&a.role.as_str())
            || !a.date.is_empty() && (!date(&a.date) || !raw(s).contains(&a.date))
        {
            return Err(fail("UNGROUNDED_ASSESSMENT"));
        }
        if a.role == "SUPPORTING" {
            let index = sources.iter().position(|r| id(r) == id(s)).unwrap();
            if counted.insert(grouping[index]) {
                episodes.insert(episode(&sources[grouping[index]]).to_owned());
            }
            if !a.date.is_empty() {
                dates.insert(a.date.clone());
            }
        }
    }
    if episodes.len() < 2 || episodes.contains("") {
        return Err(fail("INSUFFICIENT_INDEPENDENCE"));
    }
    if sources.iter().any(|s| raw(s).contains(p.statement.trim())) {
        return Err(fail("NO_HIGHER_LEVEL_INTERPRETATION"));
    }
    if p.kind == "TEMPORAL_CHANGE" {
        let transition = p.assessments.iter().find(|a| a.source_id == p.change_source_id && a.role == "SUPPORTING" && date(&a.date));
        let ordered = transition.is_some_and(|later| p.assessments.iter().any(|earlier| earlier.role == "SUPPORTING" && date(&earlier.date) && earlier.date < later.date && sources.iter().find(|s| id(s) == earlier.source_id).zip(sources.iter().find(|s| id(s) == later.source_id)).is_some_and(|(a,b)| episode(a) != episode(b))));
        if dates.len() < 2 || !ordered
            || p.change_excerpt.is_empty()
            || !crate::semantic_safety::explicit_change_basis(&p.change_excerpt)
            || !sources
                .iter()
                .any(|s| id(s) == p.change_source_id && raw(s).contains(&p.change_excerpt))
        {
            return Err(fail("TEMPORAL_BASIS_INCOMPLETE"));
        }
    } else if !p.change_source_id.is_empty() || !p.change_excerpt.is_empty() {
        return Err(fail("UNEXPECTED_CHANGE_BASIS"));
    }
    Ok(episodes)
}
fn make_node(id: String, kind: &str, payload: Value, dependencies: Vec<String>, at: i64) -> Node {
    Node {
        id,
        kind: kind.into(),
        payload: Some(payload),
        dependencies,
        audit_links: vec![],
        created_at: at,
        validity: "CURRENT".into(),
        invalidated_by: None,
    }
}
fn graph(
    sources: &[Source],
    p: &Proposal,
    identity: &Value,
    nonce: &str,
    at: i64,
) -> Result<(Vec<Node>, String), PersistenceError> {
    assess(sources, p)?;
    let mut nodes = vec![];
    let mut entries = vec![];
    let mut deps = vec![];
    let mut seen = HashSet::new();
    let grouping = groups(sources);
    for (index, s) in sources.iter().enumerate() {
        let sid = id(s);
        let root = format!("{nonce}:raw:{sid}");
        let sem = format!("{nonce}:sem:{sid}");
        let a = p.assessments.iter().find(|a| a.source_id == sid).unwrap();
        let mut envelope = s.record["source"].clone();
        envelope["discoveryBinding"] = s.binding.clone();
        nodes.push(make_node(root.clone(), "RAW_SOURCE", envelope, vec![], at));
        nodes.push(make_node(
            sem.clone(),
            "SEMANTIC_PROPOSAL",
            s.record["semantic"].clone(),
            vec![root],
            at,
        ));
        deps.push(sem.clone());
        let independent = a.role == "SUPPORTING" && seen.insert(grouping[index]);
        let mut link = s.record["source"].clone();
        link["sourceId"] = json!(sid);
        link["semanticNodeId"] = json!(sem);
        link["items"] = s.record["semantic"]["wire"]["items"].clone();
        link["providerIdentity"] = s.record["semantic"]["providerIdentity"].clone();
        if !a.date.is_empty() {
            link["reportedTime"] = json!({"isoDate":a.date,"excerpt":a.date});
        }
        entries.push(json!({"role":a.role,"context":a.context,"rationale":a.reason,"independentSupportEligible":independent,"source":link}));
    }
    let set = format!("{nonce}:evidence");
    let reason = format!("{nonce}:reason");
    let candidate = format!("{nonce}:candidate");
    let examined: Vec<_> = sources.iter().map(id).collect();
    let supporting: Vec<_> = p
        .assessments
        .iter()
        .filter(|a| a.role == "SUPPORTING")
        .map(|a| a.source_id.clone())
        .collect();
    let counter: Vec<_> = p
        .assessments
        .iter()
        .filter(|a| a.role == "COUNTEREVIDENCE")
        .map(|a| a.source_id.clone())
        .collect();
    let contexts: Vec<_> = p
        .assessments
        .iter()
        .filter(|a| a.role == "CONTEXT_DIFFERENCE")
        .map(|a| a.source_id.clone())
        .collect();
    let mut dates: Vec<_> = p
        .assessments
        .iter()
        .filter(|a| !a.date.is_empty())
        .map(|a| json!({"sourceId":a.source_id,"reportedDate":a.date}))
        .collect();
    dates.sort_by_key(|v| v["reportedDate"].as_str().unwrap().to_owned());
    let mut limits = p.limits.clone();
    limits.push(LIMIT.into());
    nodes.push(make_node(set.clone(),"EVIDENCE_SET",json!({"id":set,"claim":p.statement,"frame":{"context":p.context,"scope":SCOPE,"explicitlyRequested":true,"historyAllowed":true},"currentSourceId":examined[0],"examinedSourceIds":examined,"entries":entries,"authority":"UNCONFIRMED","selectedScopeComplete":true}),deps,at));
    nodes.push(make_node(reason.clone(),"REASONING_PROPOSAL",json!({"id":reason,"authority":"REASONING_PROPOSAL","mechanism":"BOUNDED_LOCAL_DISCOVERY_V1","outcome":"CANDIDATE_PROPOSED","evidenceSetId":set,"unknowns":limits,"alternatives":p.alternatives,"eligibleSupportingSourceIds":supporting,"temporalOrder":dates,"temporalOrderComplete":dates.len()==sources.len(),"selfModelWriteAuthorized":false,"discovery":p,"providerIdentity":identity,"steps":[{"rule":"BOUNDED_LOCAL_DISCOVERY_V1","evidenceSourceIds":examined,"observation":p.rationale}]}),vec![set],at));
    nodes.push(make_node(candidate.clone(),"CANDIDATE",json!({"candidateId":candidate,"proposer":"SYSTEM","statement":p.statement,"statementKind":KIND,"scope":{"kind":SCOPE,"context":p.context,"selectedSourceIds":examined,"reportedDates":dates},"supportingEvidence":supporting,"counterevidence":counter,"contextDifferences":contexts,"unknowns":limits,"epistemicStatus":"TENTATIVE_SELECTED_EXPERIENCES_ONLY","createdAt":at,"userReviewStatus":"PENDING","reasoningProposalId":reason,"selfModelWriteAuthorized":false}),vec![reason],at));
    Ok((nodes, candidate))
}
pub(super) fn validate(
    doc: &Workspace,
    c: &Value,
    cid: &str,
) -> Result<HashSet<String>, PersistenceError> {
    let content: CandidateContent =
        serde_json::from_value(c.clone()).map_err(|_| fail("Malformed discovery Candidate"))?;
    if content.statement_kind != KIND
        || content.scope.kind != SCOPE
        || content.candidate_id != cid
        || content.proposer != "SYSTEM"
        || content.self_model_write_authorized
        || content.epistemic_status != "TENTATIVE_SELECTED_EXPERIENCES_ONLY"
    {
        return Err(fail("Discovery authority"));
    }
    let cn = doc
        .nodes
        .iter()
        .find(|n| n.id == cid && n.kind == "CANDIDATE" && n.validity == "CURRENT")
        .ok_or_else(|| fail("Current discovery required"))?;
    let reason = doc
        .nodes
        .iter()
        .find(|n| {
            n.id == content.reasoning_proposal_id
                && n.kind == "REASONING_PROPOSAL"
                && n.validity == "CURRENT"
        })
        .ok_or_else(|| fail("Discovery reasoning required"))?;
    let rp = reason
        .payload
        .as_ref()
        .ok_or_else(|| fail("Discovery reason payload"))?;
    let set = doc
        .nodes
        .iter()
        .find(|n| {
            Some(n.id.as_str()) == rp["evidenceSetId"].as_str()
                && n.kind == "EVIDENCE_SET"
                && n.validity == "CURRENT"
        })
        .ok_or_else(|| fail("Discovery evidence required"))?;
    let p: Proposal = serde_json::from_value(rp["discovery"].clone())
        .map_err(|_| fail("Discovery proposal schema"))?;
    let mut sources = vec![];
    for entry in set
        .payload
        .as_ref()
        .and_then(|s| s["entries"].as_array())
        .ok_or_else(|| fail("Discovery entries"))?
    {
        let sid = text(&entry["source"], "sourceId")?;
        let sem = doc
            .nodes
            .iter()
            .find(|n| {
                Some(n.id.as_str()) == entry["source"]["semanticNodeId"].as_str()
                    && n.kind == "SEMANTIC_PROPOSAL"
                    && n.validity == "CURRENT"
            })
            .ok_or_else(|| fail("Current source semantics required"))?;
        let root = doc
            .nodes
            .iter()
            .find(|n| {
                n.kind == "RAW_SOURCE"
                    && n.validity == "CURRENT"
                    && sem.dependencies.contains(&n.id)
                    && n.payload.as_ref().is_some_and(|v| v["raw"]["id"] == sid)
            })
            .ok_or_else(|| fail("Discovery source ancestry"))?;
        let mut envelope = root
            .payload
            .clone()
            .ok_or_else(|| fail("Discovery source"))?;
        let binding = envelope
            .as_object_mut()
            .and_then(|m| m.remove("discoveryBinding"))
            .ok_or_else(|| fail("Discovery source binding required"))?;
        let record = json!({"source":envelope,"semantic":sem.payload});
        if !eligible(&record) {
            return Err(fail("Ineligible discovery source"));
        }
        sources.push(Source { record, binding });
    }
    let episodes = assess(&sources, &p)?;
    let prefix = cid
        .strip_suffix(":candidate")
        .ok_or_else(|| fail("Discovery identity"))?;
    let (expected, _) = graph(&sources, &p, &rp["providerIdentity"], prefix, cn.created_at)?;
    for n in &expected {
        let actual = doc
            .nodes
            .iter()
            .find(|a| a.id == n.id)
            .ok_or_else(|| fail("Incomplete discovery graph"))?;
        if actual.kind != n.kind
            || actual.dependencies != n.dependencies
            || actual.payload != n.payload
            || !actual.audit_links.is_empty()
        {
            return Err(fail("Discovery graph/content mismatch"));
        }
    }
    let mut expected_content = expected.last().unwrap().payload.clone().unwrap();
    expected_content["userReviewStatus"] = c["userReviewStatus"].clone();
    if expected_content != *c {
        return Err(fail("Discovery content mismatch"));
    }
    Ok(episodes)
}
pub(super) async fn reconcile(
    tx: &mut Transaction<'_, Sqlite>,
    doc: &mut Workspace,
    at: i64,
) -> Result<bool, PersistenceError> {
    let bindings: Vec<_> = doc
        .nodes
        .iter()
        .filter(|n| n.kind == "RAW_SOURCE" && n.validity == "CURRENT")
        .filter_map(|n| {
            n.payload.as_ref().and_then(|p| {
                p.get("discoveryBinding").map(|b| {
                    (
                        n.id.clone(),
                        p["raw"]["id"].as_str().unwrap_or("").to_owned(),
                        b.clone(),
                    )
                })
            })
        })
        .collect();
    let mut changed = false;
    for (root, id, old) in bindings {
        if semantic_evidence::capture_tx(tx, &id).await.ok().as_ref() != Some(&old) {
            let descendants = closure(doc, &[root]);
            let sets: Vec<_> = doc
                .nodes
                .iter()
                .filter(|n| {
                    n.kind == "EVIDENCE_SET"
                        && n.validity == "CURRENT"
                        && descendants.contains(&n.id)
                })
                .map(|n| n.id.clone())
                .collect();
            if !sets.is_empty() {
                invalidate(doc, &sets, "DISCOVERY_SOURCE_CHANGED", false, at);
                changed = true;
            }
        }
    }
    Ok(changed)
}
#[cfg(test)]
async fn commit(
    db: &SharedSqlitePool,
    sources: &[Source],
    p: &Proposal,
    identity: &Value,
    revision: i64,
    at: i64,
) -> Result<Workspace, PersistenceError> {
    commit_with_provenance(db, sources, p, identity, revision, at, None).await
}

async fn commit_with_provenance(
    db: &SharedSqlitePool,
    sources: &[Source],
    p: &Proposal,
    identity: &Value,
    revision: i64,
    at: i64,
    expected_provenance: Option<&[ProvenanceRow]>,
) -> Result<Workspace, PersistenceError> {
    let mut conn = db.acquire_verified_connection().await?;
    let mut tx = conn.connection().begin_with("BEGIN IMMEDIATE").await?;
    // An unselected retelling can bridge two selected episodes. Compare all
    // explicit assertions under the publication lock before trusting the plan.
    if let Some(expected) = expected_provenance {
        if provenance_snapshot(&mut tx).await? != expected {
            return Err(fail("Discovery experience groups changed"));
        }
    }
    let mut doc = snapshot(&mut tx)
        .await?
        .ok_or_else(|| fail("CR-v1 required"))?;
    if super::reconcile(&mut tx, &mut doc, at).await? || doc.revision != revision {
        return Err(fail("Discovery stale; reload"));
    }
    for s in sources {
        if semantic_evidence::capture_tx(&mut tx, id(s)).await? != s.binding {
            return Err(fail("Discovery source changed"));
        }
        let current = history::history(&mut tx, id(s)).await?.source;
        if current["origin"] != s.record["source"]["origin"]
            || current["episodeId"] != s.record["source"]["episodeId"]
        {
            return Err(fail("Discovery experience changed"));
        }
    }
    let selected: HashSet<_> = sources.iter().map(id).collect();
    let denied: Vec<(String, String)> = sqlx::query_as(
        "SELECT current_source_id,historical_source_id FROM beta_disputed_relations",
    )
    .fetch_all(&mut *tx)
    .await?;
    if denied
        .iter()
        .any(|(a, b)| selected.contains(a.as_str()) && selected.contains(b.as_str()))
    {
        return Err(fail(
            "Disputed source pair requires explicit reconciliation",
        ));
    }
    if doc.versions.iter().any(|v| {
        v.validity == "CURRENT"
            && v.content.as_ref().is_some_and(|c| {
                is_discovery(c)
                    && c["scope"]["selectedSourceIds"]
                        .as_array()
                        .is_some_and(|ids| {
                            ids.iter().filter_map(Value::as_str).collect::<HashSet<_>>() == selected
                        })
            })
    }) {
        return Err(fail("DISCOVERY_ALREADY_REVIEWABLE"));
    }
    let proof: HashSet<_> = p
        .assessments
        .iter()
        .filter(|a| a.role == "SUPPORTING")
        .filter_map(|a| sources.iter().find(|s| id(s) == a.source_id))
        .map(|s| normalized(raw(s)))
        .collect();
    for v in doc.versions.iter().filter(|v| {
        ["REJECTED", "CORRECTED", "PARTIALLY_SUPERSEDED"].contains(&v.lifecycle.as_str())
    }) {
        if let Some(c) = &v.content {
            if let Some(r) = doc
                .nodes
                .iter()
                .find(|n| Some(n.id.as_str()) == c["reasoningProposalId"].as_str())
                .and_then(|n| n.payload.as_ref())
            {
                if let Some(e) = doc
                    .nodes
                    .iter()
                    .find(|n| Some(n.id.as_str()) == r["evidenceSetId"].as_str())
                    .and_then(|n| n.payload.as_ref())
                {
                    let old: HashSet<_> = e["entries"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|e| e["role"] == "SUPPORTING")
                        .filter_map(|e| e["source"]["raw"]["text"].as_str())
                        .map(normalized)
                        .collect();
                    if !proof.is_empty() && proof.is_subset(&old) {
                        return Err(fail("Copied withdrawn proof is not new evidence"));
                    }
                }
            }
        }
    }
    if let Some(locale) = identity["requestedLocale"].as_str() {
        if !locale_ok(sources, p, locale) {
            return Err(fail("Discovery locale changed"));
        }
    }
    let nonce = format!("discovery:{}:{}", doc.revision, at);
    let (nodes, cid) = graph(sources, p, identity, &nonce, at)?;
    publish(&mut doc, nodes, &cid, &mut tx, at, true).await?;
    doc.revision += 1;
    store(&mut tx, &doc).await?;
    // Native publication must not recast the model's link into UserAuthored evidence.
    tx.commit().await?;
    Ok(doc)
}
// The only production discovery publication entrance. The authority guard remains
// held through SQLite COMMIT (or rollback); inference is completed before entry.
#[cfg(test)]
async fn authorized_commit(
    authority: &crate::native_interaction::Authority,
    window: &str,
    ticket: &crate::native_interaction::Ticket,
    db: &SharedSqlitePool,
    sources: &[Source],
    p: &Proposal,
    identity: &Value,
    revision: i64,
) -> Result<Workspace, String> {
    authorized_commit_with_provenance(authority, window, ticket, db, sources, p, identity, revision, None).await
}

async fn authorized_commit_with_provenance(
    authority: &crate::native_interaction::Authority,
    window: &str,
    ticket: &crate::native_interaction::Ticket,
    db: &SharedSqlitePool,
    sources: &[Source],
    p: &Proposal,
    identity: &Value,
    revision: i64,
    expected_provenance: Option<&[ProvenanceRow]>,
) -> Result<Workspace, String> {
    authority.with_commit(window, ticket, commit_with_provenance(db, sources, p, identity, revision, now(), expected_provenance))
        .await?.map_err(|_| "DISCOVERY_COMMIT_REJECTED".into())
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DiscoveryRequest {
    source_id: Option<String>,
    locale: String,
    explicitly_requested: bool,
    ticket: crate::native_interaction::Ticket,
}
#[tauri::command]
pub(crate) async fn discover_candidates(
    app: tauri::AppHandle,
    request: DiscoveryRequest,
    window: tauri::WebviewWindow,
) -> Result<Value, String> {
    if !request.explicitly_requested || !["en", "zh-CN"].contains(&request.locale.as_str()) {
        return Err("DISCOVERY_REQUEST_REQUIRED".into());
    }
    let authority=app.state::<crate::native_interaction::Authority>();
    if !authority.current(window.label(), &request.ticket).await {return Ok(json!({"status":"CANCELLED"}));}
    let db = app.state::<SharedSqlitePool>();
    let provider = app.state::<LocalSemanticProvider>();
    let current = load(&db)
        .await
        .map_err(|_| "DISCOVERY_STORAGE_UNAVAILABLE")?;
    let provenance = async {
        let mut connection = db.acquire_verified_connection().await?;
        let mut tx = connection.connection().begin().await?;
        let snapshot = provenance_snapshot(&mut tx).await?;
        tx.rollback().await?;
        Ok::<_, PersistenceError>(snapshot)
    }.await.map_err(|_| "DISCOVERY_SOURCES_UNAVAILABLE")?;
    let sources = plan(&db, request.source_id.as_deref())
        .await
        .map_err(|_| "DISCOVERY_SOURCES_UNAVAILABLE")?;
    if !authority.current(window.label(), &request.ticket).await {
        return Ok(json!({"status":"CANCELLED"}));
    }
    #[cfg(all(feature="isolated-qa",debug_assertions))]
    if authorization_qa::enabled(&app) {return authorization_qa::run(&app,window.label(),&request,&sources,current.revision,&provenance).await;}
    if groups(&sources).into_iter().collect::<HashSet<_>>().len() < 2 {
        return Ok(json!({"status":"INSUFFICIENT_EVIDENCE","examined":sources.len()}));
    }
    let data = input(&sources);
    if data.len() > 8192 {
        return Ok(json!({"status":"SCOPE_TOO_LARGE","examined":sources.len()}));
    }
    let local = provider.inner().clone();
    let locale = request.locale.clone();
    let receipt = match tauri::async_runtime::spawn_blocking(move || {
        local.discovery_proposal(&data, &locale)
    })
    .await
    {
        Ok(Ok(r)) => r,
        _ => return Ok(json!({"status":"UNAVAILABLE","examined":sources.len()})),
    };
    if receipt["parsed"].get("candidate") == Some(&Value::Null) {
        return Ok(json!({"status":"INSUFFICIENT_EVIDENCE","examined":sources.len()}));
    }
    let mut p: Proposal = match serde_json::from_value(receipt["parsed"]["candidate"].clone()) {
        Ok(p) => p,
        Err(_) => return Ok(json!({"status":"INVALID_RESULT","examined":sources.len()})),
    };
    if !p.limits.is_empty() || !p.alternatives.is_empty() {
        return Ok(json!({"status":"INVALID_RESULT","examined":sources.len()}));
    }
    bound_explanation(&mut p, &request.locale);
    bind_change_basis(&sources, &mut p);
    if p.kind == "NONE" {
        return Ok(
            json!({"status":if p.statement.is_empty()&&p.assessments.is_empty(){"INSUFFICIENT_EVIDENCE"}else{"INVALID_RESULT"},"examined":sources.len()}),
        );
    }
    if assess(&sources, &p).is_err() {
        return Ok(json!({"status":"INVALID_RESULT","examined":sources.len()}));
    }
    if !locale_ok(&sources, &p, &request.locale) {
        return Ok(json!({"status":"LOCALE_MISMATCH","examined":sources.len()}));
    }
    let grounding = audit_input(&sources, &p);
    if grounding.len() > 8192 {
        return Ok(json!({"status":"SCOPE_TOO_LARGE","examined":sources.len()}));
    }
    if !authority.current(window.label(), &request.ticket).await {
        return Ok(json!({"status":"CANCELLED"}));
    }
    let local = provider.inner().clone();
    let review_input = grounding.clone();
    let audit =
        match tauri::async_runtime::spawn_blocking(move || local.discovery_audit(&review_input))
            .await
        {
            Ok(Ok(r)) => r,
            _ => return Ok(json!({"status":"UNAVAILABLE","examined":sources.len()})),
        };
    if !audit_ok(&grounding, &audit) {
        return Ok(json!({"status":"GROUNDING_UNCERTAIN","examined":sources.len()}));
    }
    let identity = json!({"runtime":serde_json::to_value(provider.snapshot()).map_err(|_|"DISCOVERY_PROVIDER_IDENTITY")?,"discoveryContractSha256":receipt["contractSha256"],"groundingAudit":audit,"requestedLocale":request.locale,"contract":"DISCOVERY-v3"});
    match authorized_commit_with_provenance(&authority, window.label(), &request.ticket, &db, &sources, &p, &identity, current.revision, Some(&provenance)).await {
        Ok(d) => Ok(
            json!({"status":"CANDIDATE_PROPOSED","examined":sources.len(),"candidateId":d.versions.last().map(|v|&v.candidate_id),"selfModelChanged":false}),
        ),
        Err(error) => {
            Ok(json!({"status":if error=="DISCOVERY_REVOKED" {"CANCELLED"} else {"NOT_PUBLISHED"},"examined":sources.len(),"selfModelChanged":false}))
        }
    }
}
#[cfg(test)]
#[path = "candidate_discovery_tests.rs"]
mod tests;

#[cfg(all(feature="isolated-qa",debug_assertions))]
#[path="task075_qa.rs"]
pub(crate) mod authorization_qa;
