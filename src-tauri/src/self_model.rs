//! Explicitly authorized, temporal propositions. Never an independent evidence source.
//! Closed native operations own all writes. Versions are append-only except D020 erasure.
use crate::{
    candidate_review,
    persistence::{PersistenceError, SharedSqlitePool},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{Connection, Sqlite, Transaction};
use std::collections::HashSet;
use tauri::State;
#[path = "self_model_synthesis.rs"]
mod synthesis;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Evidence {
    source_id: String,
    origin: String,
    episode_id: String,
    reported_date: String,
    excerpt: Option<String>,
    semantic_node_id: String,
    raw_node_id: String,
    role: String,
    context: String,
    valid: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TemporalScope {
    pub(crate) from: String,
    pub(crate) through: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Proposal {
    id: String,
    version: i64,
    revision_type: String,
    statement: Option<String>,
    scope: String,
    temporal_scope: TemporalScope,
    assessment: String,
    status: String,
    candidate_id: Option<String>,
    candidate_version: Option<i64>,
    target_entry_id: Option<String>,
    target_version: Option<i64>,
    evidence: Vec<Evidence>,
    unknowns: Vec<String>,
    dependency_refs: Vec<String>,
    authored_source_refs: Vec<String>,
    created_at: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct EntryVersion {
    entry_id: String,
    version_id: String,
    version: i64,
    statement: Option<String>,
    scope: String,
    temporal_scope: TemporalScope,
    epistemic_status: String,
    lifecycle_status: String,
    evidence: Vec<Evidence>,
    source_candidate_refs: Vec<String>,
    authorization_id: String,
    created_at: i64,
    updated_at: i64,
    supersedes: Option<String>,
    superseded_by: Option<String>,
    related_entries: Vec<String>,
    dependency_refs: Vec<String>,
    authored_source_refs: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Authorization {
    id: String,
    proposal_id: String,
    proposal_version: i64,
    action: String,
    timestamp: i64,
    user_authored_text: Option<String>,
    authored_source_id: Option<String>,
    resulting_version_id: Option<String>,
    independent_evidence: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AuthoredSource {
    id: String,
    origin: String,
    text: Option<String>,
    timestamp: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Event {
    id: String,
    event_type: String,
    timestamp: i64,
    entry_ids: Vec<String>,
    source_id: Option<String>,
    details: Option<String>,
    resulting_state: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Relation {
    from: String,
    to: String,
    kind: String,
    authorization_id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Workspace {
    format: String,
    revision: i64,
    proposals: Vec<Proposal>,
    versions: Vec<EntryVersion>,
    authorizations: Vec<Authorization>,
    authored_sources: Vec<AuthoredSource>,
    events: Vec<Event>,
    relations: Vec<Relation>,
}
#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Operation {
    ProposeSynthesis { component_version_ids: Vec<String> },
    ProposeCandidate {
        candidate_id: String,
        candidate_version: i64,
        revision_type: String,
        target_entry_id: Option<String>,
    },
    ProposeDirect {
        entry_id: String,
        entry_version: i64,
        revision_type: String,
        statement: String,
        scope: String,
        temporal_scope: TemporalScope,
    },
    Decide {
        proposal_id: String,
        proposal_version: i64,
        action: String,
        edited_text: Option<String>,
    },
    DeleteAuthoredSource {
        source_id: String,
    },
    ResumeProposal {
        proposal_id: String,
        proposal_version: i64,
    },
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    expected_revision: i64,
    operation: Operation,
}
fn fail(s: &str) -> PersistenceError {
    PersistenceError::DataInconsistent(s.into())
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
fn words(s: &str) -> Result<(), PersistenceError> {
    if s.trim().is_empty() || s.len() > 16000 {
        Err(fail("Bounded nonempty text required"))
    } else {
        Ok(())
    }
}
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str, PersistenceError> {
    v[k].as_str().ok_or_else(|| fail("Missing source field"))
}
fn date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || b.iter()
            .enumerate()
            .any(|(i, c)| i != 4 && i != 7 && !c.is_ascii_digit())
    {
        return false;
    }
    let Ok(y) = s[..4].parse::<u32>() else {
        return false;
    };
    let Ok(m) = s[5..7].parse::<usize>() else {
        return false;
    };
    let Ok(d) = s[8..].parse::<u32>() else {
        return false;
    };
    if y == 0 || !(1..=12).contains(&m) {
        return false;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    d > 0 && d <= days[m - 1]
}
fn temporal(t: &TemporalScope) -> Result<(), PersistenceError> {
    if date(&t.from) && date(&t.through) && t.from <= t.through {
        Ok(())
    } else {
        Err(fail("Reported date range required"))
    }
}
fn latest<'a>(d: &'a Workspace, id: &str) -> Option<&'a EntryVersion> {
    d.versions
        .iter()
        .filter(|v| v.entry_id == id)
        .max_by_key(|v| v.version)
}
fn new_id(d: &Workspace, kind: &str) -> String {
    format!(
        "sm:{}:{}:{}",
        d.revision,
        kind,
        d.proposals.len()
            + d.versions.len()
            + d.authorizations.len()
            + d.events.len()
            + d.authored_sources.len()
    )
}
fn event(
    d: &mut Workspace,
    kind: &str,
    entries: Vec<String>,
    source: Option<String>,
    details: Option<String>,
    state: &str,
    at: i64,
) {
    d.events.push(Event {
        id: new_id(d, "event"),
        event_type: kind.into(),
        timestamp: at,
        entry_ids: entries,
        source_id: source,
        details,
        resulting_state: state.into(),
    });
}
pub(crate) async fn snapshot(
    tx: &mut Transaction<'_, Sqlite>,
) -> Result<Option<Workspace>, PersistenceError> {
    let schema: Option<String> =
        sqlx::query_scalar("SELECT value FROM app_metadata WHERE key='schema_version'")
            .fetch_optional(&mut **tx)
            .await?;
    let exists:i64=sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='self_model_revision_workspace' AND type='table'").fetch_one(&mut **tx).await?;
    if exists == 0 {
        return if matches!(schema.as_deref(), Some("9" | "10" | "11" | "12" | "13" | "14" | "15")) {
            Err(fail("Self Model migration missing"))
        } else {
            Ok(None)
        };
    }
    if !matches!(schema.as_deref(), Some("9" | "10" | "11" | "12" | "13" | "14" | "15")) {
        return Err(fail("Self Model schema mismatch"));
    }
    let row: Option<(i64, String)> =
        sqlx::query_as("SELECT revision,document FROM self_model_revision_workspace WHERE id=1")
            .fetch_optional(&mut **tx)
            .await?;
    let (revision, s) = row.ok_or_else(|| fail("Missing Self Model document"))?;
    let d: Workspace = serde_json::from_str(&s).map_err(|_| fail("Invalid Self Model document"))?;
    validate(&d)?;
    if d.revision != revision {
        return Err(fail("Revision mismatch"));
    }
    Ok(Some(d))
}
fn validate(d: &Workspace) -> Result<(), PersistenceError> {
    if d.format != "SM-v1" || d.revision < 0 || d.versions.len() + d.proposals.len() > 10000 {
        return Err(fail("Unsupported Self Model workspace"));
    }
    let mut ids = HashSet::new();
    for p in &d.proposals {
        if !ids.insert(p.id.as_str()) || p.version != 1 {
            return Err(fail("Proposal identity"));
        }
        temporal(&p.temporal_scope)?;
        if ![
            "PENDING",
            "AUTHORIZED",
            "REJECTED",
            "DEFERRED",
            "INVALIDATED",
        ]
        .contains(&p.status.as_str())
        {
            return Err(fail("Proposal status"));
        }
    }
    let mut keys = HashSet::new();
    for v in &d.versions {
        if !keys.insert((&v.entry_id, v.version))
            || v.version < 1
            || !ids.insert(v.version_id.as_str())
            || (v.version > 1 && !keys.contains(&(&v.entry_id, v.version - 1)))
        {
            return Err(fail("Entry history order"));
        }
        if ![
            "ACTIVE",
            "HISTORICAL",
            "SUPERSEDED",
            "RETIRED",
            "REVIEW_REQUIRED",
            "INVALIDATED",
        ]
        .contains(&v.lifecycle_status.as_str())
        {
            return Err(fail("Entry lifecycle"));
        }
        if !d.authorizations.iter().any(|a| {
            a.id == v.authorization_id
                && a.resulting_version_id.as_deref() == Some(&v.version_id)
                && ["AUTHORIZE", "EDIT_AND_AUTHORIZE"].contains(&a.action.as_str())
        }) {
            return Err(fail("Missing authorization"));
        }
        temporal(&v.temporal_scope)?;
        if v.lifecycle_status == "ACTIVE" && (v.statement.is_none() || !sufficient(d, v)) {
            return Err(fail("Active proposition without evidence"));
        }
    }
    for a in &d.authorizations {
        if !ids.insert(a.id.as_str())
            || a.independent_evidence
            || !d
                .proposals
                .iter()
                .any(|p| p.id == a.proposal_id && p.version == a.proposal_version)
            || ![
                "AUTHORIZE",
                "EDIT_AND_AUTHORIZE",
                "REJECT_REVISION",
                "DEFER_REVISION",
            ]
            .contains(&a.action.as_str())
        {
            return Err(fail("Authorization is not evidence"));
        }
        if let Some(s) = &a.authored_source_id {
            if !d
                .authored_sources
                .iter()
                .any(|x| &x.id == s && x.origin == "USER_AUTHORED_SELF_DESCRIPTION")
            {
                return Err(fail("Edited source missing"));
            }
        }
    }
    for s in &d.authored_sources {
        if !ids.insert(&s.id) || s.origin != "USER_AUTHORED_SELF_DESCRIPTION" {
            return Err(fail("User source origin"));
        }
    }
    for r in &d.relations {
        if !d.versions.iter().any(|v| v.version_id == r.from)
            || !d.versions.iter().any(|v| v.version_id == r.to)
            || ![
                "NARROWS",
                "SUPERSEDES",
                "COEXISTS_WITH",
                "RETIRES",
                "CORRECTS",
            ]
            .contains(&r.kind.as_str())
            || !d.authorizations.iter().any(|a| a.id == r.authorization_id)
        {
            return Err(fail("Temporal relation invalid"));
        }
    }
    Ok(())
}
async fn store(tx: &mut Transaction<'_, Sqlite>, d: &Workspace) -> Result<(), PersistenceError> {
    validate(d)?;
    let result =
        sqlx::query("UPDATE self_model_revision_workspace SET revision=?,document=? WHERE id=1")
            .bind(d.revision)
            .bind(serde_json::to_string(d).map_err(|_| fail("Serialization"))?)
            .execute(&mut **tx)
            .await?;
    if result.rows_affected() != 1 {
        return Err(fail("Self Model store missing"));
    }
    Ok(())
}
fn sufficient(d: &Workspace, v: &EntryVersion) -> bool {
    if v.authored_source_refs.iter().any(|id| {
        d.authored_sources
            .iter()
            .any(|s| &s.id == id && s.text.is_some())
    }) {
        return true;
    }
    v.evidence
        .iter()
        .filter(|e| e.valid && e.role == "SUPPORTING" && e.origin == "USER_VOLUNTEERED")
        .map(|e| &e.episode_id)
        .collect::<HashSet<_>>()
        .len()
        >= 2
}
fn basis(
    cr: &candidate_review::Workspace,
    id: &str,
    version: i64,
) -> Result<Proposal, PersistenceError> {
    // CR snapshot has already passed the native DAG/provenance/source validator.
    let j = serde_json::to_value(cr).map_err(|_| fail("Candidate projection"))?;
    let latest = j["versions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["candidateId"] == id)
        .max_by_key(|v| v["version"].as_i64().unwrap_or(0))
        .ok_or_else(|| fail("Candidate absent"))?;
    if latest["version"] != version
        || latest["lifecycle"] != "ACCEPTED"
        || latest["validity"] != "CURRENT"
    {
        return Err(fail("Accepted current Candidate required"));
    }
    let c = &latest["content"];
    if candidate_review::discovery::is_discovery(c) { return Err(fail("Provisional discovery requires source review; not a durable proposition")); }
    if candidate_review::discovery::is_discovery(c) { return Err(fail("Provisional discovery requires source review; not a durable proposition")); }
    candidate_review::support_episodes(cr, c)?;
    let nodes = j["nodes"].as_array().unwrap();
    let reason = nodes
        .iter()
        .find(|n| n["id"] == c["reasoningProposalId"] && n["validity"] == "CURRENT")
        .ok_or_else(|| fail("Reasoning absent"))?;
    let r = &reason["payload"];
    let set_node = nodes
        .iter()
        .find(|n| n["id"] == r["evidenceSetId"] && n["validity"] == "CURRENT")
        .ok_or_else(|| fail("Evidence absent"))?;
    let set = &set_node["payload"];
    if r["temporalOrderComplete"] != true
        || !c["unknowns"].as_array().is_some_and(Vec::is_empty)
        || !c["counterevidence"].as_array().is_some_and(Vec::is_empty)
        || !c["contextDifferences"]
            .as_array()
            .is_some_and(Vec::is_empty)
    {
        return Err(fail(
            "Insufficient longitudinal evidence or unresolved conflict",
        ));
    }
    let mut evidence = vec![];
    for e in set["entries"]
        .as_array()
        .ok_or_else(|| fail("Evidence items required"))?
    {
        let s = &e["source"];
        let sid = text(s, "sourceId")?;
        let raw = nodes
            .iter()
            .find(|n| {
                n["kind"] == "RAW_SOURCE"
                    && n["payload"]["raw"]["id"] == sid
                    && n["validity"] == "CURRENT"
            })
            .ok_or_else(|| fail("Raw linkage"))?;
        let sem = nodes
            .iter()
            .find(|n| {
                n["kind"] == "SEMANTIC_PROPOSAL"
                    && n["id"] == s["semanticNodeId"]
                    && n["payload"]["sourceId"] == sid
                    && n["validity"] == "CURRENT"
            })
            .ok_or_else(|| fail("Semantic linkage"))?;
        let items = s["items"].as_array().ok_or_else(|| fail("Source items"))?;
        if s["sourceId"] == set["currentSourceId"]
            && !items.iter().any(|i| {
                ["reflection", "thought", "decision", "reason", "explicitBelief", "opinion", "value"]
                    .contains(&i["kind"].as_str().unwrap_or(""))
            })
        {
            return Err(fail("TEMPORARY_STATE"));
        }
        let date = text(&s["reportedTime"], "isoDate")?.to_string();
        if !self::date(&date) {
            return Err(fail("Reported chronology required"));
        }
        let time_excerpt = text(&s["reportedTime"], "excerpt")?;
        if !text(&s["raw"], "text")?.contains(time_excerpt) || !time_excerpt.contains(&date) {
            return Err(fail(
                "Reported ISO date must be source-linked, not capture time",
            ));
        }
        // A linked clarification can supply reviewed wording, but is not a new
        // independent episode. Its RAW_SOURCE parent dependency remains in CR-v1.
        if s["origin"]=="USER_CLARIFICATION" { continue; }
        evidence.push(Evidence {
            source_id: sid.into(),
            origin: text(s, "origin")?.into(),
            episode_id: text(s, "episodeId")?.into(),
            reported_date: date,
            excerpt: Some(
                items
                    .iter()
                    .map(|i| i["support"]["excerpt"].as_str().unwrap_or(""))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            raw_node_id: text(raw, "id")?.into(),
            semantic_node_id: text(sem, "id")?.into(),
            role: text(e, "role")?.into(),
            context: text(e, "context")?.into(),
            valid: true,
        });
    }
    let mut dates = evidence
        .iter()
        .map(|e| e.reported_date.clone())
        .collect::<Vec<_>>();
    dates.sort();
    let t = TemporalScope {
        from: dates
            .first()
            .ok_or_else(|| fail("Evidence absent"))?
            .clone(),
        through: dates.last().unwrap().clone(),
    };
    temporal(&t)?;
    Ok(Proposal {
        id: String::new(),
        version: 1,
        revision_type: "ADD".into(),
        statement: Some(text(c, "statement")?.into()),
        scope: text(&c["scope"], "context")?.into(),
        temporal_scope: t,
        assessment: "CONTEXT_SPECIFIC_CHANGE_NOT_ESTABLISHED".into(),
        status: "PENDING".into(),
        candidate_id: Some(id.into()),
        candidate_version: Some(version),
        target_entry_id: None,
        target_version: None,
        evidence,
        unknowns: vec!["Selected experiences only; unexamined history may differ.".into()],
        dependency_refs: vec![
            id.into(),
            text(reason, "id")?.into(),
            text(set_node, "id")?.into(),
        ],
        authored_source_refs: vec![],
        created_at: 0,
    })
}
fn revision_type(s: &str) -> Result<(), PersistenceError> {
    if ["ADD", "NARROW", "SUPERSEDE", "RETIRE", "CORRECT"].contains(&s) {
        Ok(())
    } else {
        Err(fail("Unknown revision type"))
    }
}
fn propose(
    d: &mut Workspace,
    cr: &candidate_review::Workspace,
    op: Operation,
    at: i64,
) -> Result<(), PersistenceError> {
    let mut p = match op {
        Operation::ProposeSynthesis { component_version_ids } => {
            synthesis::proposal(d, &component_version_ids, at)?
        },
        Operation::ProposeCandidate {
            candidate_id,
            candidate_version,
            revision_type: kind,
            target_entry_id,
        } => {
            revision_type(&kind)?;
            let mut p = basis(cr, &candidate_id, candidate_version)?;
            if d.proposals.iter().any(|q| {
                q.candidate_id == Some(candidate_id.clone())
                    && q.candidate_version == Some(candidate_version)
                    && q.status != "INVALIDATED"
                    && q.revision_type == kind
                    && q.target_entry_id == target_entry_id
            }) {
                return Err(fail("Proposal already exists"));
            }
            if kind == "ADD" && target_entry_id.is_some()
                || kind != "ADD" && target_entry_id.is_none()
            {
                return Err(fail("Explicit revision target required"));
            }
            if let Some(id) = &target_entry_id {
                let v = latest(d, id).ok_or_else(|| fail("Entry absent"))?;
                if !["ACTIVE", "REVIEW_REQUIRED"].contains(&v.lifecycle_status.as_str()) {
                    return Err(fail("Entry not revisable"));
                }
                // No automatic personality-change claim. Candidate remains context scoped.
                if kind == "SUPERSEDE" && p.temporal_scope.from <= v.temporal_scope.through {
                    return Err(fail("CHANGE_NOT_ESTABLISHED"));
                }
                if kind == "NARROW" && p.scope == v.scope {
                    return Err(fail("Narrow scope must be explicitly different"));
                }
                p.target_version = Some(v.version);
                p.target_entry_id = Some(id.clone());
            }
            p.revision_type = kind;
            p
        }
        Operation::ProposeDirect {
            entry_id,
            entry_version,
            revision_type: kind,
            statement,
            scope,
            temporal_scope,
        } => {
            revision_type(&kind)?;
            if kind == "ADD" {
                return Err(fail("Direct revision needs existing entry"));
            }
            words(&statement)?;
            words(&scope)?;
            temporal(&temporal_scope)?;
            let v = latest(d, &entry_id)
                .ok_or_else(|| fail("Entry absent"))?
                .clone();
            if v.version != entry_version {
                return Err(fail("Entry changed"));
            }
            if kind == "NARROW" && scope == v.scope {
                return Err(fail("Explicit narrower scope required"));
            }
            // A correction immediately withdraws reliance, even when authorization is deferred.
            if kind == "CORRECT" {
                for x in &mut d.versions {
                    if x.entry_id == entry_id && x.lifecycle_status == "ACTIVE" {
                        x.lifecycle_status = "REVIEW_REQUIRED".into();
                        x.updated_at = at;
                    }
                }
                event(
                    d,
                    "SELF_MODEL_CORRECTION_EVENT",
                    vec![entry_id.clone()],
                    None,
                    Some(statement.clone()),
                    "REVIEW_REQUIRED",
                    at,
                );
            }
            Proposal {
                id: String::new(),
                version: 1,
                revision_type: kind,
                statement: Some(statement),
                scope,
                temporal_scope,
                assessment: "USER_AUTHORED_REVISION_NOT_VERIFIED_PATTERN".into(),
                status: "PENDING".into(),
                candidate_id: None,
                candidate_version: None,
                target_entry_id: Some(entry_id),
                target_version: Some(entry_version),
                evidence: v.evidence,
                unknowns: vec![
                    "User-authored self-description; not independently verified.".into(),
                ],
                dependency_refs: v.dependency_refs,
                authored_source_refs: v.authored_source_refs,
                created_at: at,
            }
        }
        _ => return Err(fail("Wrong operation")),
    };
    p.id = new_id(d, "proposal");
    p.created_at = at;
    d.proposals.push(p);
    Ok(())
}
fn decide(
    d: &mut Workspace,
    cr: &candidate_review::Workspace,
    id: &str,
    pv: i64,
    action: &str,
    edited: Option<String>,
    at: i64,
) -> Result<(), PersistenceError> {
    let index = d
        .proposals
        .iter()
        .position(|p| p.id == id && p.version == pv && p.status == "PENDING")
        .ok_or_else(|| fail("Pending proposal required"))?;
    let p = d.proposals[index].clone();
    if ![
        "AUTHORIZE",
        "EDIT_AND_AUTHORIZE",
        "REJECT_REVISION",
        "DEFER_REVISION",
    ]
    .contains(&action)
    {
        return Err(fail("Explicit authorization action required"));
    }
    if action != "EDIT_AND_AUTHORIZE" && edited.is_some() {
        return Err(fail("Text requires edit authorization"));
    }
    let mut auth = Authorization {
        id: new_id(d, "authorization"),
        proposal_id: p.id.clone(),
        proposal_version: pv,
        action: action.into(),
        timestamp: at,
        user_authored_text: None,
        authored_source_id: None,
        resulting_version_id: None,
        independent_evidence: false,
    };
    if ["REJECT_REVISION", "DEFER_REVISION"].contains(&action) {
        d.proposals[index].status = if action == "REJECT_REVISION" {
            "REJECTED"
        } else {
            "DEFERRED"
        }
        .into();
        d.authorizations.push(auth);
        return Ok(());
    }
    if let Some(cid) = &p.candidate_id {
        basis(cr, cid, p.candidate_version.unwrap())?;
    }
    let mut statement = p
        .statement
        .clone()
        .ok_or_else(|| fail("Proposal content erased"))?;
    let mut authored_refs = p.authored_source_refs.clone();
    if p.assessment == synthesis::ASSESSMENT && !synthesis::fresh(d, &p.dependency_refs) { return Err(fail("Composition changed; review again")); }
    let direct = p.candidate_id.is_none() && p.assessment != synthesis::ASSESSMENT;
    if action == "EDIT_AND_AUTHORIZE" || (direct && p.revision_type != "RETIRE") {
        if action == "EDIT_AND_AUTHORIZE" {
            statement = edited.ok_or_else(|| fail("Edited text required"))?;
        }
        words(&statement)?;
        let sid = new_id(d, "authored-source");
        d.authored_sources.push(AuthoredSource {
            id: sid.clone(),
            origin: "USER_AUTHORED_SELF_DESCRIPTION".into(),
            text: Some(statement.clone()),
            timestamp: at,
        });
        auth.user_authored_text = Some(statement.clone());
        auth.authored_source_id = Some(sid.clone());
        authored_refs = vec![sid];
    }
    let old = if let Some(eid) = &p.target_entry_id {
        let v = latest(d, eid).ok_or_else(|| fail("Target absent"))?.clone();
        if Some(v.version) != p.target_version {
            return Err(fail("Target changed"));
        }
        Some(v)
    } else {
        None
    };
    let eid = old
        .as_ref()
        .map(|v| v.entry_id.clone())
        .unwrap_or_else(|| new_id(d, "entry"));
    let version = old.as_ref().map(|v| v.version + 1).unwrap_or(1);
    let vid = format!("{}:v{}", eid, version);
    let status = if p.revision_type == "RETIRE" {
        "RETIRED"
    } else {
        "ACTIVE"
    };
    let v = EntryVersion {
        entry_id: eid.clone(),
        version_id: vid.clone(),
        version,
        statement: Some(statement),
        scope: p.scope.clone(),
        temporal_scope: p.temporal_scope.clone(),
        epistemic_status: if !authored_refs.is_empty() {
            "USER_AUTHORED_UNVERIFIED"
        } else {
            "AUTHORIZED_CONTEXT_LIMITED_PROPOSITION"
        }
        .into(),
        lifecycle_status: status.into(),
        evidence: p.evidence.clone(),
        source_candidate_refs: p.candidate_id.clone().into_iter().collect(),
        authorization_id: auth.id.clone(),
        created_at: at,
        updated_at: at,
        supersedes: old.as_ref().map(|v| v.version_id.clone()),
        superseded_by: None,
        related_entries: vec![],
        dependency_refs: p.dependency_refs.clone(),
        authored_source_refs: authored_refs,
    };
    if status == "ACTIVE" && !sufficient(d, &v) {
        return Err(fail("Insufficient independent support"));
    }
    if let Some(old) = old {
        let stored = d
            .versions
            .iter_mut()
            .find(|v| v.version_id == old.version_id)
            .unwrap();
        stored.lifecycle_status = match p.revision_type.as_str() {
            "RETIRE" => "HISTORICAL",
            "CORRECT" => "INVALIDATED",
            _ => "SUPERSEDED",
        }
        .into();
        stored.superseded_by = Some(vid.clone());
        stored.updated_at = at;
        let kind = match p.revision_type.as_str() {
            "NARROW" => "NARROWS",
            "RETIRE" => "RETIRES",
            "CORRECT" => "CORRECTS",
            _ => "SUPERSEDES",
        };
        d.relations.push(Relation {
            from: old.version_id,
            to: vid.clone(),
            kind: kind.into(),
            authorization_id: auth.id.clone(),
        });
    } else {
        // Entries with distinct scopes/periods coexist. No implicit replacement.
        for old in d.versions.iter().filter(|v| v.lifecycle_status == "ACTIVE") {
            d.relations.push(Relation {
                from: old.version_id.clone(),
                to: vid.clone(),
                kind: "COEXISTS_WITH".into(),
                authorization_id: auth.id.clone(),
            });
        }
    }
    auth.resulting_version_id = Some(vid);
    d.authorizations.push(auth);
    d.versions.push(v);
    d.proposals[index].status = "AUTHORIZED".into();
    event(d, "AUTHORIZED_REVISION", vec![eid], None, None, status, at);
    Ok(())
}
/// Corrections invalidate reliance without treating old Candidate content as fresh proof.
pub(crate) async fn reconcile_candidate_dependencies(
    tx: &mut Transaction<'_, Sqlite>,
    cr: &candidate_review::Workspace,
    at: i64,
) -> Result<(), PersistenceError> {
    let Some(mut d) = snapshot(tx).await? else {
        return Ok(());
    };
    let j = serde_json::to_value(cr).map_err(|_| fail("Candidate projection"))?;
    let nodes = j["nodes"].as_array().unwrap();
    let mut changed = vec![];
    let mut validity_changed = false;
    let component_ids: HashSet<_> = d.versions.iter().map(|v| v.version_id.clone()).collect();
    for v in &mut d.versions {
        let bad = v.dependency_refs.iter().any(|id| {
            !component_ids.contains(id) && !nodes.iter().any(|n| {
                n["id"] == *id
                    && (n["validity"] == "CURRENT" || n["invalidatedBy"] == "SOURCE_DELETED")
            })
        });
        let independently_authored = v.authored_source_refs.iter().any(|id| {
            d.authored_sources
                .iter()
                .any(|s| &s.id == id && s.text.is_some())
        });
        if bad && v.lifecycle_status == "ACTIVE" && !independently_authored {
            v.lifecycle_status = "REVIEW_REQUIRED".into();
            v.updated_at = at;
            changed.push(v.entry_id.clone());
        }
        for e in &mut v.evidence {
            if e.valid
                && !nodes
                    .iter()
                    .any(|n| n["id"] == e.semantic_node_id && n["validity"] == "CURRENT")
            {
                e.valid = false;
                validity_changed = true;
            }
        }
    }
    for p in &mut d.proposals {
        if p.candidate_id.is_some()
            && p.status == "PENDING"
            && p.dependency_refs.iter().any(|id| {
                !nodes
                    .iter()
                    .any(|n| n["id"] == *id && n["validity"] == "CURRENT")
            })
        {
            p.status = "INVALIDATED".into();
            changed.push(p.id.clone());
        }
    }
    let synthesis_changed = synthesis::reconcile(&mut d, at);
    if !changed.is_empty() || validity_changed || synthesis_changed {
        d.revision += 1;
        event(
            &mut d,
            "DEPENDENCY_CORRECTION",
            changed,
            None,
            None,
            "REVIEW_REQUIRED",
            at,
        );
        store(tx, &d).await?;
    }
    Ok(())
}
/// D020: remove all reconstructable source-derived text, including historical versions.
pub(crate) async fn purge_source(
    tx: &mut Transaction<'_, Sqlite>,
    sid: &str,
) -> Result<(), PersistenceError> {
    let Some(mut d) = snapshot(tx).await? else {
        return Ok(());
    };
    let clarifications = candidate_review::deleted_clarification_dependencies(tx, sid).await?;
    let clarification_loss = |refs: &[String], candidates: &[String], statement: Option<&str>| {
        let mut hit = false;
        let mut copied = false;
        for (dependencies, excerpts) in &clarifications {
            if refs.iter().chain(candidates).any(|id| dependencies.contains(id)) {
                hit = true;
                copied |= statement.is_some_and(|words| excerpts.iter().any(|excerpt| words.contains(excerpt)));
            }
        }
        (hit, copied)
    };
    let at = now();
    let mut affected = vec![];
    let mut proposal_changed = false;
    // A statement bound to the deleted source is unsafe even if other evidence survives.
    // A separately user-authored description is an independent source, not authorization.
    let mut unsafe_versions = HashSet::new();
    let mut erased_proposals = HashSet::new();
    for p in &mut d.proposals {
        let (clarification_hit, copied_clarification) =
            clarification_loss(&p.dependency_refs, p.candidate_id.as_slice(), p.statement.as_deref());
        let hit = clarification_hit || p.evidence.iter().any(|e| e.source_id == sid);
        if !hit {
            continue;
        }
        proposal_changed = true;
        let statement_tied = copied_clarification || p.evidence.iter().any(|e| {
            e.source_id == sid
                && e.excerpt
                    .as_ref()
                    .is_some_and(|x| p.statement.as_ref().is_some_and(|s| x.contains(s)))
        });
        p.evidence.retain(|e| e.source_id != sid);
        // Free-text scope/unknowns may paraphrase a deleted source. They have no
        // independently grounded span, so retain only content-free audit identity.
        p.scope.clear();
        p.unknowns.clear();
        if statement_tied || p.candidate_id.is_none() {
            p.statement = None;
            p.scope = String::new();
            p.unknowns.clear();
            erased_proposals.insert(p.id.clone());
        }
        p.status = "INVALIDATED".into();
    }
    for v in &mut d.versions {
        let (clarification_hit, copied_clarification) =
            clarification_loss(&v.dependency_refs, &v.source_candidate_refs, v.statement.as_deref());
        if !clarification_hit && !v.evidence.iter().any(|e| e.source_id == sid) {
            continue;
        }
        let tied = copied_clarification || v.evidence.iter().any(|e| {
            e.source_id == sid
                && e.excerpt
                    .as_ref()
                    .is_some_and(|x| v.statement.as_ref().is_some_and(|s| x.contains(s)))
        });
        v.evidence.retain(|e| e.source_id != sid);
        // D020 permits redaction of historical content. A generic evidence-bound
        // scope cannot retain source-specific context. The claim remains unchanged
        // only when its exact quoted source (or independent authored source) survives.
        v.scope = "CONTEXT_OF_SURVIVING_CITED_EXPERIENCES".into();
        v.updated_at = at;
        affected.push(v.entry_id.clone());
        if tied && v.authored_source_refs.is_empty() {
            unsafe_versions.insert(v.version_id.clone());
        }
    }
    for v in &mut d.versions {
        if unsafe_versions.contains(&v.version_id) {
            v.statement = None;
            v.scope = String::new();
            v.evidence.iter_mut().for_each(|e| e.excerpt = None);
            v.lifecycle_status = "INVALIDATED".into();
        } else if affected.contains(&v.entry_id) && v.lifecycle_status == "ACTIVE" {
            // Recompute against surviving independent sources, not stale aggregate Candidate.
            let authored = v.authored_source_refs.iter().any(|id| {
                d.authored_sources
                    .iter()
                    .any(|s| &s.id == id && s.text.is_some())
            });
            let enough = authored
                || v.evidence
                    .iter()
                    .filter(|e| e.valid && e.role == "SUPPORTING" && e.origin == "USER_VOLUNTEERED")
                    .map(|e| &e.episode_id)
                    .collect::<HashSet<_>>()
                    .len()
                    >= 2;
            if !enough {
                v.lifecycle_status = "REVIEW_REQUIRED".into();
            }
        }
    }
    // Notes may describe deleted specifics. Content-free event metadata is sufficient.
    for ev in &mut d.events {
        if ev.entry_ids.iter().any(|id| affected.contains(id)) {
            ev.details = None;
        }
    }
    for a in &mut d.authorizations {
        if erased_proposals.contains(&a.proposal_id) && a.authored_source_id.is_none() {
            a.user_authored_text = None;
        }
    }
    if !affected.is_empty() || proposal_changed {
        d.revision += 1;
        event(
            &mut d,
            "SOURCE_DELETED_EVIDENCE_RECOMPUTED",
            affected,
            Some(sid.into()),
            None,
            "RECOMPUTED",
            at,
        );
        store(tx, &d).await?;
    }
    Ok(())
}
fn delete_authored_source(d: &mut Workspace, id: &str, at: i64) -> Result<(), PersistenceError> {
    let source = d
        .authored_sources
        .iter_mut()
        .find(|s| s.id == id && s.text.is_some())
        .ok_or_else(|| fail("User description source absent"))?;
    source.text = None;
    let mut entries = vec![];
    for a in &mut d.authorizations {
        if a.authored_source_id.as_deref() == Some(id) {
            a.user_authored_text = None;
        }
    }
    for v in &mut d.versions {
        if v.authored_source_refs.iter().any(|s| s == id) {
            v.statement = None;
            v.scope.clear();
            v.evidence.iter_mut().for_each(|e| e.excerpt = None);
            v.lifecycle_status = "INVALIDATED".into();
            v.updated_at = at;
            entries.push(v.entry_id.clone());
        }
    }
    // Direct draft/correction words can duplicate this independently written source.
    for p in &mut d.proposals {
        if p.authored_source_refs.iter().any(|s| s == id)
            || p.target_entry_id
                .as_ref()
                .is_some_and(|e| entries.contains(e))
        {
            p.statement = None;
            p.scope.clear();
            p.unknowns.clear();
            p.status = "INVALIDATED".into();
        }
    }
    for e in &mut d.events {
        if e.entry_ids.iter().any(|i| entries.contains(i)) {
            e.details = None;
        }
    }
    event(
        d,
        "USER_DESCRIPTION_DELETED",
        entries,
        Some(id.into()),
        None,
        "INVALIDATED",
        at,
    );
    Ok(())
}
async fn synchronize(
    tx: &mut Transaction<'_, Sqlite>,
    at: i64,
) -> Result<candidate_review::Workspace, PersistenceError> {
    let mut cr = candidate_review::snapshot(tx)
        .await?
        .ok_or_else(|| fail("Candidate store required"))?;
    candidate_review::reconcile(tx, &mut cr, at).await?;
    reconcile_candidate_dependencies(tx, &cr, at).await?;
    // Reconcile raw availability before any proposal/authorization; no saved user DB is opened by tests.
    let d = snapshot(tx)
        .await?
        .ok_or_else(|| fail("Self Model migration required"))?;
    let sources = d
        .versions
        .iter()
        .flat_map(|v| v.evidence.iter())
        .chain(d.proposals.iter().flat_map(|p| p.evidence.iter()))
        .map(|e| e.source_id.clone())
        .collect::<HashSet<_>>();
    for sid in sources {
        let exists: i64 = sqlx::query_scalar("SELECT count(*) FROM raw_user_turns WHERE id=?")
            .bind(&sid)
            .fetch_one(&mut **tx)
            .await?;
        if exists == 0 {
            purge_source(tx, &sid).await?;
        }
    }
    // Candidate graph changes are propagated by its native transaction. Independent surviving
    // evidence after deletion must not be invalidated solely by a purged aggregate node.
    let _ = at;
    Ok(cr)
}
pub(crate) async fn load(db: &SharedSqlitePool) -> Result<Workspace, PersistenceError> {
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    synchronize(&mut tx, now()).await?;
    let d = snapshot(&mut tx)
        .await?
        .ok_or_else(|| fail("Migration9 required"))?;
    tx.commit().await?;
    Ok(d)
}
pub(crate) async fn apply(
    db: &SharedSqlitePool,
    request: Request,
    at: i64,
) -> Result<Workspace, PersistenceError> {
    let mut c = db.acquire_verified_connection().await?;
    let mut tx = (**c.connection()).begin_with("BEGIN IMMEDIATE").await?;
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(&mut *tx)
        .await?;
    if subjects != 1 {
        return Err(fail("Single SelfSubject required"));
    }
    let cr = synchronize(&mut tx, at).await?;
    let mut d = snapshot(&mut tx).await?.unwrap();
    if d.revision != request.expected_revision {
        tx.commit().await?;
        return Err(fail("Self Model changed; reload"));
    }
    d.revision += 1;
    match request.operation {
        Operation::Decide {
            proposal_id,
            proposal_version,
            action,
            edited_text,
        } => decide(
            &mut d,
            &cr,
            &proposal_id,
            proposal_version,
            &action,
            edited_text,
            at,
        )?,
        Operation::DeleteAuthoredSource { source_id } => {
            delete_authored_source(&mut d, &source_id, at)?;
            crate::beta_loop::purge_authored_feedback(&mut tx,&source_id).await?;
        }
        Operation::ResumeProposal {
            proposal_id,
            proposal_version,
        } => {
            let i = d
                .proposals
                .iter()
                .position(|p| {
                    p.id == proposal_id && p.version == proposal_version && p.status == "DEFERRED"
                })
                .ok_or_else(|| fail("Deferred proposal required"))?;
            let p = &d.proposals[i];
            if let Some(id) = &p.candidate_id {
                basis(&cr, id, p.candidate_version.unwrap())?;
            }
            if let Some(id) = &p.target_entry_id {
                if latest(&d, id).map(|v| v.version) != p.target_version {
                    return Err(fail("Target changed"));
                }
            }
            d.proposals[i].status = "PENDING".into();
            event(
                &mut d,
                "USER_RESUMED_REVISION",
                vec![],
                None,
                None,
                "PENDING",
                at,
            );
        }
        op => propose(&mut d, &cr, op, at)?,
    }
    synthesis::reconcile(&mut d, at);
    store(&mut tx, &d).await?;
    tx.commit().await?;
    Ok(d)
}
#[tauri::command]
pub(crate) async fn load_self_model_workspace(
    database: State<'_, SharedSqlitePool>,
) -> Result<Workspace, String> {
    load(&database)
        .await
        .map_err(|_| "selfModelStorageUnavailable".into())
}
#[tauri::command]
pub(crate) async fn apply_self_model_operation(
    database: State<'_, SharedSqlitePool>,
    request: Request,
) -> Result<Workspace, String> {
    apply(&database, request, now())
        .await
        .map_err(|_| "selfModelOperationFailedReload".into())
}
#[cfg(test)]
#[path = "self_model_tests.rs"]
mod tests;
