//! Transaction-owned proposals and reviews, separate from canonical Self Model.
//! JSON aggregate is schema-versioned, CAS-protected and scrubbed on source delete.
use crate::persistence::{PersistenceError, SharedSqlitePool};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[path = "history_assessment.rs"]
mod history_assessment;
use sqlx::{Connection, Sqlite, Transaction};
use std::collections::{HashMap, HashSet};
use tauri::State;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Node {
    id: String,
    kind: String,
    dependencies: Vec<String>,
    audit_links: Vec<String>,
    created_at: i64,
    validity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    payload: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    invalidated_by: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Version {
    candidate_id: String,
    version: i64,
    node_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<Value>,
    lifecycle: String,
    validity: String,
    created_at: i64,
    updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    revision_input_id: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Review {
    event_id: String,
    target_id: String,
    candidate_version: Option<i64>,
    event_type: String,
    timestamp: i64,
    resulting_state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    affected_scope: Option<Value>,
    affected_nodes: Vec<String>,
    evidence_state: String,
    independent_evidence: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    evidence_node_id: Option<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Workspace {
    format: String,
    revision: i64,
    nodes: Vec<Node>,
    versions: Vec<Version>,
    reviews: Vec<Review>,
}
#[derive(Debug, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Operation {
    Publish {
        nodes: Vec<Node>,
        candidate_node_id: String,
    },
    Review {
        candidate_id: String,
        version: i64,
        action: String,
        details: Option<String>,
        retained_scope: Option<String>,
        changed_interpretation: Option<String>,
        correction_target: Option<String>,
    },
    CorrectSource {
        source_id: String,
        details: String,
    },
    DisputeConnection { node_id: String, details: String },
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    pub(crate) expected_revision: i64,
    pub(crate) operation: Operation,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CandidateContent {
    candidate_id: String,
    proposer: String,
    statement: String,
    statement_kind: String,
    scope: CandidateScope,
    supporting_evidence: Vec<String>,
    counterevidence: Vec<String>,
    context_differences: Vec<String>,
    unknowns: Vec<String>,
    epistemic_status: String,
    created_at: i64,
    related_candidate: Option<String>,
    supersedes: Option<String>,
    user_review_status: String,
    reasoning_proposal_id: String,
    self_model_write_authorized: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CandidateScope {
    kind: String,
    context: String,
    selected_source_ids: Vec<String>,
    reported_dates: Vec<ReportedDate>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReportedDate {
    source_id: String,
    reported_date: String,
}

fn validate_candidate(content: &Value, id: &str, doc: &Workspace) -> Result<(), PersistenceError> {
    if discovery::is_discovery(content) { return discovery::validate(doc, content, id).map(|_| ()); }
    let c: CandidateContent =
        serde_json::from_value(content.clone()).map_err(|_| fail("Malformed Candidate schema"))?;
    if c.candidate_id != id
        || c.proposer != "SYSTEM"
        || c.statement.trim().is_empty()
        || c.statement_kind != "RECURRENT_USER_REPORT_WITHIN_SELECTED_SCOPE"
        || c.epistemic_status != "TENTATIVE_SELECTED_EXPERIENCES_ONLY"
        || c.user_review_status != "PENDING"
        || c.self_model_write_authorized
        || c.created_at < 0
        || c.scope.kind != "POSSIBLE_RECURRING_PATTERN"
        || c.scope.context.trim().is_empty()
    {
        return Err(fail("Invalid Candidate authority/scope"));
    }
    let reason = doc
        .nodes
        .iter()
        .find(|n| n.id == c.reasoning_proposal_id)
        .and_then(|n| n.payload.as_ref())
        .ok_or_else(|| fail("Missing Candidate reason"))?;
    let set = doc
        .nodes
        .iter()
        .find(|n| Some(n.id.as_str()) == reason.get("evidenceSetId").and_then(Value::as_str))
        .and_then(|n| n.payload.as_ref())
        .ok_or_else(|| fail("Missing Candidate evidence"))?;
    if json!(c.supporting_evidence) != reason["eligibleSupportingSourceIds"]
        || json!(c.scope.selected_source_ids) != set["examinedSourceIds"]
        || json!(c.unknowns) != reason["unknowns"]
        || !c.counterevidence.is_empty()
    {
        return Err(fail("Candidate references do not match evidence"));
    }
    let dates = serde_json::to_value(
        c.scope
            .reported_dates
            .iter()
            .map(|d| json!({"sourceId":d.source_id,"reportedDate":d.reported_date}))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    if dates != reason["temporalOrder"] {
        return Err(fail("Candidate chronology mismatch"));
    }
    let context_refs = set["entries"]
        .as_array()
        .ok_or_else(|| fail("Missing evidence entries"))?
        .iter()
        .filter(|e| e["role"] == "CONTEXT_DIFFERENCE" || e["context"] == "DIFFERENT_CONTEXT")
        .map(|e| e["source"]["sourceId"].clone())
        .collect::<Vec<_>>();
    if json!(c.context_differences) != json!(context_refs) {
        return Err(fail("Context difference missing"));
    }
    for related in [c.related_candidate, c.supersedes].into_iter().flatten() {
        if !doc
            .nodes
            .iter()
            .any(|n| n.id == related && n.kind == "CANDIDATE")
        {
            return Err(fail("Unknown related Candidate"));
        }
        if !doc
            .nodes
            .iter()
            .find(|n| n.id == id)
            .unwrap()
            .dependencies
            .iter()
            .chain(&doc.nodes.iter().find(|n| n.id == id).unwrap().audit_links)
            .any(|p| p == &related)
        {
            return Err(fail("Related Candidate dependency missing"));
        }
    }
    Ok(())
}

fn fail(message: &str) -> PersistenceError {
    PersistenceError::DataInconsistent(message.into())
}
fn validate_workspace(doc: &Workspace) -> Result<(), PersistenceError> {
    let mut known = HashMap::<&str, &Node>::new();
    for n in &doc.nodes {
        if n.id.trim().is_empty()
            || known.contains_key(n.id.as_str())
            || !["CURRENT", "STALE", "INVALIDATED"].contains(&n.validity.as_str())
            || n.validity == "CURRENT" && n.payload.is_none()
            || n.validity == "INVALIDATED" && n.payload.is_some()
            || n.dependencies
                .iter()
                .chain(&n.audit_links)
                .any(|p| !known.contains_key(p.as_str()))
            || n.validity == "CURRENT"
                && n.dependencies
                    .iter()
                    .any(|p| known[p.as_str()].validity != "CURRENT")
        {
            return Err(fail("Corrupt Candidate dependency graph"));
        }
        known.insert(&n.id, n);
    }
    let mut versions = HashMap::<&str, i64>::new();
    for v in &doc.versions {
        if known
            .get(v.node_id.as_str())
            .is_none_or(|n| n.kind != "CANDIDATE" || n.id != v.candidate_id)
            || v.version != versions.get(v.candidate_id.as_str()).copied().unwrap_or(0) + 1
            || ![
                "PENDING",
                "ACCEPTED",
                "PARTIALLY_SUPERSEDED",
                "REJECTED",
                "CORRECTED",
                "DEFERRED",
            ]
            .contains(&v.lifecycle.as_str())
            || !["CURRENT", "STALE", "INVALIDATED"].contains(&v.validity.as_str())
            || v.validity != known[v.node_id.as_str()].validity
            || v.content.is_none() != (v.validity == "INVALIDATED")
        {
            return Err(fail("Corrupt Candidate version history"));
        }
        if let Some(content) = &v.content {
            let c: CandidateContent = serde_json::from_value(content.clone())
                .map_err(|_| fail("Corrupt Candidate content"))?;
            if c.candidate_id != v.candidate_id
                || c.self_model_write_authorized
                || c.proposer != "SYSTEM"
                || ![
                    "PENDING",
                    "ACCEPT",
                    "PARTIALLY_ACCEPT",
                    "REJECT",
                    "CORRECT",
                    "DEFER",
                ]
                .contains(&c.user_review_status.as_str())
            {
                return Err(fail("Corrupt Candidate authority"));
            }
        }
        versions.insert(&v.candidate_id, v.version);
    }
    for r in &doc.reviews {
        if r.independent_evidence {
            return Err(fail("Review cannot be independent evidence"));
        }
        if !known.contains_key(r.event_id.as_str())
            || !known.contains_key(r.target_id.as_str())
            || ![
                "ACCEPT",
                "PARTIALLY_ACCEPT",
                "REJECT",
                "USER_CORRECTION_EVENT",
                "DEFER",
            ]
            .contains(&r.event_type.as_str())
            || r.affected_nodes
                .iter()
                .any(|id| !known.contains_key(id.as_str()))
        {
            return Err(fail("Corrupt review history"));
        }
    }
    Ok(())
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, PersistenceError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| fail("Missing proposal field"))
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64
}
pub(crate) async fn snapshot(
    tx: &mut Transaction<'_, Sqlite>,
) -> Result<Option<Workspace>, PersistenceError> {
    let exists: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='candidate_review_workspace'").fetch_one(&mut **tx).await?;
    if exists == 0 {
        let version: Option<String> =
            sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
                .fetch_optional(&mut **tx)
                .await?;
        if matches!(version.as_deref(), Some("8" | "9" | "10" | "11" | "12" | "13" | "14" | "15")) {
            return Err(fail("Missing Candidate workspace"));
        }
        return Ok(None);
    } // historical schema7 fixtures/exports
    let version: Option<String> =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_optional(&mut **tx)
            .await?;
    if !matches!(version.as_deref(), Some("8" | "9" | "10" | "11" | "12" | "13" | "14" | "15")) {
        return Err(fail("Candidate workspace schema mismatch"));
    }
    let (revision, doc): (i64, String) =
        sqlx::query_as("SELECT revision, document FROM candidate_review_workspace WHERE id=1")
            .fetch_one(&mut **tx)
            .await?;
    let workspace: Workspace =
        serde_json::from_str(&doc).map_err(|_| fail("Corrupt candidate workspace"))?;
    if workspace.format != "CR-v1" || workspace.revision != revision {
        return Err(fail("Candidate workspace version mismatch"));
    }
    validate_workspace(&workspace)?;
    Ok(Some(workspace))
}
async fn store(tx: &mut Transaction<'_, Sqlite>, doc: &Workspace) -> Result<(), PersistenceError> {
    let json = serde_json::to_string(doc).map_err(|_| fail("Candidate serialization failed"))?;
    sqlx::query("UPDATE candidate_review_workspace SET revision=?, document=? WHERE id=1")
        .bind(doc.revision)
        .bind(json)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
fn closure(doc: &Workspace, roots: &[String]) -> HashSet<String> {
    let mut ids: HashSet<String> = roots.iter().cloned().collect();
    loop {
        let len = ids.len();
        for n in &doc.nodes {
            if n.dependencies
                .iter()
                .chain(&n.audit_links)
                .any(|p| ids.contains(p))
            {
                ids.insert(n.id.clone());
            }
        }
        if ids.len() == len {
            return ids;
        }
    }
}

/// A clarification may supply the verbatim claim in SM-v1 without appearing in
/// its independent evidence list. Recover that provenance from the CR-v1 DAG
/// before its payloads are erased by deletion.
pub(crate) async fn deleted_clarification_dependencies(
    tx: &mut Transaction<'_, Sqlite>,
    source_id: &str,
) -> Result<Vec<(HashSet<String>, Vec<String>)>, PersistenceError> {
    let Some(doc) = snapshot(tx).await? else {
        return Ok(vec![]);
    };
    let root_ids: Vec<_> = doc.nodes.iter()
        .filter(|node| node.kind == "RAW_SOURCE"
            && node.payload.as_ref().and_then(|p| p.pointer("/raw/id")).and_then(Value::as_str) == Some(source_id))
        .map(|node| node.id.clone())
        .collect();
    let affected = closure(&doc, &root_ids);
    let mut result = vec![];
    for node in &doc.nodes {
        let Some(payload) = node.payload.as_ref() else { continue; };
        if node.kind != "RAW_SOURCE" || payload["origin"] != "USER_CLARIFICATION" || !affected.contains(&node.id) {
            continue;
        }
        let id = text(&payload["raw"], "id")?;
        let source_text = text(&payload["raw"], "text")?;
        let dependencies = closure(&doc, std::slice::from_ref(&node.id));
        let mut excerpts = vec![];
        for semantic in doc.nodes.iter().filter(|n| n.kind == "SEMANTIC_PROPOSAL" && dependencies.contains(&n.id)) {
            let Some(p) = semantic.payload.as_ref() else { continue; };
            if p["sourceId"] != id { continue; }
            excerpts.extend(p.pointer("/wire/items").and_then(Value::as_array).into_iter().flatten()
                .filter_map(|item| item.pointer("/support/excerpt").and_then(Value::as_str))
                .filter(|excerpt| !excerpt.is_empty() && source_text.contains(excerpt))
                .map(str::to_owned));
        }
        result.push((dependencies, excerpts));
    }
    Ok(result)
}

fn invalidate(
    doc: &mut Workspace,
    roots: &[String],
    cause: &str,
    purge: bool,
    at: i64,
) -> Vec<String> {
    let ids = closure(doc, roots);
    for n in &mut doc.nodes {
        if ids.contains(&n.id) {
            n.validity = if purge || n.validity == "INVALIDATED" {
                "INVALIDATED"
            } else {
                "STALE"
            }
            .into();
            n.invalidated_by = Some(cause.into());
            if purge {
                n.payload = None;
            }
        }
    }
    // Every retained version copy and review detail belongs to the same closure.
    for v in &mut doc.versions {
        if ids.contains(&v.node_id) {
            v.validity = if purge || v.validity == "INVALIDATED" {
                "INVALIDATED"
            } else {
                "STALE"
            }
            .into();
            if purge {
                v.content = None;
                v.revision_input_id = None;
            }
            v.updated_at = at;
        }
    }
    for r in &mut doc.reviews {
        if ids.contains(&r.event_id) || ids.contains(&r.target_id) {
            if purge {
                r.details = None;
                r.affected_scope = None;
                r.evidence_state = "SOURCE_DELETED".into();
            }
        }
    }
    let mut sorted: Vec<_> = ids.into_iter().collect();
    sorted.sort();
    sorted
}
pub(crate) async fn purge_source(
    tx: &mut Transaction<'_, Sqlite>,
    source_id: &str,
) -> Result<(), PersistenceError> {
    if let Some(mut doc) = snapshot(tx).await? {
        let roots = doc
            .nodes
            .iter()
            .filter(|n| {
                n.kind == "RAW_SOURCE"
                    && n.payload
                        .as_ref()
                        .and_then(|p| p.pointer("/raw/id"))
                        .and_then(Value::as_str)
                        == Some(source_id)
            })
            .map(|n| n.id.clone())
            .collect::<Vec<_>>();
        if !roots.is_empty() {
            invalidate(&mut doc, &roots, "SOURCE_DELETED", true, now());
            doc.revision += 1;
            store(tx, &doc).await?;
        }
    }
    Ok(())
}

pub(crate) fn support_episodes(
    doc: &Workspace,
    candidate: &Value,
) -> Result<HashSet<String>, PersistenceError> {
    if discovery::is_discovery(candidate) { return discovery::validate(doc, candidate, text(candidate, "candidateId")?); }
    let reason_id = text(candidate, "reasoningProposalId")?;
    let reason = doc
        .nodes
        .iter()
        .find(|n| n.id == reason_id && n.kind == "REASONING_PROPOSAL" && n.validity == "CURRENT")
        .and_then(|n| n.payload.as_ref())
        .ok_or_else(|| fail("No current reasoning"))?;
    if reason["authority"] != "REASONING_PROPOSAL"
        || reason["outcome"] != "CANDIDATE_PROPOSED"
        || reason["selfModelWriteAuthorized"] != false
    {
        return Err(fail("No eligible reasoning proposal"));
    }
    let evidence_id = text(reason, "evidenceSetId")?;
    let reason_node = doc.nodes.iter().find(|n| n.id == reason_id).unwrap();
    let candidate_node = doc
        .nodes
        .iter()
        .find(|n| Some(n.id.as_str()) == candidate.get("candidateId").and_then(Value::as_str))
        .ok_or_else(|| fail("Candidate identity missing"))?;
    if !reason_node.dependencies.contains(&evidence_id.to_owned())
        || !candidate_node.dependencies.contains(&reason_id.to_owned())
    {
        return Err(fail("Reasoning dependency mismatch"));
    }
    let set = doc
        .nodes
        .iter()
        .find(|n| n.id == evidence_id && n.kind == "EVIDENCE_SET" && n.validity == "CURRENT")
        .and_then(|n| n.payload.as_ref())
        .ok_or_else(|| fail("Missing evidence set"))?;
    if set["authority"] != "UNCONFIRMED"
        || set["selectedScopeComplete"] != true
        || set.pointer("/frame/explicitlyRequested") != Some(&Value::Bool(true))
        || set.pointer("/frame/historyAllowed") != Some(&Value::Bool(true))
    {
        return Err(fail("Unapproved evidence scope"));
    }
    let mut ids = HashSet::new();
    let entries = set["entries"]
        .as_array()
        .ok_or_else(|| fail("Missing evidence entries"))?;
    let mut current = false;
    for entry in entries {
        let s = &entry["source"];
        let semantic_id = text(s, "semanticNodeId")?;
        let semantic_node = doc
            .nodes
            .iter()
            .find(|n| {
                n.id == semantic_id && n.kind == "SEMANTIC_PROPOSAL" && n.validity == "CURRENT"
            })
            .ok_or_else(|| fail("Missing source interpretation"))?;
        if !doc
            .nodes
            .iter()
            .find(|n| n.id == evidence_id)
            .unwrap()
            .dependencies
            .iter()
            .any(|parent| closure(doc, &[semantic_id.into()]).contains(parent))
        {
            return Err(fail("Evidence dependency mismatch"));
        }
        let semantic = semantic_node
            .payload
            .as_ref()
            .ok_or_else(|| fail("Missing semantic payload"))?;
        let root = doc
            .nodes
            .iter()
            .find(|n| {
                n.kind == "RAW_SOURCE"
                    && n.validity == "CURRENT"
                    && n.payload
                        .as_ref()
                        .map(|p| p["raw"] == s["raw"])
                        .unwrap_or(false)
                    && semantic_node.dependencies.contains(&n.id)
            })
            .and_then(|n| n.payload.as_ref())
            .ok_or_else(|| fail("Source link not grounded"))?;
        for key in ["origin", "episodeId", "elicitedBy", "reportedTime"] {
            if root.get(key) != s.get(key) {
                return Err(fail("Source provenance mismatch"));
            }
        }
        if semantic["authority"] != "UNCONFIRMED"
            || semantic["sourceId"] != s["sourceId"]
            || semantic.pointer("/wire/sourceTurnId") != s.pointer("/raw/id")
            || s["sourceId"] != s["raw"]["id"]
        {
            return Err(fail("Semantic source mismatch"));
        }
        let proposed = semantic
            .pointer("/wire/items")
            .and_then(Value::as_array)
            .ok_or_else(|| fail("Missing source items"))?;
        let selected = s["items"]
            .as_array()
            .ok_or_else(|| fail("Missing selected items"))?;
        for item in selected {
            let excerpt = text(&item["support"], "excerpt")?;
            if !proposed.contains(item)
                || item.pointer("/support/sourceTurnId") != s.pointer("/raw/id")
                || !text(&s["raw"], "text")?.contains(excerpt)
            {
                return Err(fail("Unsupported evidence item"));
            }
        }
        if semantic
            .pointer("/wire/unknowns")
            .and_then(Value::as_array)
            .is_some_and(|u| u.iter().any(|u| u["canSafelyRemain"] == false))
        {
            return Err(fail("Unresolved material unknown"));
        }
        if s["sourceId"] == set["currentSourceId"] {
            if semantic.pointer("/wire/recommendedInteractionAction") != Some(&json!("NO_QUESTION"))
            {
                return Err(fail("Interaction limit/clarification pending"));
            }
            if !selected.iter().any(|i| {
                i["perspective"] == "user"
                    && i["modality"] == "reported"
                    && [
                        "reflection",
                        "thought",
                        "decision",
                        "reason",
                        "emotion",
                        "experiencedState",
                        "explicitBelief", "opinion", "value",
                    ]
                    .iter()
                    .any(|k| i["kind"] == *k)
                    && i.pointer("/support/excerpt") == candidate.get("statement")
            }) {
                return Err(fail("User-grounded self-relevance required"));
            }
        }
        if ["COUNTEREVIDENCE", "USER_CORRECTION"]
            .iter()
            .any(|r| entry["role"] == *r)
        {
            return Err(fail("Conflicting/corrected evidence"));
        }
        if entry["role"] == "SUPPORTING" && entry["context"] == "SAME_REVIEWED_CONTEXT" {
            if s["origin"] == "USER_CLARIFICATION" && s["sourceId"] == set["currentSourceId"] {
                // Publication verifies the persisted answer link and parent dependency.
                current |= s.pointer("/elicitedBy/sourceId").and_then(Value::as_str).is_some()
                    && selected.iter().all(|i|i["perspective"]=="user" && i["modality"]=="reported");
            }
            if s["origin"] != "USER_VOLUNTEERED" || s.get("elicitedBy").is_some() {
                continue;
            }
            let items = s["items"]
                .as_array()
                .ok_or_else(|| fail("Missing semantic items"))?;
            if items.is_empty()
                || items
                    .iter()
                    .any(|i| i["perspective"] != "user" || i["modality"] != "reported")
            {
                continue;
            }
            let episode = text(s, "episodeId")?;
            ids.insert(episode.to_owned());
            current |= s["sourceId"] == set["currentSourceId"];
        }
    }
    if !current || ids.len() < 2 {
        return Err(fail("Independent evidence insufficient"));
    }
    if candidate["statement"] != set["claim"]
        || candidate.pointer("/scope/context") != set.pointer("/frame/context")
        || candidate.pointer("/scope/kind") != Some(&json!("POSSIBLE_RECURRING_PATTERN"))
    {
        return Err(fail("Claim/scope mismatch"));
    }
    Ok(ids)
}
async fn publish(
    doc: &mut Workspace,
    nodes: Vec<Node>,
    candidate_id: &str,
    tx: &mut Transaction<'_, Sqlite>,
    at: i64,
    discovery_authorized: bool,
) -> Result<(), PersistenceError> {
    if !discovery_authorized && nodes.iter().any(|n| n.kind == "CANDIDATE" && n.payload.as_ref().is_some_and(discovery::is_discovery)) { return Err(fail("Discovery requires native provider and snapshot validation")); }
    if nodes.is_empty() || nodes.len() > 200 || doc.nodes.len() + nodes.len() > 10000 {
        return Err(fail("Bounded graph required"));
    }
    let mut known: HashMap<String, String> = doc
        .nodes
        .iter()
        .map(|n| (n.id.clone(), n.validity.clone()))
        .collect();
    for n in &nodes {
        if n.id.trim().is_empty()
            || n.id.starts_with("cr:")
            || known.contains_key(&n.id)
            || n.validity != "CURRENT"
            || n.payload.is_none()
            || n.created_at < 0
            || ![
                "RAW_SOURCE",
                "SEMANTIC_PROPOSAL",
                "GROUNDING",
                "CONNECTION",
                "EVIDENCE_SET",
                "REASONING_PROPOSAL",
                "CANDIDATE",
            ]
            .contains(&n.kind.as_str())
        {
            return Err(fail("Invalid new graph node"));
        }
        if n.dependencies
            .iter()
            .any(|p| known.get(p).map(String::as_str) != Some("CURRENT"))
            || n.audit_links.iter().any(|p| !known.contains_key(p))
        {
            return Err(fail("Invalid/cyclic dependency"));
        }
        if n.kind == "RAW_SOURCE" {
            let p = n.payload.as_ref().unwrap();
            let raw = &p["raw"];
            let id = text(raw, "id")?;
            let actual: Option<(String, i64)> =
                sqlx::query_as("SELECT text,submitted_at_ms FROM raw_user_turns WHERE id=?")
                    .bind(id)
                    .fetch_optional(&mut **tx)
                    .await?;
            if actual
                .as_ref()
                .map(|(t, ms)| raw["text"] == *t && raw["submittedAtMs"].as_i64() == Some(*ms))
                != Some(true)
            {
                return Err(fail("Raw source no longer matches"));
            }
            crate::historical_retrieval::check_source_origin(tx, id, p["origin"].as_str().unwrap_or("")).await?;
            crate::beta_loop::check_source_provenance(tx,p).await?;
            if p["origin"]=="USER_CLARIFICATION" {
                let linked:Option<(String,String)>=sqlx::query_as("SELECT parent_source_id,run_id FROM beta_clarification_answers WHERE source_id=?").bind(id).fetch_optional(&mut **tx).await?;
                let (parent,run)=linked.ok_or_else(||fail("Clarification must have native provenance"))?;
                if p.pointer("/elicitedBy/sourceId")!=Some(&json!(parent)) || p.pointer("/elicitedBy/questionOrProposalId")!=Some(&json!(run)) || !nodes.iter().chain(doc.nodes.iter()).any(|d|d.kind=="RAW_SOURCE"&&d.validity=="CURRENT"&&d.payload.as_ref().and_then(|v|v.pointer("/raw/id"))==Some(&json!(parent))&&n.dependencies.contains(&d.id)) {return Err(fail("Clarification parent dependency missing"));}
            }
            if doc.nodes.iter().any(|old| {
                old.kind == "RAW_SOURCE"
                    && old.validity != "CURRENT"
                    && old
                        .payload
                        .as_ref()
                        .and_then(|p| p.pointer("/raw/id"))
                        .and_then(Value::as_str)
                        == Some(id)
            }) {
                return Err(fail("Source correction must be reconciled"));
            }
            for old in doc.nodes.iter().filter(|old| {
                old.kind == "RAW_SOURCE"
                    && old
                        .payload
                        .as_ref()
                        .and_then(|p| p.pointer("/raw/id"))
                        .and_then(Value::as_str)
                        == Some(id)
            }) {
                let prior = old.payload.as_ref().unwrap();
                if ["origin", "episodeId", "elicitedBy", "reportedTime"]
                    .iter()
                    .any(|k| prior.get(k) != p.get(k))
                {
                    return Err(fail(
                        "Source provenance cannot be relabelled as new evidence",
                    ));
                }
            }
        }
        if n.kind == "SEMANTIC_PROPOSAL" {
            let payload=n.payload.as_ref().ok_or_else(||fail("Semantic payload required"))?;
            let has_history:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_semantics'").fetch_one(&mut **tx).await?;
            if has_history>0 {
                let saved:Option<(String,String)>=sqlx::query_as("SELECT wire,state FROM history_semantics WHERE source_id=?").bind(text(payload,"sourceId")?).fetch_optional(&mut **tx).await?;
                if let Some((wire,state))=saved {
                    let saved:Value=serde_json::from_str(&wire).map_err(|_|fail("Stored semantics invalid"))?;
                    if state!="CURRENT" || saved!=payload["wire"] {return Err(fail("Semantic source changed; reload before publication"));}
                }
            }
            let source = n.payload.as_ref().and_then(|p| p.get("sourceId"));
            if doc.nodes.iter().any(|old| {
                old.kind == "SEMANTIC_PROPOSAL"
                    && old.invalidated_by.as_deref() == Some("USER_CORRECTION")
                    && old.payload.as_ref().and_then(|p| p.get("sourceId")) == source
            }) {
                return Err(fail(
                    "Corrected interpretation requires explicit reconciliation",
                ));
            }
        }
        known.insert(n.id.clone(), "CURRENT".into());
    }
    let incoming = nodes
        .iter()
        .filter(|n| n.kind == "CANDIDATE")
        .collect::<Vec<_>>();
    if incoming.len() != 1 || incoming[0].id != candidate_id {
        return Err(fail("One Candidate only"));
    }
    let content = incoming[0].payload.as_ref().unwrap().clone();
    if content["candidateId"] != candidate_id
        || content["proposer"] != "SYSTEM"
        || content["selfModelWriteAuthorized"] != false
        || content["userReviewStatus"] != "PENDING"
        || content["epistemicStatus"] != "TENTATIVE_SELECTED_EXPERIENCES_ONLY"
    {
        return Err(fail("Candidate is a proposal only"));
    }
    let old_doc = doc.clone();
    doc.nodes.extend(nodes);
    let mut ancestors = HashSet::from([candidate_id.to_owned()]);
    loop {
        let before = ancestors.len();
        for n in &doc.nodes {
            if ancestors.contains(&n.id) {
                ancestors.extend(n.dependencies.iter().chain(&n.audit_links).cloned());
            }
        }
        if ancestors.len() == before {
            break;
        }
    }
    if doc.nodes[old_doc.nodes.len()..]
        .iter()
        .any(|n| !ancestors.contains(&n.id))
    {
        return Err(fail("Orphan publication node"));
    }
    validate_candidate(&content, candidate_id, doc)?;
    let reason = doc
        .nodes
        .iter()
        .find(|n| Some(n.id.as_str()) == content.get("reasoningProposalId").and_then(Value::as_str))
        .unwrap()
        .payload
        .as_ref()
        .unwrap();
    let set = doc
        .nodes
        .iter()
        .find(|n| Some(n.id.as_str()) == reason.get("evidenceSetId").and_then(Value::as_str))
        .unwrap()
        .payload
        .as_ref()
        .unwrap();
    for n in &doc.nodes[old_doc.nodes.len()..] {
        let p = n.payload.as_ref().unwrap();
        if n.kind == "CONNECTION" {
            if old_doc.nodes.iter().any(|old|old.kind=="CONNECTION" && old.invalidated_by.as_deref()==Some("USER_DISPUTED_RELATION") && old.payload.as_ref().is_some_and(|q|q["currentSourceId"]==p["currentSourceId"] && q.pointer("/source/sourceId")==p.pointer("/source/sourceId"))) {return Err(fail("Disputed comparison requires explicit reconciliation"));}
            let beta_exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='beta_disputed_relations'").fetch_one(&mut **tx).await?;
            if beta_exists>0 {let disputed:i64=sqlx::query_scalar("SELECT count(*) FROM beta_disputed_relations WHERE current_source_id=? AND historical_source_id=?").bind(p["currentSourceId"].as_str()).bind(p["historicalSourceId"].as_str()).fetch_one(&mut **tx).await?;if disputed>0{return Err(fail("User-disputed pair cannot be promoted"));}}
            if p["disposition"] != "POTENTIALLY_RELEVANT_HISTORY"
                || !set["entries"].as_array().unwrap().iter().any(|e| {
                    e["source"] == p["source"]
                        && e["role"] == p["evidenceRole"]
                        && e["context"] == p["context"]
                })
                || !n.dependencies.iter().any(|id| {
                    Some(id.as_str()) == p.pointer("/source/semanticNodeId").and_then(Value::as_str)
                })
            {
                return Err(fail("Connection source/dependency mismatch"));
            }
        }
        if n.kind == "GROUNDING" && p["frame"] != set["frame"] {
            return Err(fail("Comparison scope mismatch"));
        }
        if n.kind == "GROUNDING" { history_assessment::validate(doc, &n.id, p, tx).await?; }
    }
    let episodes = support_episodes(doc, &content)?;
    // Repackaging the same rejected proof (even renamed statement/context) is not
    // new evidence. New independently grounded episode identity is required.
    for v in old_doc.versions.iter().filter(|v| {
        ["REJECTED", "CORRECTED", "PARTIALLY_SUPERSEDED"].contains(&v.lifecycle.as_str())
    }) {
        if let Some(old) = &v.content {
            let old_reason = old_doc
                .nodes
                .iter()
                .find(|n| {
                    Some(n.id.as_str()) == old.get("reasoningProposalId").and_then(Value::as_str)
                })
                .and_then(|n| n.payload.as_ref());
            let old_set = old_reason
                .and_then(|r| {
                    old_doc.nodes.iter().find(|n| {
                        Some(n.id.as_str()) == r.get("evidenceSetId").and_then(Value::as_str)
                    })
                })
                .and_then(|n| n.payload.as_ref());
            let prior = old_set
                .and_then(|s| s["entries"].as_array())
                .map(|entries| {
                    entries
                        .iter()
                        .filter(|e| e["role"] == "SUPPORTING")
                        .filter_map(|e| e.pointer("/source/episodeId").and_then(Value::as_str))
                        .map(str::to_owned)
                        .collect::<HashSet<_>>()
                })
                .unwrap_or_default();
            if !prior.is_empty() && episodes.is_subset(&prior) {
                return Err(fail("Repackaged withdrawn Candidate"));
            }
        }
    }
    doc.versions.push(Version {
        candidate_id: candidate_id.into(),
        version: 1,
        node_id: candidate_id.into(),
        content: Some(content),
        lifecycle: "PENDING".into(),
        validity: "CURRENT".into(),
        created_at: at,
        updated_at: at,
        revision_input_id: None,
    });
    Ok(())
}

fn new_node(
    doc: &mut Workspace,
    kind: &str,
    payload: Value,
    deps: Vec<String>,
    audit: Vec<String>,
    at: i64,
) -> String {
    let id = format!("cr:{}:{}", doc.revision, doc.nodes.len());
    doc.nodes.push(Node {
        id: id.clone(),
        kind: kind.into(),
        dependencies: deps,
        audit_links: audit,
        created_at: at,
        validity: "CURRENT".into(),
        payload: Some(payload),
        invalidated_by: None,
    });
    id
}
fn correct(
    doc: &mut Workspace,
    target: &str,
    details: &str,
    at: i64,
) -> Result<Vec<String>, PersistenceError> {
    if details.trim().is_empty()
        || !doc
            .nodes
            .iter()
            .any(|n| n.id == target && n.validity == "CURRENT")
    {
        return Err(fail("Current correction target/words required"));
    }
    let selected = doc.nodes.iter().find(|n| n.id == target).unwrap();
    let raw_id = if selected.kind == "RAW_SOURCE" {
        selected
            .payload
            .as_ref()
            .and_then(|p| p.pointer("/raw/id"))
            .and_then(Value::as_str)
    } else {
        None
    };
    let roots = if let Some(id) = raw_id {
        doc.nodes
            .iter()
            .filter(|n| {
                n.kind == "RAW_SOURCE"
                    && n.payload
                        .as_ref()
                        .and_then(|p| p.pointer("/raw/id"))
                        .and_then(Value::as_str)
                        == Some(id)
            })
            .map(|n| n.id.clone())
            .collect()
    } else {
        vec![target.into()]
    };
    Ok(invalidate(doc, &roots, "USER_CORRECTION", false, at))
}
fn review(
    doc: &mut Workspace,
    id: &str,
    version: i64,
    action: &str,
    details: Option<String>,
    retained: Option<String>,
    changed: Option<String>,
    target: Option<String>,
    at: i64,
) -> Result<(), PersistenceError> {
    if !["ACCEPT", "PARTIALLY_ACCEPT", "REJECT", "CORRECT", "DEFER"].contains(&action) {
        return Err(fail("Unknown review action"));
    }
    let latest = doc
        .versions
        .iter()
        .filter(|v| v.candidate_id == id)
        .max_by_key(|v| v.version)
        .cloned()
        .ok_or_else(|| fail("Missing Candidate"))?;
    if latest.version != version
        || !["PENDING", "ACCEPTED", "DEFERRED"].contains(&latest.lifecycle.as_str())
        || !doc
            .nodes
            .iter()
            .any(|n| n.id == id && n.validity == "CURRENT")
    {
        return Err(fail("Stale review version/state"));
    }
    let mut content = latest
        .content
        .clone()
        .ok_or_else(|| fail("Deleted Candidate"))?;
    let evidence_node_id = doc
        .nodes
        .iter()
        .find(|n| Some(n.id.as_str()) == content.get("reasoningProposalId").and_then(Value::as_str))
        .and_then(|n| n.payload.as_ref())
        .and_then(|p| p.get("evidenceSetId"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let state = match action {
        "ACCEPT" => "ACCEPTED",
        "PARTIALLY_ACCEPT" => "PARTIALLY_SUPERSEDED",
        "REJECT" => "REJECTED",
        "CORRECT" => "CORRECTED",
        _ => "DEFERRED",
    };
    let mut affected = vec![];
    let mut revision_input_id = None;
    if action == "PARTIALLY_ACCEPT" {
        if retained.as_ref().is_none_or(|s| s.trim().is_empty())
            || changed.as_ref().is_none_or(|s| s.trim().is_empty())
        {
            return Err(fail("Retained scope and changed interpretation required"));
        }
        affected = invalidate(doc, &[id.into()], "PARTIAL_REVIEW", false, at);
        revision_input_id = Some(new_node(
            doc,
            "REVISION_INPUT",
            json!({"authority":"USER_REVIEW_NOT_INDEPENDENT_EVIDENCE","candidateId":id,"candidateVersion":version,"retainedScope":retained,"changedInterpretation":changed,"details":details,"state":"REVIEW_REQUIRED","selfModelWriteAuthorized":false}),
            vec![],
            vec![id.into()],
            at,
        ));
    }
    if action == "REJECT" {
        affected = invalidate(doc, &[id.into()], "USER_REJECTED", false, at);
    }
    if action == "CORRECT" {
        let chosen = target.as_deref().unwrap_or(id);
        if !closure(doc, &[chosen.into()]).contains(id) {
            return Err(fail("Correction target not in Candidate dependency chain"));
        }
        affected = correct(doc, chosen, details.as_deref().unwrap_or(""), at)?;
    }
    content["userReviewStatus"] = json!(action);
    let event_type = if action == "CORRECT" {
        "USER_CORRECTION_EVENT"
    } else {
        action
    };
    let event_id = new_node(
        doc,
        if action == "CORRECT" {
            "CORRECTION_EVENT"
        } else {
            "REVIEW_EVENT"
        },
        json!({"authority":"USER_REVIEW_NOT_INDEPENDENT_EVIDENCE","candidateId":id,"candidateVersion":version,"eventType":event_type,"details":details,"retainedScope":retained,"changedInterpretation":changed,"correctionTarget":target,"affectedNodes":affected}),
        if ["ACCEPT", "DEFER"].contains(&action) {
            vec![id.into()]
        } else {
            vec![]
        },
        vec![id.into()],
        at,
    );
    doc.reviews.push(Review {
        event_id,
        target_id: id.into(),
        candidate_version: Some(version),
        event_type: event_type.into(),
        timestamp: at,
        resulting_state: state.into(),
        details,
        affected_scope: Some(
            json!({"original":content["scope"],"retained":retained,"changed":changed}),
        ),
        affected_nodes: affected,
        evidence_state: "CURRENT_AT_REVIEW".into(),
        independent_evidence: false,
        evidence_node_id,
    });
    let validity = doc
        .nodes
        .iter()
        .find(|n| n.id == id)
        .unwrap()
        .validity
        .clone();
    doc.versions.push(Version {
        candidate_id: id.into(),
        version: version + 1,
        node_id: id.into(),
        content: Some(content),
        lifecycle: state.into(),
        validity,
        created_at: latest.created_at,
        updated_at: at,
        revision_input_id,
    });
    Ok(())
}

pub(crate) async fn reconcile(
    tx: &mut Transaction<'_, Sqlite>,
    doc: &mut Workspace,
    at: i64,
) -> Result<bool, PersistenceError> {
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(&mut **tx)
        .await?;
    if subjects > 1 {
        return Err(fail("Candidate workspace is single-user"));
    }
    let mut changed = false;
    let roots = doc
        .nodes
        .iter()
        .filter(|n| n.kind == "RAW_SOURCE" && n.validity != "INVALIDATED" && n.payload.is_some())
        .cloned()
        .collect::<Vec<_>>();
    for n in roots {
        let p = n.payload.as_ref().unwrap();
        let id = text(&p["raw"], "id")?;
        let actual: Option<(String, i64)> =
            sqlx::query_as("SELECT text,submitted_at_ms FROM raw_user_turns WHERE id=?")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?;
        if actual.is_none() {
            crate::self_model::purge_source(tx, id).await?;
            invalidate(doc, &[n.id], "SOURCE_DELETED", true, at);
            changed = true;
        } else if n.validity == "CURRENT"
            && actual.as_ref().is_some_and(|(t, ms)| {
                p["raw"]["text"] != *t || p["raw"]["submittedAtMs"].as_i64() != Some(*ms)
            })
        {
            invalidate(doc, &[n.id], "SOURCE_CHANGED", false, at);
            changed = true;
        }
    }
    changed |= discovery::reconcile(tx, doc, at).await?;
    if changed {
        doc.revision += 1;
        store(tx, doc).await?;
        crate::historical_retrieval::reconcile_graph(tx, &serde_json::to_value(&*doc).map_err(|_|fail("Graph serialization failed"))?).await?;
    }
    Ok(changed)
}
pub(crate) async fn load(database: &SharedSqlitePool) -> Result<Workspace, PersistenceError> {
    let mut c = database.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    let mut doc = snapshot(&mut tx)
        .await?
        .ok_or_else(|| fail("Migration8 required"))?;
    reconcile(&mut tx, &mut doc, now()).await?;
    crate::self_model::reconcile_candidate_dependencies(&mut tx, &doc, now()).await?;
    tx.commit().await?;
    Ok(doc)
}
pub(crate) async fn published_source_ids(tx: &mut Transaction<'_, Sqlite>) -> Result<HashSet<String>, PersistenceError> {
    Ok(snapshot(tx).await?.into_iter().flat_map(|doc| doc.nodes).filter_map(|node| {
        if node.kind != "RAW_SOURCE" { return None; }
        node.payload?.pointer("/raw/id")?.as_str().map(str::to_owned)
    }).collect())
}

/// Task027 corrections may precede the first Candidate. Keep any existing CR
/// dependency closure stale inside the same source/index correction transaction.
pub(crate) async fn invalidate_history_source(tx: &mut Transaction<'_, Sqlite>, source_id: &str, interpretation_only: bool, correction_id: &str, at: i64) -> Result<(), PersistenceError> {
    if let Some(mut doc) = snapshot(tx).await? {
        let roots=doc.nodes.iter().filter(|n| n.validity=="CURRENT" &&
            if interpretation_only { n.kind=="SEMANTIC_PROPOSAL" && n.payload.as_ref().and_then(|p|p.get("sourceId")).and_then(Value::as_str)==Some(source_id) }
            else { n.kind=="RAW_SOURCE" && n.payload.as_ref().and_then(|p|p.pointer("/raw/id")).and_then(Value::as_str)==Some(source_id) })
            .map(|n|n.id.clone()).collect::<Vec<_>>();
        if !roots.is_empty() {
            let affected=invalidate(&mut doc,&roots,"USER_CORRECTION",false,at);
            new_node(&mut doc,"CORRECTION_EVENT",json!({"authority":"USER_CORRECTION","correctionSourceId":correction_id,"affectedNodes":affected}),vec![],roots,at);
            doc.revision+=1;store(tx,&doc).await?;
            crate::self_model::reconcile_candidate_dependencies(tx,&doc,at).await?;
        }
    } Ok(())
}
pub(crate) async fn apply(
    database: &SharedSqlitePool,
    request: Request,
    at: i64,
) -> Result<Workspace, PersistenceError> {
    let mut c = database.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    let mut doc = snapshot(&mut tx)
        .await?
        .ok_or_else(|| fail("Migration8 required"))?;
    if reconcile(&mut tx, &mut doc, at).await? {
        crate::self_model::reconcile_candidate_dependencies(&mut tx, &doc, at).await?;
        tx.commit().await?;
        return Err(fail("Sources changed; reload"));
    }
    if doc.revision != request.expected_revision {
        return Err(fail("Candidate workspace changed; reload"));
    }
    doc.revision += 1;
    match request.operation {
        Operation::DisputeConnection { node_id, details } => {
            if details.trim().is_empty() || details.len()>8192 || !doc.nodes.iter().any(|n|n.id==node_id && n.kind=="CONNECTION" && n.validity=="CURRENT") {return Err(fail("Live comparison and user denial required"));}
            // Denial of a relationship does not invalidate either user's raw source.
            let affected=invalidate(&mut doc,&[node_id.clone()],"USER_DISPUTED_RELATION",false,at);
            let event_id=new_node(&mut doc,"CORRECTION_EVENT",json!({"authority":"USER_CORRECTION","details":details,"affectedNodes":affected}),vec![],vec![node_id.clone()],at);
            doc.reviews.push(Review{event_id,target_id:node_id,candidate_version:None,event_type:"USER_CORRECTION_EVENT".into(),timestamp:at,resulting_state:"REVIEW_REQUIRED".into(),details:Some(details),affected_scope:None,affected_nodes:affected,evidence_state:"RELATION_DISPUTED".into(),independent_evidence:false,evidence_node_id:None});
        }
        Operation::Publish {
            nodes,
            candidate_node_id,
        } => publish(&mut doc, nodes, &candidate_node_id, &mut tx, at, false).await?,
        Operation::Review {
            candidate_id,
            version,
            action,
            details,
            retained_scope,
            changed_interpretation,
            correction_target,
        } => review(
            &mut doc,
            &candidate_id,
            version,
            &action,
            details,
            retained_scope,
            changed_interpretation,
            correction_target,
            at,
        )?,
        Operation::CorrectSource { source_id, details } => {
            let roots = doc
                .nodes
                .iter()
                .filter(|n| {
                    n.kind == "RAW_SOURCE"
                        && n.validity == "CURRENT"
                        && n.payload
                            .as_ref()
                            .and_then(|p| p.pointer("/raw/id"))
                            .and_then(Value::as_str)
                            == Some(source_id.as_str())
                })
                .map(|n| n.id.clone())
                .collect::<Vec<_>>();
            if roots.is_empty() || details.trim().is_empty() {
                return Err(fail("Source correction target/words required"));
            }
            let affected = invalidate(&mut doc, &roots, "USER_CORRECTION", false, at);
            let event_id = new_node(
                &mut doc,
                "CORRECTION_EVENT",
                json!({"authority":"USER_CORRECTION","details":details,"affectedNodes":affected}),
                vec![],
                roots.clone(),
                at,
            );
            doc.reviews.push(Review {
                event_id,
                target_id: roots[0].clone(),
                candidate_version: None,
                event_type: "USER_CORRECTION_EVENT".into(),
                timestamp: at,
                resulting_state: "REVIEW_REQUIRED".into(),
                details: Some(details),
                affected_scope: None,
                affected_nodes: affected,
                evidence_state: "CORRECTED_SOURCE".into(),
                independent_evidence: false,
                evidence_node_id: None,
            });
        }
    }
    store(&mut tx, &doc).await?;
    crate::historical_retrieval::reconcile_graph(&mut tx, &serde_json::to_value(&doc).map_err(|_|fail("Graph serialization failed"))?).await?;
    crate::self_model::reconcile_candidate_dependencies(&mut tx, &doc, at).await?;
    tx.commit().await?;
    Ok(doc)
}
#[tauri::command]
pub(crate) async fn load_candidate_workspace(
    database: State<'_, SharedSqlitePool>,
) -> Result<Workspace, String> {
    load(&database)
        .await
        .map_err(|_| "candidateStorageUnavailable".into())
}
#[tauri::command]
pub(crate) async fn apply_candidate_operation(
    database: State<'_, SharedSqlitePool>,
    request: Request,
) -> Result<Workspace, String> {
    apply(&database, request, now())
        .await
        .map_err(|_| "candidateOperationFailedReload".into())
}

#[cfg(test)]
#[path = "candidate_review_tests.rs"]
mod tests;

#[path = "candidate_discovery.rs"]
pub(crate) mod discovery;
