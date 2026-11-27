//! Read-only reflection projection over current sources and bounded association research.
use crate::{beta_loop, native_grounding, persistence::SharedSqlitePool};
use serde_json::{json, Value};
use sqlx::Connection;
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn eligible(p: &Value) -> bool {
    p["attribution"] == "user"
        && p["modality"] == "reported"
        && ["current", "past"].contains(&s(p, "temporalScope"))
        && ["opinion", "explicitBelief", "thought"].contains(&s(p, "kind"))
}
async fn events(db: &SharedSqlitePool) -> Result<Vec<Value>, String> {
    let mut c = db
        .acquire_verified_connection()
        .await
        .map_err(|e| e.to_string())?;
    let mut tx = c.connection().begin().await.map_err(|e| e.to_string())?;
    let v = beta_loop::snapshot(&mut tx)
        .await
        .map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    if v["counts"]["total"].as_u64().unwrap_or(501) > 500 {
        return Err("CONCEPT_EVENT_SCOPE_INCOMPLETE".into());
    }
    let mut result: Vec<Value> = v["feedback"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|f| f["category"] == "OTHER" && f["resolutionStatus"] != "SOURCE_DELETED")
        .filter_map(|f| {
            let mut d: Value = serde_json::from_str(f["userText"].as_str()?).ok()?;
            if d["format"] != "TASK057_CONCEPT_EVENT" {
                return None;
            }
            d["id"] = f["id"].clone();
            d["recordedAt"] = f["timestamp"].clone();
            Some(d)
        })
        .collect();
    for d in v["disputedRelations"].as_array().into_iter().flatten() {
        result.push(json!({"action":"DENIED_PAIR","left":d["currentSourceId"],"right":d["historicalSourceId"]}));
    }
    Ok(result)
}
#[cfg(any(test, feature = "isolated-qa"))]
async fn save(
    db: &SharedSqlitePool,
    id: &str,
    run: &str,
    target: &str,
    data: Value,
) -> Result<(), String> {
    beta_loop::feedback(
        db,
        beta_loop::Feedback {
            id: id.into(),
            run_id: Some(run.into()),
            candidate_id: None,
            revision_id: None,
            category: "OTHER".into(),
            details: Some(data.to_string()),
            effect_event: None,
            selected_source_id: Some(target.into()),
            deny_relation: false,
        },
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(any(test, feature = "isolated-qa"))]
pub(crate) async fn confirm(
    db: &SharedSqlitePool,
    id: &str,
    left: Value,
    right: Value,
) -> Result<(), String> {
    let d = native_grounding::discover(db).await?;
    let ps = d["propositions"].as_array().ok_or("NO_SOURCES")?;
    if !eligible(&left)
        || !eligible(&right)
        || left["sourceId"] == right["sourceId"]
        || !ps.contains(&left)
        || !ps.contains(&right)
    {
        return Err("CURRENT_USER_SOURCES_REQUIRED".into());
    }
    let run = format!("cm-{id}");
    beta_loop::advance(
        db,
        beta_loop::Advance {
            id: run.clone(),
            source_id: s(&left, "sourceId").into(),
            expected_revision: None,
            state: "SAVED".into(),
            snapshot: Some(json!({"research":"TASK057"})),
            diagnostic: None,
            source_refs: vec![s(&right, "sourceId").into()],
        },
    )
    .await
    .map_err(|e| e.to_string())?;
    save(db,id,&run,s(&right,"sourceId"),json!({"format":"TASK057_CONCEPT_EVENT","action":"CONFIRM_RELATED","confirmedBy":"LOCAL_USER_EXPLICIT_ACTION","scope":"FULL_LITERAL_AND_SAME_TEMPORAL_SCOPE_ONE_HOP","left":left,"right":right,"runId":run,"equivalence":false,"durableAuthorization":false})).await
}
#[cfg(any(test, feature = "isolated-qa"))]
pub(crate) async fn revoke(db: &SharedSqlitePool, id: &str, event_id: &str) -> Result<(), String> {
    let e = events(db)
        .await?
        .into_iter()
        .find(|e| e["id"] == id && e["action"] == "CONFIRM_RELATED")
        .ok_or("NO_CONFIRMATION")?;
    save(
        db,
        event_id,
        s(&e, "runId"),
        s(&e["right"], "sourceId"),
        json!({"format":"TASK057_CONCEPT_EVENT","action":"REVOKE","targetId":id}),
    )
    .await
}
pub(crate) async fn discover(db: &SharedSqlitePool) -> Result<Value, String> {
    let base = native_grounding::discover(db).await?;
    let ev = events(db).await?;
    let ps = base["propositions"].as_array().ok_or("NO_SOURCES")?;
    let mut links = vec![];
    let mut extra = vec![];
    for e in ev.iter().filter(|e| e["action"] == "CONFIRM_RELATED") {
        let a = &e["left"];
        let b = &e["right"];
        let state = if ev
            .iter()
            .any(|r| r["action"] == "REVOKE" && r["targetId"] == e["id"])
        {
            "REVOKED"
        } else if !ps.contains(a) || !ps.contains(b) {
            "SOURCE_INVALID"
        } else {
            "ACTIVE"
        };
        links.push(json!({"id":e["id"],"state":state,"confirmedBy":e["confirmedBy"],"scope":e["scope"],"recordedAt":e["recordedAt"],"sources":if state=="ACTIVE"{json!([a,b])}else{json!([])}}));
        if state != "ACTIVE" {
            continue;
        }
        for (anchor, target) in [(a, b), (b, a)] {
            for p in ps {
                if base["diagnostics"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|d| d["sourceId"] == p["sourceId"] && d["stage"] == "RETRIEVAL_BLOCKED")
                    || ev.iter().any(|e| {
                        e["action"] == "DENIED_PAIR"
                            && ((e["left"] == p["sourceId"] && e["right"] == target["sourceId"])
                                || (e["right"] == p["sourceId"] && e["left"] == target["sourceId"]))
                    })
                {
                    continue;
                }
                if !eligible(p)
                    || p["sourceId"] == target["sourceId"]
                    || p["excerpt"] != anchor["excerpt"]
                    || p["temporalScope"] != anchor["temporalScope"]
                {
                    continue;
                }
                let raw = crate::historical_retrieval::load_source(db, s(p, "sourceId"))
                    .await
                    .map_err(|e| e.to_string())?;
                if raw.as_ref().and_then(|r| r["text"].as_str()) != p["excerpt"].as_str() {
                    continue;
                }
                // Re-run the existing permission gate even for a source outside
                // Task056's first 24 query sources. Memory never grants history access.
                let gate = crate::historical_retrieval::retrieve(
                    db,
                    crate::historical_retrieval::Request {
                        current_experience_id: s(p, "sourceId").into(),
                        history_allowed: true,
                        excluded_sources: vec![],
                        excluded_topics: vec![],
                        from_ms: None,
                        to_ms: None,
                        explicit_reference: None,
                        selection_feedback_id: None,
                        top_k: Some(1),
                    },
                )
                .await
                .map_err(|e| e.to_string())?;
                if gate.status == "HISTORY_NOT_ALLOWED" {
                    continue;
                }
                // Never feed these results back as anchors: there is no transitive closure.
                extra.push(json!({"kind":"RELATED_WORDING_REVIEW_ONLY","sources":[p,target],"associationId":e["id"],"confirmedBy":e["confirmedBy"],"scope":e["scope"],"rule":"DIRECT_CONFIRMED_ASSOCIATION_ONLY","authorized":false,"uncertainty":["NOT_EQUIVALENCE","CONTEXT_UNKNOWN","EVENT_CHRONOLOGY_UNKNOWN","NOT_BELIEF_CHANGE"]}));
            }
        }
    }
    if native_grounding::discover(db).await? != base || events(db).await? != ev {
        return Err("SOURCES_CHANGED_RETRY".into());
    }
    Ok(
        json!({"format":"TASK057_CONCEPT_MEMORY","base":base,"links":links,"additionalCandidates":extra,"selfModelWrites":false}),
    )
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task057_load(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<Value, String> {
    discover(database.inner()).await
}

// Read-only product projection. It rechecks current source and semantic versions on
// every request; neither this command nor the lens UI can write to SM-v1.
#[tauri::command]
pub(crate) async fn reflection_load(
    database: tauri::State<'_, SharedSqlitePool>,
) -> Result<Value, String> {
    discover(database.inner()).await
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task057_confirm(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
    id: String,
    left: Value,
    right: Value,
) -> Result<(), String> {
    confirm(database.inner(), &id, left, right).await
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task057_revoke(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
    id: String,
    event_id: String,
) -> Result<(), String> {
    revoke(database.inner(), &id, &event_id).await
}
