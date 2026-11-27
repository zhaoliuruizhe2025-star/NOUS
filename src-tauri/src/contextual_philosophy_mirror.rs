//! Narrow selection from existing CR-v1 and SM-v1 workspaces.
use crate::{candidate_review, self_model};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{Sqlite, Transaction};
use std::collections::BTreeSet;

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub(crate) enum Reading {
    Candidate { candidate_id: String, version: i64 },
    Authorized { version_id: String },
}

pub(super) struct Selection {
    pub(super) context: Value,
    pub(super) bindings: Value,
    excerpts: Vec<(Option<String>, String)>,
}

impl Selection {
    pub(super) fn matches(&self, item: &Value) -> bool {
        let Some(excerpt) = item["excerpt"].as_str() else {
            return false;
        };
        self.excerpts.iter().any(|(id, stored)| {
            if let Some(id) = id {
                item["itemId"] == id.as_str() && excerpt == stored
            } else {
                // SM-v1 retains the exact source excerpts joined by newlines.
                stored.match_indices(excerpt).any(|(start, _)| {
                    let end = start + excerpt.len();
                    (start == 0 || stored.as_bytes()[start - 1] == b'\n')
                        && (end == stored.len() || stored.as_bytes()[end] == b'\n')
                })
            }
        })
    }
}

struct Basis {
    context: Value,
    version: Value,
    sources: Vec<(String, String)>,
    excerpts: Vec<(Option<String>, String)>,
}

fn bounded(value: &Value, max: usize) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty() && s.len() <= max)
}

fn candidate(
    doc: &candidate_review::Workspace,
    id: &str,
    number: i64,
    source: &str,
) -> Option<Basis> {
    let doc_value = serde_json::to_value(doc).ok()?;
    let version = doc_value["versions"]
        .as_array()?
        .iter()
        .filter(|v| v["candidateId"] == id)
        .max_by_key(|v| v["version"].as_i64())?;
    let content = &version["content"];
    if version["version"] != number
        || version["validity"] != "CURRENT"
        || !matches!(
            version["lifecycle"].as_str(),
            Some("PENDING" | "ACCEPTED" | "DEFERRED")
        )
        || !matches!(
            content["scope"]["kind"].as_str(),
            Some("POSSIBLE_RECURRING_PATTERN" | "POSSIBLE_CROSS_RECORD_INTERPRETATION")
        )
        || candidate_review::support_episodes(doc, content).ok()?.len() < 2
    {
        return None;
    }
    let nodes = doc_value["nodes"].as_array()?;
    let payload = |id: &Value| {
        nodes
            .iter()
            .find(|node| node["id"] == *id && node["validity"] == "CURRENT")
            .map(|node| &node["payload"])
    };
    let reasoning = payload(&content["reasoningProposalId"])?;
    let set = payload(&reasoning["evidenceSetId"])?;
    let entries = set["entries"].as_array()?;
    let sources = entries
        .iter()
        .map(|entry| {
            Some((
                entry["source"]["sourceId"].as_str()?.to_owned(),
                entry["source"]["semanticNodeId"].as_str()?.to_owned(),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    let chosen = entries.iter().find(|entry| {
        entry["role"] == "SUPPORTING"
            && entry["independentSupportEligible"] == true
            && entry["source"]["sourceId"] == source
            && entry["source"]["origin"] == "USER_VOLUNTEERED"
            && entry["source"].get("elicitedBy").is_none()
    })?;
    let excerpts = chosen["source"]["items"]
        .as_array()?
        .iter()
        .filter_map(|item| {
            Some((
                Some(item["id"].as_str()?.into()),
                item["support"]["excerpt"].as_str()?.into(),
            ))
        })
        .collect();
    Some(Basis {
        context: json!({
            "status":"PROVISIONAL", "statement":bounded(&content["statement"], 1600)?,
            "scope":bounded(&content["scope"]["context"], 800)?,
            "hasLimitingEvidence":entries.iter().any(|e| e["role"]!="SUPPORTING"),
            "hasOpenQuestions":content["unknowns"].as_array().is_some_and(|list| !list.is_empty())
        }),
        version: json!([version, set]),
        sources,
        excerpts,
    })
}

fn authorized(doc: &self_model::Workspace, id: &str, source: &str) -> Option<Basis> {
    authorized_value(&serde_json::to_value(doc).ok()?, id, source)
}

fn authorized_value(doc: &Value, id: &str, source: &str) -> Option<Basis> {
    let versions = doc["versions"].as_array()?;
    let version = versions.iter().find(|v| v["versionId"] == id)?;
    if version["lifecycleStatus"] != "ACTIVE"
        || !version["authoredSourceRefs"].as_array()?.is_empty()
        || versions.iter().any(|v| {
            v["entryId"] == version["entryId"]
                && v["version"].as_i64() > version["version"].as_i64()
        })
    {
        return None;
    }
    let receipt = doc["authorizations"].as_array()?.iter().find(|receipt| {
        receipt["id"] == version["authorizationId"]
            && receipt["resultingVersionId"] == id
            && matches!(
                receipt["action"].as_str(),
                Some("AUTHORIZE" | "EDIT_AND_AUTHORIZE")
            )
    })?;
    let evidence = version["evidence"].as_array()?;
    if evidence.iter().any(|e| e["valid"] != true) {
        return None;
    }
    let supporting = |e: &&Value| e["role"] == "SUPPORTING" && e["origin"] == "USER_VOLUNTEERED";
    if evidence
        .iter()
        .filter(supporting)
        .filter_map(|e| e["episodeId"].as_str())
        .filter(|id| !id.is_empty())
        .collect::<BTreeSet<_>>()
        .len()
        < 2
    {
        return None;
    }
    let excerpts = evidence
        .iter()
        .filter(supporting)
        .filter(|e| e["sourceId"] == source)
        .filter_map(|e| Some((None, e["excerpt"].as_str()?.to_owned())))
        .collect();
    let sources = evidence
        .iter()
        .map(|entry| {
            Some((
                entry["sourceId"].as_str()?.to_owned(),
                entry["semanticNodeId"].as_str()?.to_owned(),
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Basis {
        context: json!({
            "status":"AUTHORIZED_WITHIN_SCOPE", "statement":bounded(&version["statement"], 1600)?,
            "scope":bounded(&version["scope"], 800)?, "scopeDates":version["temporalScope"],
            "hasLimitingEvidence":evidence.iter().any(|e| e["role"]!="SUPPORTING")
        }),
        version: json!([version, receipt]),
        sources,
        excerpts,
    })
}

pub(super) async fn select(
    tx: &mut Transaction<'_, Sqlite>,
    reading: &Reading,
    source: &str,
) -> Result<Option<Selection>, String> {
    let error = |_| "PHILOSOPHY_SOURCE_UNAVAILABLE".to_owned();
    let Some(candidates) = candidate_review::snapshot(tx).await.map_err(error)? else {
        return Ok(None);
    };
    let basis = match reading {
        Reading::Candidate {
            candidate_id,
            version,
        } if candidate_id.len() <= 256 => candidate(&candidates, candidate_id, *version, source),
        Reading::Authorized { version_id } if version_id.len() <= 256 => self_model::snapshot(tx)
            .await
            .map_err(error)?
            .and_then(|doc| authorized(&doc, version_id, source)),
        _ => None,
    };
    let Some(basis) = basis else {
        return Ok(None);
    };
    if basis.excerpts.is_empty() || basis.sources.len() > 12 {
        return Ok(None);
    }
    let statement = basis.context["statement"].as_str().unwrap_or_default();
    if !super::permits_exploration(statement)
        || crate::care_native::reply(statement).pauses_analysis()
    {
        return Ok(None);
    }
    let document =
        serde_json::to_value(&candidates).map_err(|_| "PHILOSOPHY_SOURCE_UNAVAILABLE")?;
    let mut bindings = Vec::new();
    for (id, semantic_id) in basis.sources {
        // Revalidate the saved attestation even before the first preview.
        // Reconciliation can run later, and this read must not mutate either workspace.
        let Some(binding) = current_evidence(tx, &document, &id, &semantic_id).await else {
            return Ok(None);
        };
        bindings.push(binding);
    }
    Ok(Some(Selection {
        context: basis.context,
        bindings: json!([basis.version, bindings]),
        excerpts: basis.excerpts,
    }))
}

async fn current_evidence(
    tx: &mut Transaction<'_, Sqlite>,
    doc: &Value,
    id: &str,
    semantic_id: &str,
) -> Option<Value> {
    let nodes = doc["nodes"].as_array()?;
    let current = |node: &&Value| node["validity"] == "CURRENT";
    let semantic = nodes.iter().filter(current).find(|node| {
        node["id"] == semantic_id
            && node["kind"] == "SEMANTIC_PROPOSAL"
            && node["payload"]["sourceId"] == id
    })?;
    let parents = semantic["dependencies"].as_array()?;
    let root = &nodes.iter().filter(current).find(|node| {
        node["kind"] == "RAW_SOURCE"
            && node["payload"]["raw"]["id"] == id
            && parents.contains(&node["id"])
    })?["payload"];
    let binding = crate::semantic_evidence::reflection_binding(tx, id)
        .await
        .ok()?;
    let text = root["raw"]["text"].as_str()?;
    let digest = format!("{:x}", Sha256::digest(text.as_bytes()));
    if binding["current"]["rawSha256"] != digest
        || binding["current"]["submittedAtMs"] != root["raw"]["submittedAtMs"]
    {
        return None;
    }
    if let Some(expected) = root.get("discoveryBinding") {
        if crate::semantic_evidence::capture_tx(tx, id)
            .await
            .ok()
            .as_ref()
            != Some(expected)
        {
            return None;
        }
    } else {
        let wire: String = sqlx::query_scalar(
            "SELECT wire FROM history_semantics WHERE source_id=? AND state='CURRENT'",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .ok()?;
        if serde_json::from_str::<Value>(&wire).ok().as_ref() != semantic["payload"].get("wire") {
            return None;
        }
    }
    Some(binding)
}
