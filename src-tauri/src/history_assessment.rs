//! Task028 native write boundary. Untrusted UI assessment payloads cannot promote
//! rank/meaning-only matches, omit conflicts, or resurrect stale indexed semantics.
use crate::candidate_review::Workspace;
use crate::persistence::PersistenceError;
use serde_json::{json, Value};
use sqlx::{Sqlite, Transaction};
use std::collections::BTreeSet;

fn fail() -> PersistenceError {
    PersistenceError::DataInconsistent("Invalid Task028 comparison/evidence boundary".into())
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn norm(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && !".,!?;:，。！？；：'\"“”‘’".contains(*c))
        .collect()
}
fn words(t: &str) -> Vec<&str> {
    t.split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect()
}
fn key(i: &Value) -> String {
    let t = norm(s(&i["support"], "excerpt"));
    if i["kind"] == "event" {
        if [
            "课很多",
            "课程很多",
            "这学期课很多",
            "这学期课程很多",
            "my course load is high",
            "course load is high",
            "heavy coursework",
        ]
        .iter()
        .any(|x| t == norm(x))
        {
            return "context:academic-load:high".into();
        }
        if [
            "没什么课",
            "当时没什么课",
            "没有课程负担",
            "my course load is low",
            "course load is low",
            "no coursework",
        ]
        .iter()
        .any(|x| t == norm(x))
        {
            return "context:academic-load:low".into();
        }
    }
    if i["kind"] == "decision" {
        for (choice, cn, en) in [
            ("decline", "我拒绝了", "I declined the"),
            ("accept", "我接受了", "I accepted the"),
        ] {
            if [
                format!("{cn}额外的工作机会"),
                format!("{en} extra work offer"),
                format!("{en} extra work opportunity"),
            ]
            .iter()
            .any(|x| norm(x) == t)
            {
                return format!("decision:{choice}:extra-work-opportunity");
            }
        }
    }
    format!("{}:{}", s(i, "kind"), norm(s(&i["support"], "excerpt")))
}
fn items(p: &Value) -> Vec<&Value> {
    p["wire"]["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|i| {
            let t = s(&i["support"], "excerpt").to_lowercase();
            let w = words(&t);
            i["perspective"] == "user"
                && i["modality"] == "reported"
                && (i["kind"] != "emotion"
                    || w.iter().any(|x| {
                        [
                            "sad",
                            "angry",
                            "afraid",
                            "anxious",
                            "relieved",
                            "happy",
                            "frustrated",
                        ]
                        .contains(x)
                    })
                    || [
                        "伤心", "生气", "难过", "害怕", "焦虑", "轻松", "开心", "委屈", "气炸",
                    ]
                    .iter()
                    .any(|x| t.contains(x)))
        })
        .collect()
}
fn opposite(a: &str, b: &str) -> bool {
    matches!(
        (a, b),
        (
            "decision:accept:extra-work-opportunity",
            "decision:decline:extra-work-opportunity"
        ) | (
            "decision:decline:extra-work-opportunity",
            "decision:accept:extra-work-opportunity"
        ) | ("context:academic-load:high", "context:academic-load:low")
            | ("context:academic-load:low", "context:academic-load:high")
    )
}
fn keys(p: &Value, kind: &str) -> BTreeSet<String> {
    items(p)
        .into_iter()
        .filter(|i| i["kind"] == kind)
        .map(key)
        .collect()
}
fn array(v: &Value) -> Result<&Vec<Value>, PersistenceError> {
    v.as_array().ok_or_else(fail)
}
fn features<'a>(p: &'a Value, dimension: &str) -> Vec<(&'a Value, String)> {
    let mut out = vec![];
    let kind = match dimension {
        "SITUATION" => "event",
        "DECISION" => "decision",
        "EMOTION" => "emotion",
        "EXPERIENCED_STATE" => "experiencedState",
        "REASON" => "reason",
        "OUTCOME" => "outcome",
        _ => "",
    };
    for i in items(p) {
        let t = s(&i["support"], "excerpt").to_lowercase();
        let w = words(&t);
        if dimension == "PEOPLE" {
            for name in [
                "mother",
                "father",
                "parent",
                "colleague",
                "partner",
                "friend",
            ] {
                if w.windows(2).any(|x| x == ["my", name]) {
                    out.push((i, format!("person:my{name}")));
                }
            }
            for name in ["我妈妈", "我爸爸", "我同事", "我伴侣", "我朋友"] {
                if t.contains(name) {
                    out.push((i, format!("person:{name}")));
                }
            }
        } else if dimension == "BEHAVIOR" {
            if i["kind"] == "event"
                && (w.iter().any(|x| {
                    ["cried", "crying", "shaking", "broke", "left", "stopped"].contains(x)
                }) || ["哭了", "流泪", "发抖", "摔了", "离开了", "停止了"]
                    .iter()
                    .any(|x| t.contains(x)))
            {
                out.push((i, key(i)));
            }
        } else if i["kind"] == kind {
            out.push((i, key(i)));
        }
    }
    out
}
fn fit(current: &Value, h: &Value, dim: &str) -> &'static str {
    if dim == "RESTRICTION" {
        return "NOT_APPLICABLE";
    }
    let a = features(current, dim);
    let b = features(h, dim);
    if a.is_empty() || b.is_empty() {
        return "UNKNOWN";
    }
    let ak = a.iter().map(|x| x.1.as_str()).collect::<BTreeSet<_>>();
    let bk = b.iter().map(|x| x.1.as_str()).collect::<BTreeSet<_>>();
    if ak == bk {
        "MATCH"
    } else if ak.intersection(&bk).next().is_some() {
        "PARTIAL_MATCH"
    } else if ak.iter().any(|x| bk.iter().any(|y| opposite(x, y))) {
        "DIFFERENT"
    } else if a.iter().any(|x| {
        b.iter()
            .any(|y| norm(s(x.0, "meaning")) == norm(s(y.0, "meaning")))
    }) {
        "PARTIAL_MATCH"
    } else {
        "UNKNOWN"
    }
}

pub(crate) async fn validate(
    doc: &Workspace,
    ground_id: &str,
    ground: &Value,
    tx: &mut Transaction<'_, Sqlite>,
) -> Result<(), PersistenceError> {
    let receipts = array(&ground["comparisons"])?;
    let marked = receipts
        .iter()
        .any(|c| c["reviewedBy"] == "TASK028_DETERMINISTIC");
    let Some(b) = ground.get("historyAssessment") else {
        return if marked { Err(fail()) } else { Ok(()) };
    };
    if !marked
        || receipts
            .iter()
            .any(|c| c["reviewedBy"] != "TASK028_DETERMINISTIC")
        || b["version"] != "HC-v1"
        || b["limits"]["historyAllowed"] != true
    {
        return Err(fail());
    }
    let p = &b["proposition"];
    let frame = &ground["frame"];
    if p["origin"] != "TASK024_SOURCE_BOUNDED_PROPOSITION"
        || p["scope"] != *frame
        || p["statement"] != frame["claim"]
    {
        return Err(fail());
    }
    let comparisons = array(&b["comparisons"])?;
    let assessments = array(&b["assessments"])?;
    if b["outcome"] != "ASSESSED"
        || comparisons.len() != receipts.len()
        || assessments.len() != receipts.len()
        || receipts.len() > 13
    {
        return Err(fail());
    }
    let mut unique = BTreeSet::new();
    let semantic = |id: &str| {
        doc.nodes
            .iter()
            .find(|n| {
                n.kind == "SEMANTIC_PROPOSAL"
                    && n.validity == "CURRENT"
                    && n.payload.as_ref().is_some_and(|p| p["sourceId"] == id)
            })
            .and_then(|n| n.payload.as_ref())
    };
    let current_id = s(&p["sourceBasis"][0], "sourceId");
    let current = semantic(current_id).ok_or_else(fail)?;
    let current_root = doc
        .nodes
        .iter()
        .find(|n| {
            n.kind == "RAW_SOURCE"
                && n.payload
                    .as_ref()
                    .is_some_and(|p| p["raw"]["id"] == current_id)
        })
        .and_then(|n| n.payload.as_ref())
        .ok_or_else(fail)?;
    let current_words = s(&current_root["raw"], "text").to_lowercase();
    if ((current_words.contains("别翻")
        || current_words.contains("别拿")
        || current_words.contains("别比较"))
        && ["以前", "历史", "工作"]
            .iter()
            .any(|x| current_words.contains(x)))
        || ([
            "do not compare",
            "don't compare",
            "do not use",
            "don't use",
            "do not search",
            "don't search",
        ]
        .iter()
        .any(|x| current_words.contains(x))
            && ["history", "past", "work"]
                .iter()
                .any(|x| current_words.contains(x)))
    {
        return Err(fail());
    }
    let target = items(current)
        .into_iter()
        .find(|i| i["id"] == p["target"]["itemId"])
        .ok_or_else(fail)?;
    // Mirror the intake restriction transactionally. This is not a new language
    // classifier; only Task028's existing closed literal decision keys may be automatic.
    if target["kind"]=="decision" && !["decision:accept:extra-work-opportunity","decision:decline:extra-work-opportunity"].contains(&key(target).as_str()) {
        return Err(fail());
    }
    if target["support"]["excerpt"] != frame["claim"]
        || target["id"] != frame["relevanceItemId"]
        || p["target"]["kind"] != target["kind"]
        || p["target"]["key"] != key(target)
        || ![
            "decision",
            "emotion",
            "experiencedState",
            "thought",
            "reflection",
        ]
        .contains(&s(target, "kind"))
    {
        return Err(fail());
    }
    let conditions = keys(current, "event");
    if conditions.is_empty() {
        return Err(fail());
    }
    let condition_refs = array(&p["conditions"])?;
    if condition_refs
        .iter()
        .map(|r| s(r, "key").to_owned())
        .collect::<BTreeSet<_>>()
        != conditions
    {
        return Err(fail());
    }
    let source_basis = array(&p["sourceBasis"])?;
    let expected_basis = items(current)
        .into_iter()
        .filter(|i| i["kind"] == "event" || i["id"] == target["id"])
        .map(|i| s(i, "id"))
        .collect::<BTreeSet<_>>();
    if source_basis
        .iter()
        .map(|b| s(b, "itemId"))
        .collect::<BTreeSet<_>>()
        != expected_basis
        || source_basis.iter().any(|b| {
            b["sourceId"] != current_id
                || items(current)
                    .into_iter()
                    .find(|i| i["id"] == b["itemId"])
                    .is_none_or(|i| b["key"] != key(i))
        })
    {
        return Err(fail());
    }
    let current_revision: Option<i64> = sqlx::query_scalar(
        "SELECT revision FROM history_semantics WHERE source_id=? AND state='CURRENT'",
    )
    .bind(current_id)
    .fetch_optional(&mut **tx)
    .await?;
    let current_revision = current_revision.ok_or_else(fail)?;
    for r in condition_refs {
        if r["sourceId"] != current_id
            || r["semanticRevision"] != current_revision
            || items(current)
                .into_iter()
                .find(|i| i["id"] == r["itemId"] && i["kind"] == "event")
                .is_none_or(|i| r["key"] != key(i))
        {
            return Err(fail());
        }
    }
    for c in comparisons {
        let id = s(c, "historicalSourceId");
        if !unique.insert(id)
            || c["currentSourceId"] != current_id
            || c["authority"] != "SOURCE_COMPARISON_NOT_EVIDENCE"
            || c["permitted"] != true
        {
            return Err(fail());
        }
        if array(&b["limits"]["excludedSources"])?
            .iter()
            .any(|x| x == id || x == current_id)
        {
            return Err(fail());
        }
        let h = semantic(id).ok_or_else(fail)?;
        // All native indexed semantics must still be the frozen CURRENT revision.
        let exists: i64 =
            sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='history_semantics'")
                .fetch_one(&mut **tx)
                .await?;
        if exists == 0 {
            return Err(fail());
        }
        let row: Option<(String, i64, String)> =
            sqlx::query_as("SELECT wire,revision,state FROM history_semantics WHERE source_id=?")
                .bind(id)
                .fetch_optional(&mut **tx)
                .await?;
        let (wire, revision, state) = row.ok_or_else(fail)?;
        if state != "CURRENT"
            || c["historicalSemanticRevision"] != revision
            || c["currentSemanticRevision"] != current_revision
            || serde_json::from_str::<Value>(&wire).map_err(|_| fail())? != h["wire"]
        {
            return Err(fail());
        }
        let dims = array(&c["dimensions"])?;
        if dims.len() != 9
            || dims
                .iter()
                .map(|d| s(d, "dimension"))
                .collect::<BTreeSet<_>>()
                .len()
                != 9
        {
            return Err(fail());
        }
        for d in dims {
            if ![
                "SITUATION",
                "PEOPLE",
                "DECISION",
                "EMOTION",
                "EXPERIENCED_STATE",
                "BEHAVIOR",
                "REASON",
                "OUTCOME",
                "RESTRICTION",
            ]
            .contains(&s(d, "dimension"))
                || d["fit"] != fit(current, h, s(d, "dimension"))
            {
                return Err(fail());
            }
            let shared = features(current, s(d, "dimension"))
                .iter()
                .any(|a| features(h, s(d, "dimension")).iter().any(|b| a.1 == b.1));
            let rule = match s(d, "fit") {
                "NOT_APPLICABLE" => "CURRENT_ACCESS_LIMIT_CHECKED_SEPARATELY",
                "MATCH" => "EXACT_REPORTED_SOURCE_FIT",
                "DIFFERENT" => "EXPLICIT_OPPOSITE_SOURCE_CONTENT",
                "PARTIAL_MATCH" if shared => "SHARED_CONTENT_WITH_UNMATCHED_CONTEXT",
                "PARTIAL_MATCH" => "PROPOSED_MEANING_OVERLAP_NOT_DIRECT_SOURCE_FIT",
                _ => "MISSING_OR_INCOMPARABLE_SOURCE_SUPPORTED_CONTENT",
            };
            if d["rule"] != rule {
                return Err(fail());
            }
            for (side, source, source_id) in
                [("current", current, current_id), ("historical", h, id)]
            {
                let expected = features(source, s(d, "dimension"))
                    .iter()
                    .map(|(i, k)| format!("{}:{k}", s(i, "id")))
                    .collect::<BTreeSet<_>>();
                let actual = array(&d[side])?
                    .iter()
                    .map(|r| format!("{}:{}", s(r, "itemId"), s(r, "key")))
                    .collect::<BTreeSet<_>>();
                if expected != actual {
                    return Err(fail());
                }
                for r in array(&d[side])? {
                    let i = items(source)
                        .into_iter()
                        .find(|i| i["id"] == r["itemId"])
                        .ok_or_else(fail)?;
                    if r["sourceId"] != source_id
                        || r["key"] != key(i)
                            && !(d["dimension"] == "PEOPLE"
                                && s(r, "key").starts_with("person:")
                                && norm(s(&i["support"], "excerpt"))
                                    .contains(s(r, "key").trim_start_matches("person:")))
                    {
                        return Err(fail());
                    }
                    if side == "historical" && r.get("semanticRevision") != Some(&json!(revision)) {
                        return Err(fail());
                    }
                }
            }
        }
        // Promotion derives from actual source keys, never supplied MATCH/rank flags.
        let context_same = keys(h, "event") == conditions;
        let additional_difference = ["reason", "experiencedState"].iter().any(|kind| {
            let a = keys(current, kind);
            let b = keys(h, kind);
            !a.is_empty() && !b.is_empty() && a != b
        });
        let person_difference = dims.iter().any(|d| {
            d["dimension"] == "PEOPLE"
                && d["current"].as_array().is_some_and(|x| !x.is_empty())
                && d["historical"].as_array().is_some_and(|x| !x.is_empty())
                && d["fit"] != "MATCH"
        });
        let matches = items(h)
            .into_iter()
            .filter(|i| i["kind"] == target["kind"] && key(i) == key(target))
            .collect::<Vec<_>>();
        let contrary = items(h)
            .into_iter()
            .filter(|i| i["kind"] == target["kind"] && opposite(&key(i), &key(target)))
            .collect::<Vec<_>>();
        let context_opposite = conditions
            .iter()
            .any(|a| keys(h, "event").iter().any(|b| opposite(a, b)));
        let role = if !context_same {
            if context_opposite {
                "CONTEXT_DIFFERENCE"
            } else {
                "UNKNOWN"
            }
        } else if additional_difference || person_difference {
            "CONTEXT_DIFFERENCE"
        } else if !matches.is_empty() && !contrary.is_empty() {
            "UNKNOWN"
        } else if !contrary.is_empty() {
            "COUNTEREVIDENCE"
        } else if !matches.is_empty() {
            "SUPPORTING"
        } else {
            "UNKNOWN"
        };
        let rationale = if !context_same {
            if keys(h, "event").is_empty() {
                "HISTORICAL_CONTEXT_UNKNOWN"
            } else {
                "CONTEXT_NOT_ESTABLISHED_AS_SAME"
            }
        } else if additional_difference || person_difference {
            "EXPLICIT_ADDITIONAL_CONTEXT_DIFFERS"
        } else if !matches.is_empty() && !contrary.is_empty() {
            "SOURCE_CONTAINS_CONFLICTING_TARGET_REPORTS"
        } else if !contrary.is_empty() {
            "SAME_EXPLICIT_CONTEXT_OPPOSITE_DECISION"
        } else if !matches.is_empty() {
            "SAME_EXPLICIT_CONTEXT_SAME_REPORTED_TARGET"
        } else {
            "NO_DIRECT_COMPARABLE_SOURCE_FIT"
        };
        let a = assessments
            .iter()
            .find(|a| a["sourceId"] == id)
            .ok_or_else(fail)?;
        let receipt = receipts
            .iter()
            .find(|r| r["sourceId"] == id)
            .ok_or_else(fail)?;
        if a["propositionId"] != p["propositionId"]
            || a["comparisonId"] != c["comparisonId"]
            || a["role"] != role
            || receipt["role"] != role
            || a["reason"] != rationale
            || receipt["reason"] != a["reason"]
        {
            return Err(fail());
        }
        let root = doc
            .nodes
            .iter()
            .find(|n| {
                n.kind == "RAW_SOURCE" && n.payload.as_ref().is_some_and(|p| p["raw"]["id"] == id)
            })
            .and_then(|n| n.payload.as_ref())
            .ok_or_else(fail)?;
        let lineage = if let Some(e) = root["episodeId"].as_str() {
            format!("episode:{e}")
        } else {
            format!("raw:{id}")
        };
        if a["evidenceLineageId"] != lineage {
            return Err(fail());
        }
        let set = doc
            .nodes
            .iter()
            .find(|n| n.kind == "EVIDENCE_SET" && n.dependencies.contains(&ground_id.to_owned()))
            .and_then(|n| n.payload.as_ref())
            .ok_or_else(fail)?;
        let entry = array(&set["entries"])?
            .iter()
            .find(|e| e["source"]["sourceId"] == id)
            .ok_or_else(fail)?;
        if entry["assessmentId"] != a["assessmentId"]
            || entry["propositionId"] != p["propositionId"]
            || entry["evidenceLineageId"] != lineage
            || entry["role"] != a["role"]
            || entry["context"] != receipt["context"]
            || entry["rationale"] != a["reason"]
        {
            return Err(fail());
        }
        let rawtime = root["raw"]["submittedAtMs"].as_i64().ok_or_else(fail)?;
        if c["temporal"]["historicalCapturedAt"] != rawtime
            || c["temporal"].get("historicalReportedDate") != root["reportedTime"].get("isoDate")
        {
            return Err(fail());
        }
        if ["SUPPORTING", "COUNTEREVIDENCE"].contains(&role) {
            let expected = items(h)
                .into_iter()
                .map(|i| s(i, "id"))
                .collect::<BTreeSet<_>>();
            let actual = array(&a["itemIds"])?
                .iter()
                .filter_map(Value::as_str)
                .collect::<BTreeSet<_>>();
            if expected != actual
                || a["fit"] != "DIRECT"
                || receipt["context"] != "SAME_REVIEWED_CONTEXT"
                || array(&receipt["itemIds"])? != array(&a["itemIds"])?
            {
                return Err(fail());
            }
        }
        // Native textual scope enforcement (including misbehaving retrievers).
        for topic in array(&b["limits"]["excludedTopics"])? {
            let t = topic.as_str().ok_or_else(fail)?;
            let text = s(&root["raw"], "text").to_lowercase();
            let excluded = match t {
                "work" => ["work", "job", "office", "career", "工作", "职场"]
                    .iter()
                    .any(|w| text.contains(w)),
                "study" => [
                    "class", "course", "study", "semester", "课程", "学业", "学期",
                ]
                .iter()
                .any(|w| text.contains(w)),
                _ => text.contains(&t.to_lowercase()),
            };
            if excluded {
                return Err(fail());
            }
        }
    }
    Ok(())
}
