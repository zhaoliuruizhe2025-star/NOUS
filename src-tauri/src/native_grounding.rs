//! Task056: source-grounded discovery, not a general semantic parser.
//! No fixture annotation is consumed by this module, and no model is invoked.
use crate::{historical_retrieval as history, native_relations, persistence::SharedSqlitePool};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
#[derive(Clone, Debug)]
struct Quotation {
    start: usize,
    end: usize,
    open: usize,
    close: usize,
    text: String,
}
// Delimiters identify literal references, not endorsement, equivalence or topic.
fn quotations(raw: &str) -> Vec<Quotation> {
    let mut out = vec![];
    let mut active: Option<(char, usize, usize)> = None;
    for (i, c) in raw.char_indices() {
        if let Some((close, open, start)) = active {
            if c == close {
                if i > start {
                    out.push(Quotation {
                        start,
                        end: i,
                        open,
                        close: i + c.len_utf8(),
                        text: raw[start..i].into(),
                    });
                }
                active = None;
            }
        } else if let Some(close) = match c {
            '"' => Some('"'),
            '“' => Some('”'),
            '「' => Some('」'),
            '«' => Some('»'),
            _ => None,
        } {
            active = Some((close, i, i + c.len_utf8()));
        }
    }
    out
}
// A deliberately narrow full-utterance grammar. It cannot match embedded
// quotation, hypothetical/question prefixes, trailing qualifications or prose.
// It proves only a reported withdrawal of a quoted statement, not its opposite.
fn withdrawal(raw: &str, q: &Quotation) -> bool {
    let prefix = raw[..q.open].trim().to_lowercase();
    [
        "i no longer believe",
        "i no longer think",
        "我不再相信",
        "我不再认为",
    ]
    .contains(&prefix.as_str())
        && ["", ".", "。"].contains(&raw[q.close..].trim())
}
fn surface_cues(excerpt: &str) -> Vec<Value> {
    let mut out = vec![];
    // Closed grammatical cue vocabulary, not a subject/topic table. Scope is
    // intentionally UNKNOWN: "not necessarily" must not become negation of P.
    for (marker, kind) in [
        ("not", "NEGATION_MENTION"),
        ("never", "NEGATION_MENTION"),
        ("no longer", "REVISION_MENTION"),
        ("must", "NECESSITY_MENTION"),
        ("always", "UNIVERSAL_MENTION"),
        ("may", "POSSIBILITY_MENTION"),
        ("might", "POSSIBILITY_MENTION"),
        ("if", "CONDITION_MENTION"),
        ("不再", "REVISION_MENTION"),
        ("不", "NEGATION_MENTION"),
        ("可能", "POSSIBILITY_MENTION"),
        ("一定", "NECESSITY_MENTION"),
        ("如果", "CONDITION_MENTION"),
    ] {
        for (offset, _) in excerpt.match_indices(marker) {
            let end = offset + marker.len();
            if marker.is_ascii()
                && (excerpt[..offset]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric())
                    || excerpt[end..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_alphanumeric()))
            {
                continue;
            }
            out.push(json!({"kind":kind,"text":&excerpt[offset..end],"startByte":offset,"endByte":end,"scope":"UNKNOWN","authority":"SURFACE_MENTION_NOT_SEMANTIC_POLARITY"}));
        }
    }
    out
}
pub(crate) fn ground(record: &Value) -> Vec<Value> {
    native_relations::represent(record,&[]).into_iter().map(|p|{
        let wire=&record["semantic"]["wire"];
        let item=wire["items"].as_array().unwrap().iter().find(|i|i["id"]==p.item_id).unwrap();
        let raw=s(&record["source"]["raw"],"text");
        let unique=raw.matches(&p.excerpt).count()==1;
        let start=raw.find(&p.excerpt).unwrap();
        let mut value=serde_json::to_value(&p).unwrap();
        value["kind"]=item["kind"].clone();value["endorsement"]=item.get("endorsement").cloned().unwrap_or(Value::Null);
        value["grounding"]=json!({"sourceId":p.source_id,"semanticRevision":p.revision,"itemId":p.item_id,"uniqueSpan":unique,"startByte":start,"endByte":start+p.excerpt.len(),"authority":"EXISTING_PROVIDER_PROPOSAL_NOT_USER_AUTHORIZATION","fieldPaths":{"attribution":"perspective","modality":"modality","temporalScope":"temporalScope","endorsement":"endorsement","content":"meaning"},"surfaceCues":surface_cues(&p.excerpt)});
        value
    }).collect()
}
fn eligible(p: &Value) -> bool {
    p["attribution"] == "user"
        && p["modality"] == "reported"
        && p["grounding"]["uniqueSpan"] == true
        && [
            "opinion",
            "explicitBelief",
            "thought",
            "reflection",
            "correction",
        ]
        .contains(&s(p, "kind"))
}
fn reason(
    a: &Value,
    b: &Value,
    raw_b: &str,
    quotes: &[Quotation],
    target_count: usize,
    complete_scope: bool,
) -> (&'static str, &'static str, &'static str) {
    if a["attribution"] != "user" || b["attribution"] != "user" {
        return ("NO_RELIABLE_RELATION", "ATTRIBUTION_NOT_USER", "EXCLUDED");
    }
    if !eligible(a) || !eligible(b) {
        return (
            "NO_RELIABLE_RELATION",
            "MODALITY_KIND_OR_SPAN_UNRESOLVED",
            "EXCLUDED",
        );
    }
    if s(b, "excerpt") == raw_b
        && quotes
            .iter()
            .any(|q| q.text == s(a, "excerpt") && withdrawal(raw_b, q))
    {
        if !complete_scope {
            return (
                "REFERENCE_RELATION_UNKNOWN",
                "SOURCE_SCOPE_INCOMPLETE",
                "STRUCTURE_INSUFFICIENT",
            );
        }
        if target_count != 1 {
            return (
                "REFERENCE_RELATION_UNKNOWN",
                "AMBIGUOUS_QUOTED_SOURCE",
                "STRUCTURE_INSUFFICIENT",
            );
        }
        if a["temporalScope"] == "future" || b["temporalScope"] != "current" {
            return (
                "REFERENCE_RELATION_UNKNOWN",
                "TEMPORAL_SCOPE_UNRESOLVED",
                "STRUCTURE_INSUFFICIENT",
            );
        }
        // Full sentence exactly references one earlier item. No absolute event
        // chronology, stable belief, opposite stance or durable update is inferred.
        return (
            "EXPLICIT_WITHDRAWAL_CANDIDATE",
            "EXACT_QUOTED_SELF_WITHDRAWAL",
            "GROUNDED_LIMITED_RELATION",
        );
    }
    if quotes.iter().any(|q| q.text == s(a, "excerpt")) {
        return (
            "REFERENCE_RELATION_UNKNOWN",
            "QUOTED_REFERENCE_NOT_ENDORSEMENT",
            "RELATION_UNDETERMINED",
        );
    }
    (
        "RECALLED_RELATION_UNKNOWN",
        "RECALL_DOES_NOT_PROVE_PROPOSITION_IDENTITY",
        "STRUCTURE_INSUFFICIENT",
    )
}
async fn feedback_snapshot(db: &SharedSqlitePool) -> Result<Value, String> {
    use sqlx::Connection;
    let mut c = db
        .acquire_verified_connection()
        .await
        .map_err(|_| "TASK056_FEEDBACK_UNAVAILABLE")?;
    let mut tx = c
        .connection()
        .begin()
        .await
        .map_err(|_| "TASK056_FEEDBACK_UNAVAILABLE")?;
    let all = crate::beta_loop::snapshot(&mut tx)
        .await
        .map_err(|_| "TASK056_FEEDBACK_UNAVAILABLE")?;
    tx.commit()
        .await
        .map_err(|_| "TASK056_FEEDBACK_UNAVAILABLE")?;
    Ok(
        json!({"feedback":all["feedback"],"runs":all["runs"].as_array().into_iter().flatten().map(|r|json!({"id":r["id"],"sourceId":r["sourceId"]})).collect::<Vec<_>>(),"disputedRelations":all["disputedRelations"]}),
    )
}
pub(crate) async fn discover(db: &SharedSqlitePool) -> Result<Value, String> {
    let fail = || "TASK056_SOURCE_UNAVAILABLE".to_owned();
    let owners: i64 = sqlx::query_scalar("SELECT count(*) FROM self_subjects")
        .fetch_one(db.pool())
        .await
        .map_err(|_| fail())?;
    if owners == 0 {
        return Ok(
            json!({"format":"TASK056_NATIVE_DISCOVERY","candidates":[],"propositions":[],"diagnostics":[],"readOnly":true,"selfModelWrites":false}),
        );
    }
    let page = history::review_materials(db, 0).await.map_err(|_| fail())?;
    let materials = page["materials"].as_array().ok_or_else(fail)?;
    let feedback = feedback_snapshot(db).await?;
    let records: BTreeMap<String, &Value> = materials
        .iter()
        .map(|m| {
            (
                s(&m["record"]["source"]["raw"], "id").to_owned(),
                &m["record"],
            )
        })
        .collect();
    let props: BTreeMap<String, Vec<Value>> = records
        .iter()
        .map(|(id, r)| (id.clone(), ground(r)))
        .collect();
    let mut candidates = BTreeMap::<String, Value>::new();
    let mut diagnostics = vec![];
    for (id, representations) in &props {
        if representations.is_empty() {
            diagnostics.push(json!({"sourceId":id,"stage":"PROPOSITION_REPRESENTATION_FAILURE","reason":"NO_SUPPORTED_SEMANTIC_ITEM"}));
        }
    }
    for (source, r) in records.iter().take(24) {
        let raw = s(&r["source"]["raw"], "text");
        let quotes = quotations(raw);
        let mut queries = vec![("FTS_STRUCTURED", None, None)];
        for q in quotes
            .iter()
            .filter(|q| q.text.chars().count() >= 8)
            .take(2)
        {
            queries.push(("EXACT_QUOTED_REFERENCE", Some(q.text.clone()), None));
        }
        for f in feedback["feedback"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| {
                f["category"] == "RETRIEVAL_MISS"
                    && f["resolutionStatus"] != "SOURCE_DELETED"
                    && f["selectedSourceId"].is_string()
            })
            .filter(|f| {
                feedback["runs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|r| r["id"] == f["runId"] && r["sourceId"] == *source)
            })
            .take(2)
        {
            if records.contains_key(s(f, "selectedSourceId")) {
                queries.push(("USER_SELECTED_HISTORY", None, Some(s(f, "id").into())));
            }
        }
        let mut recalled = BTreeMap::<String, BTreeSet<String>>::new();
        for (lane, reference, selection) in queries {
            let result = history::retrieve(
                db,
                history::Request {
                    current_experience_id: source.clone(),
                    history_allowed: true,
                    excluded_sources: vec![],
                    excluded_topics: vec![],
                    from_ms: None,
                    to_ms: None,
                    explicit_reference: reference,
                    selection_feedback_id: selection.clone(),
                    top_k: Some(12),
                },
            )
            .await
            .map_err(|_| fail())?;
            if result.results.is_empty() {
                diagnostics.push(json!({"sourceId":source,"stage":if result.status=="HISTORY_NOT_ALLOWED"{"RETRIEVAL_BLOCKED"}else{"NO_RECALLED_SOURCE"},"reason":result.status,"lane":lane}));
            }
            for hit in result.results {
                let id = s(&hit.source["raw"], "id").to_owned();
                let Some(current) = records.get(&id) else {
                    diagnostics.push(
                        json!({"stage":"COVERAGE_LIMIT","reason":"OUTSIDE_CURRENT_SOURCE_PAGE"}),
                    );
                    continue;
                };
                if current["semanticRevision"] != json!(hit.semantic_revision)
                    || current["semantic"] != json!(hit.semantic)
                    || current["source"] != hit.source
                {
                    return Err("TASK056_SOURCES_CHANGED_RETRY".into());
                }
                // A user-disputed pair cannot reappear by reversing query direction.
                if feedback["disputedRelations"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|d| {
                        (d["currentSourceId"] == *source && d["historicalSourceId"] == id)
                            || (d["currentSourceId"] == id && d["historicalSourceId"] == *source)
                    })
                {
                    continue;
                }
                let rules = recalled.entry(id).or_default();
                rules.insert(lane.into());
                if let Some(ref fid) = selection {
                    rules.insert(format!("FEEDBACK:{fid}"));
                }
            }
        }
        for (target, rules) in recalled {
            for b in props.get(source).into_iter().flatten() {
                for a in props.get(&target).into_iter().flatten() {
                    let matches = props
                        .values()
                        .flatten()
                        .filter(|p| p["sourceId"] != *source && p["excerpt"] == a["excerpt"])
                        .count();
                    let (kind, why, stage) =
                        reason(a, b, raw, &quotes, matches, page["hasMore"] != true);
                    let mut ids = [
                        format!("{}:{}:{}", s(a, "sourceId"), a["revision"], s(a, "itemId")),
                        format!("{}:{}:{}", s(b, "sourceId"), b["revision"], s(b, "itemId")),
                    ];
                    ids.sort();
                    let key = ids.join("|");
                    let value = json!({"kind":kind,"reason":why,"stage":stage,"sources":[a,b],"recallRules":rules,"authorized":false,"ruleEvidence":quotes.iter().filter(|q|q.text==s(a,"excerpt")).map(|q|json!({"sourceId":source,"semanticRevision":b["revision"],"quote":q.text,"startByte":q.start,"endByte":q.end,"rule":"EXACT_LITERAL_REFERENCE_NOT_EQUIVALENCE"})).collect::<Vec<_>>(),"timeBasis":if kind=="EXPLICIT_WITHDRAWAL_CANDIDATE"{"EXPLICIT_RELATIVE_WITHDRAWAL_NOT_ABSOLUTE_EVENT_TIME"}else{"UNKNOWN"},"uncertainty":["NO_NEW_STANCE_INFERRED","NO_DURABLE_AUTHORIZATION","CONDITIONS_UNKNOWN"]});
                    let priority = |v: &Value| match s(v, "kind") {
                        "EXPLICIT_WITHDRAWAL_CANDIDATE" => 3,
                        "REFERENCE_RELATION_UNKNOWN" => 2,
                        "RECALLED_RELATION_UNKNOWN" => 1,
                        _ => 0,
                    };
                    if let Some(old) = candidates.get_mut(&key) {
                        let mut all: BTreeSet<String> = old["recallRules"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect();
                        all.extend(rules.clone());
                        if priority(&value) > priority(old) {
                            *old = value;
                        }
                        old["recallRules"] = json!(all);
                    } else {
                        candidates.insert(key, value);
                    }
                }
            }
        }
    }
    if history::review_materials(db, 0).await.map_err(|_| fail())? != page
        || feedback_snapshot(db).await? != feedback
    {
        return Err("TASK056_SOURCES_CHANGED_RETRY".into());
    }
    Ok(
        json!({"format":"TASK056_NATIVE_DISCOVERY","propositions":props.values().flatten().collect::<Vec<_>>(),"candidates":candidates.values().collect::<Vec<_>>(),"diagnostics":diagnostics,"readOnly":true,"selfModelWrites":false,"coverage":{"sources":80,"queries":24,"perLane":12,"hasMore":page["hasMore"]}}),
    )
}
#[cfg(feature = "isolated-qa")]
#[tauri::command]
pub(crate) async fn task056_load(
    database: tauri::State<'_, SharedSqlitePool>,
    _session: tauri::State<'_, crate::qa_isolation::SessionDirectory>,
) -> Result<Value, String> {
    discover(database.inner()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn withdrawal_is_a_bounded_grammar_not_keyword_inference() {
        for raw in [
            "I no longer believe “Preparation guarantees success.”.",
            "我不再相信「准备一定能避免失败」。",
        ] {
            let q = quotations(raw);
            assert!(withdrawal(raw, &q[0]));
            assert_eq!(&raw[q[0].start..q[0].end], q[0].text);
        }
        for raw in [
            "My friend says I no longer believe “Preparation guarantees success.”.",
            "If I no longer believe “Preparation guarantees success.”, what then?",
            "I no longer believe “Preparation guarantees success.”, perhaps.",
            "I no longer believe “Preparation guarantees success.”?",
        ] {
            let q = quotations(raw);
            assert!(!withdrawal(raw, &q[0]));
        }
    }
    #[test]
    fn qualifiers_remain_mentions_without_claiming_scope() {
        let c = surface_cues("I may not always agree if the conditions change.");
        assert!(c.iter().any(|v| v["kind"] == "POSSIBILITY_MENTION"));
        assert!(c.iter().all(|v| v["scope"] == "UNKNOWN"));
        assert!(surface_cues("notable mustard").is_empty());
    }
    #[test]
    fn partial_source_scope_cannot_prove_a_unique_reference() {
        let raw = "我不再认为「耐心总会得到回报」。";
        let a = json!({"attribution":"user","modality":"reported","kind":"opinion","grounding":{"uniqueSpan":true},"excerpt":"耐心总会得到回报","temporalScope":"past"});
        let mut b = a.clone();
        b["excerpt"] = json!(raw);
        b["temporalScope"] = json!("current");
        assert_eq!(
            reason(&a, &b, raw, &quotations(raw), 1, true).0,
            "EXPLICIT_WITHDRAWAL_CANDIDATE"
        );
        assert_eq!(
            reason(&a, &b, raw, &quotations(raw), 1, false).1,
            "SOURCE_SCOPE_INCOMPLETE"
        );
    }
}
