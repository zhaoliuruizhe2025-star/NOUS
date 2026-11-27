//! Read-only relation candidates over existing source/version services. No model calls.
#[cfg(any(test, feature = "isolated-qa"))]
use crate::{historical_retrieval as history, persistence::SharedSqlitePool};
use serde::{Deserialize, Serialize};
#[cfg(any(test, feature = "isolated-qa"))]
use serde_json::json;
use serde_json::Value;
#[cfg(feature = "isolated-qa")]
use tauri::State;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Proposition {
    pub source_id: String,
    pub revision: i64,
    pub item_id: String,
    pub excerpt: String,
    pub content: String,
    pub recorded_at_ms: Option<i64>,
    pub source_origin: Option<String>,
    pub attribution: String,
    pub modality: String,
    pub temporal_scope: Option<String>,
    pub proposition_key: Option<String>,
    pub stance: Option<String>,
    pub context: Option<String>,
    pub event_at: Option<String>,
    pub revises: Option<String>,
    pub topic: Option<String>,
    pub authority: String,
    pub unknown: Vec<String>,
}
fn field(v: &Value, k: &str) -> Option<String> {
    v[k].as_str()
        .filter(|s| !s.trim().is_empty() && *s != "unknown")
        .map(str::to_owned)
}
pub(crate) fn represent(h: &Value, annotations: &[Value]) -> Vec<Proposition> {
    let id = h["source"]["raw"]["id"].as_str().unwrap_or("");
    let raw = h["source"]["raw"]["text"].as_str().unwrap_or("");
    let Some(revision) = h["semanticRevision"].as_i64() else {
        return vec![];
    };
    let wire = &h["semantic"]["wire"];
    if id.is_empty()
        || wire["sourceTurnId"] != id
        || wire["recommendedInteractionAction"] == "STOP_OR_LIMIT"
    {
        return vec![];
    }
    wire["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| {
            let item_id = i["id"].as_str()?;
            let excerpt = i["support"]["excerpt"].as_str()?;
            if excerpt.is_empty() || !raw.contains(excerpt) || i["support"]["sourceTurnId"] != id {
                return None;
            }
            let annotation = annotations.iter().find(|a| {
                a["id"] == id && a["semanticRevision"] == revision && a["itemId"] == item_id
            });
            let a = annotation.unwrap_or(&Value::Null);
            let unknown = [
                ("proposition", "PROPOSITION_IDENTITY"),
                ("stance", "STANCE"),
                ("context", "CONDITIONS"),
                ("eventAt", "EVENT_TIME"),
            ]
            .into_iter()
            .filter(|(k, _)| field(a, k).is_none())
            .map(|(_, k)| k.into())
            .collect();
            Some(Proposition {
                source_id: id.into(),
                revision,
                item_id: item_id.into(),
                excerpt: excerpt.into(),
                content: i["meaning"].as_str()?.into(),
                recorded_at_ms: h["source"]["raw"]["submittedAtMs"].as_i64(),
                source_origin: field(&h["source"], "origin"),
                attribution: i["perspective"].as_str()?.into(),
                modality: i["modality"].as_str()?.into(),
                temporal_scope: field(i, "temporalScope"),
                proposition_key: field(a, "proposition"),
                stance: field(a, "stance"),
                context: field(a, "context"),
                event_at: field(a, "eventAt"),
                revises: field(a, "revises"),
                topic: field(a, "topic"),
                authority: if annotation.is_some() {
                    "REVIEWED_SYNTHETIC_SOURCE_BOUND"
                } else {
                    "EXISTING_SEMANTIC_PROPOSAL"
                }
                .into(),
                unknown,
            })
        })
        .collect()
}

/// Equality of text is deliberately not a proposition identity proof.
#[cfg(any(test, feature = "isolated-qa"))]
pub(crate) fn classify(a: &Proposition, b: &Proposition) -> (&'static str, &'static str) {
    if a.attribution != "user" || b.attribution != "user" {
        return ("NO_RELIABLE_RELATION", "ATTRIBUTION_NOT_USER");
    }
    if !["reported", "negated"].contains(&a.modality.as_str())
        || !["reported", "negated"].contains(&b.modality.as_str())
    {
        return ("NO_RELIABLE_RELATION", "MODALITY_UNRESOLVED");
    }
    if a.proposition_key.is_none() || a.proposition_key != b.proposition_key {
        return if a.topic.is_some() && a.topic == b.topic {
            ("SAME_TOPIC_RELATION_UNKNOWN", "TOPIC_IS_NOT_ENTAILMENT")
        } else {
            ("NO_RELIABLE_RELATION", "PROPOSITION_IDENTITY_UNKNOWN")
        };
    }
    if a.context.is_none() || b.context.is_none() {
        return ("NO_RELIABLE_RELATION", "CONDITIONS_UNKNOWN");
    }
    if a.context != b.context {
        return ("DIFFERENT_CONTEXT", "CONDITIONS_DIFFER");
    }
    let date = |p: &Proposition| {
        p.event_at
            .as_deref()
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
    };
    let (Some(earlier), Some(later)) = (date(a), date(b)) else {
        return ("NO_RELIABLE_RELATION", "EVENT_ORDER_UNKNOWN");
    };
    if earlier >= later {
        return ("NO_RELIABLE_RELATION", "EVENT_ORDER_UNKNOWN");
    }
    if a.stance.is_none() || b.stance.is_none() {
        return ("NO_RELIABLE_RELATION", "STANCE_UNKNOWN");
    }
    if a.modality != b.modality {
        return ("NO_RELIABLE_RELATION", "NEGATION_SCOPE_UNKNOWN");
    }
    if b.revises.as_deref() == Some(a.source_id.as_str()) && a.stance != b.stance {
        return ("EXPLICIT_REVISION", "SOURCE_BOUND_REVISION");
    }
    if a.stance == b.stance && a.modality == b.modality {
        return ("CONTINUATION", "SCOPED_STANCE_CONTINUES");
    }
    // Different known stances are a review opportunity, never a current contradiction.
    (
        "POSSIBLE_TENSION",
        "DIFFERENT_SCOPED_STANCES_NOT_CURRENT_CONTRADICTION",
    )
}

#[cfg(any(test, feature = "isolated-qa"))]
pub(crate) async fn discover(db: &SharedSqlitePool) -> Result<Value, String> {
    let fail = || "TASK055_SOURCE_UNAVAILABLE".to_string();
    let reviewed = crate::mind_mirror_research::load(db).await?;
    let annotations = reviewed["sources"].as_array().ok_or_else(fail)?;
    // Empty QA has no subject yet; don't bootstrap a subject in a read operation.
    let owners: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(db.pool())
        .await
        .map_err(|_| fail())?;
    if owners == 0 {
        return Ok(
            json!({"format":"TASK055_NATIVE_RELATIONS","propositions":[],"candidates":[],"diagnostics":[],"readOnly":true,"selfModelWrites":false}),
        );
    }
    let page = history::review_materials(db, 0).await.map_err(|_| fail())?;
    let mut propositions = vec![];
    let materials = page["materials"].as_array().ok_or_else(fail)?;
    for m in materials {
        propositions.extend(represent(&m["record"], annotations));
    }
    let mut candidates = vec![];
    let mut diagnostics = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for b in propositions.iter().take(24) {
        let result = history::retrieve(
            db,
            history::Request {
                current_experience_id: b.source_id.clone(),
                history_allowed: true,
                excluded_sources: vec![],
                excluded_topics: vec![],
                from_ms: None,
                to_ms: None,
                explicit_reference: None,
                selection_feedback_id: None,
                top_k: Some(12),
            },
        )
        .await
        .map_err(|_| fail())?;
        if result.results.is_empty() {
            let stage = if result.status == "HISTORY_NOT_ALLOWED" {
                "RETRIEVAL_BLOCKED"
            } else {
                "RETRIEVAL_FAILURE"
            };
            diagnostics.push(json!({"sourceId":b.source_id,"stage":stage,"reason":result.status,"meaning":"No recalled pair; not proof that no relation exists"}));
        }
        for h in result.results {
            let j = serde_json::to_value(h).map_err(|_| fail())?;
            // All dependencies must belong to the bounded snapshot that is revalidated
            // below. Recall may reach older pages; do not silently claim to cover them.
            let Some(current) = materials
                .iter()
                .find(|m| m["record"]["source"]["raw"]["id"] == j["source"]["raw"]["id"])
            else {
                diagnostics.push(json!({"sourceId":b.source_id,"stage":"RETRIEVAL_COVERAGE_LIMIT","reason":"RECALLED_SOURCE_OUTSIDE_SNAPSHOT"}));
                continue;
            };
            if current["record"]["semanticRevision"] != j["semanticRevision"]
                || current["record"]["semantic"] != j["semantic"]
                || current["record"]["source"] != j["source"]
            {
                return Err("TASK055_SOURCES_CHANGED_RETRY".into());
            }
            for a in represent(&j, annotations) {
                if a.source_id == b.source_id {
                    continue;
                }
                let (a, b) =
                    if a.event_at.is_some() && b.event_at.is_some() && a.event_at > b.event_at {
                        (b.clone(), a)
                    } else {
                        (a, b.clone())
                    };
                let mut key = vec![
                    format!("{}:{}:{}", a.source_id, a.revision, a.item_id),
                    format!("{}:{}:{}", b.source_id, b.revision, b.item_id),
                ];
                key.sort();
                if !seen.insert(key.join("|")) {
                    continue;
                }
                let (kind, reason) = classify(&a, &b);
                let stage = if reason.ends_with("UNKNOWN") {
                    "PROPOSITION_REPRESENTATION_FAILURE"
                } else {
                    "RELATION_REASONING_RESULT"
                };
                candidates.push(json!({"kind":kind,"reason":reason,"stage":stage,"sources":[a,b],"authorized":false,"retrievalRole":"CANDIDATE_ONLY"}));
            }
        }
    }
    // Re-read before publishing: a source race fails closed rather than returning old evidence.
    let current = history::review_materials(db, 0).await.map_err(|_| fail())?;
    if current != page {
        return Err("TASK055_SOURCES_CHANGED_RETRY".into());
    }
    Ok(
        json!({"format":"TASK055_NATIVE_RELATIONS","propositions":propositions,"candidates":candidates,"diagnostics":diagnostics,"readOnly":true,"coverage":{"sourcePageLimit":80,"queryItemLimit":24,"recallLimit":12,"hasMore":page["hasMore"]},"selfModelWrites":false}),
    )
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task055_load(
    database: State<'_, SharedSqlitePool>,
    _session: State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<Value, String> {
    discover(database.inner()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> (Proposition, Proposition) {
        let a = Proposition {
            source_id: "a".into(),
            revision: 1,
            item_id: "i".into(),
            excerpt: "I used to expect effort to guarantee the result.".into(),
            content: "effort and outcome".into(),
            recorded_at_ms: Some(1),
            source_origin: Some("USER_VOLUNTEERED".into()),
            attribution: "user".into(),
            modality: "reported".into(),
            temporal_scope: Some("past".into()),
            proposition_key: Some("effort-outcome".into()),
            stance: Some("guarantees".into()),
            context: Some("career".into()),
            event_at: Some("2022-01-01".into()),
            revises: None,
            topic: Some("effort".into()),
            authority: "REVIEWED_SYNTHETIC_SOURCE_BOUND".into(),
            unknown: vec![],
        };
        let mut b = a.clone();
        b.source_id = "b".into();
        b.event_at = Some("2025-01-01".into());
        (a, b)
    }
    #[test]
    fn explicit_revision_and_continuation_require_structural_evidence() {
        let (a, mut b) = pair();
        assert_eq!(classify(&a, &b).0, "CONTINUATION");
        b.stance = Some("reduces-risk".into());
        assert_eq!(classify(&a, &b).0, "POSSIBLE_TENSION");
        b.revises = Some("a".into());
        assert_eq!(classify(&a, &b).0, "EXPLICIT_REVISION");
    }
    #[test]
    fn attribution_conditions_and_time_are_not_overridden_by_similarity() {
        let (a, mut b) = pair();
        b.attribution = "quotedThirdParty".into();
        assert_eq!(classify(&a, &b).0, "NO_RELIABLE_RELATION");
        b.attribution = "user".into();
        b.context = Some("travel".into());
        assert_eq!(classify(&a, &b).0, "DIFFERENT_CONTEXT");
        b.context = a.context.clone();
        b.event_at = None;
        assert_eq!(classify(&a, &b).1, "EVENT_ORDER_UNKNOWN");
    }
    #[test]
    fn negation_and_complex_unknowns_are_preserved() {
        let (a, mut b) = pair();
        b.modality = "negated".into();
        assert_ne!(classify(&a, &b).0, "CONTINUATION");
        b.modality = "hypothetical".into();
        assert_eq!(classify(&a, &b).0, "NO_RELIABLE_RELATION");
        b.modality = "reported".into();
        b.proposition_key = None;
        assert_eq!(classify(&a, &b).0, "SAME_TOPIC_RELATION_UNKNOWN");
        b.topic = None;
        assert_eq!(classify(&a, &b).0, "NO_RELIABLE_RELATION");
    }
    #[test]
    fn ordinary_semantics_never_inherits_fixture_or_string_identity() {
        let h = json!({"source":{"raw":{"id":"new-source","text":"I value time for reflection."}},"semanticRevision":1,"semantic":{"wire":{"sourceTurnId":"new-source","items":[{"id":"i","meaning":"I value time for reflection.","perspective":"user","modality":"reported","support":{"sourceTurnId":"new-source","excerpt":"I value time for reflection."}}]}}});
        let p = represent(&h, &[]);
        assert_eq!(p.len(), 1);
        assert!(p[0].proposition_key.is_none());
        assert_eq!(classify(&p[0], &p[0]).0, "NO_RELIABLE_RELATION");
        let mut forged = h;
        forged["semantic"]["wire"]["items"][0]["support"]["sourceTurnId"] = json!("another");
        assert!(represent(&forged, &[]).is_empty());
    }
}
