//! Use-specific cognition permissions. Model proposals cannot construct stance proofs.
use crate::cognitive_v2::Source;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
const SYSTEM: &str = include_str!("../../experiments/trustworthy-cognition/topic.system.txt");
const SCHEMA: &str = include_str!("../../experiments/trustworthy-cognition/topic.schema.json");
const KNOWLEDGE: &str = include_str!("../../experiments/trustworthy-cognition/knowledge.json");
const COPY: &str = include_str!("../../experiments/trustworthy-cognition/copy.json");
pub(crate) const PRODUCTION_QUALIFIED: bool = false;
pub(crate) const MAX_HISTORY: usize = 3;
pub(crate) const TTL_MS: i64 = 300_000;
pub(crate) fn contract() -> String {
    format!(
        "{:x}",
        Sha256::digest([SYSTEM, SCHEMA, "TRUST_USE_V1"].concat().as_bytes())
    )
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Topic {
    SelfDirection,
    DecisionBoundaries,
    EffortOutcome,
    DesireDuration,
    None,
    Unknown,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TopicProposal {
    pub topic: Topic,
    pub evidence: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum Attitude {
    Endorse,
    Withhold,
    Withdraw,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum ClaimKind {
    Believe,
    Think,
    Value,
}
/// Not Deserialize: an untrusted model/IPC value cannot mint this capability.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ExplicitClaim {
    kind: ClaimKind,
    act: Attitude,
    claim: String,
    start_byte: usize,
    end_byte: usize,
}
/// A finite whole-utterance grammar. The arbitrary quoted content is never simplified,
/// negated or interpreted. Extra clauses, role prefixes and nested quotes fail closed.
fn explicit(raw: &str) -> Option<ExplicitClaim> {
    let t = raw.trim();
    let t = t
        .strip_suffix('.')
        .or_else(|| t.strip_suffix('。'))
        .unwrap_or(t)
        .trim_end();
    let lowered = t.to_ascii_lowercase();
    let forms = [
        (
            "i no longer believe ",
            ClaimKind::Believe,
            Attitude::Withdraw,
        ),
        ("i do not believe ", ClaimKind::Believe, Attitude::Withhold),
        ("i believe ", ClaimKind::Believe, Attitude::Endorse),
        ("i no longer think ", ClaimKind::Think, Attitude::Withdraw),
        ("i do not think ", ClaimKind::Think, Attitude::Withhold),
        ("i think ", ClaimKind::Think, Attitude::Endorse),
        ("i no longer value ", ClaimKind::Value, Attitude::Withdraw),
        ("i do not value ", ClaimKind::Value, Attitude::Withhold),
        ("i value ", ClaimKind::Value, Attitude::Endorse),
        ("我不再相信", ClaimKind::Believe, Attitude::Withdraw),
        ("我不相信", ClaimKind::Believe, Attitude::Withhold),
        ("我相信", ClaimKind::Believe, Attitude::Endorse),
        ("我不再认为", ClaimKind::Think, Attitude::Withdraw),
        ("我不认为", ClaimKind::Think, Attitude::Withhold),
        ("我认为", ClaimKind::Think, Attitude::Endorse),
        ("我不再重视", ClaimKind::Value, Attitude::Withdraw),
        ("我不重视", ClaimKind::Value, Attitude::Withhold),
        ("我重视", ClaimKind::Value, Attitude::Endorse),
    ];
    for (head, kind, act) in forms {
        if !lowered.starts_with(head) {
            continue;
        }
        let q = t[head.len()..].trim();
        let open = q.chars().next()?;
        let close = match open {
            '“' => '”',
            '「' => '」',
            '"' => '"',
            '‘' => '’',
            '\'' => '\'',
            _ => return None,
        };
        let inner = q.strip_prefix(open)?.strip_suffix(close)?;
        if inner.trim().is_empty()
            || inner.len() > 2048
            || inner.chars().any(|c| {
                matches!(
                    c,
                    '“' | '”' | '「' | '」' | '"' | '‘' | '’' | '\'' | '\n' | '\r'
                )
            })
        {
            return None;
        }
        let start = raw.len() - raw.trim_start().len()
            + head.len()
            + (t[head.len()..].len() - t[head.len()..].trim_start().len())
            + open.len_utf8();
        return Some(ExplicitClaim {
            kind,
            act,
            claim: inner.into(),
            start_byte: start,
            end_byte: start + inner.len(),
        });
    }
    None
}
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Understanding {
    pub source: Source,
    pub topic: Option<TopicProposal>,
    proof: Option<ExplicitClaim>,
    pub structure_valid: bool,
    pub created_at_ms: i64,
    pub contract: String,
}
impl Understanding {
    pub fn fresh(&self, current: &Source, now: i64) -> bool {
        self.source == *current
            && current.allowed
            && now >= self.created_at_ms
            && now - self.created_at_ms <= TTL_MS
            && self.contract == contract()
    }
    pub fn permits_exploration(&self) -> bool {
        self.source.allowed && self.topic.is_some()
    }
    pub fn permits_source_comparison(&self) -> bool {
        self.source.allowed && self.proof.is_some()
    }
    // There is intentionally no authorize/persist/model-belief conversion method.
}
pub(crate) fn understand(source: Source, proposal: Option<Value>, now: i64) -> Understanding {
    let parsed = proposal.and_then(|v| serde_json::from_value::<TopicProposal>(v).ok());
    let valid = parsed.is_some();
    let available = source.allowed && !source.text.trim().is_empty() && source.text.len() <= 8192;
    let topic = parsed.filter(|p| {
        available
            && !matches!(p.topic, Topic::None | Topic::Unknown)
            && p.evidence
                .as_ref()
                .is_some_and(|e| !e.trim().is_empty() && source.text.contains(e))
    });
    let proof = if available {
        explicit(&source.text)
    } else {
        None
    };
    Understanding {
        source,
        topic,
        proof,
        structure_valid: valid,
        created_at_ms: now,
        contract: contract(),
    }
}
pub(crate) fn payload(source: &str, seed: u32) -> Value {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    json!({"seed":seed,"temperature":0.2,"top_p":0.8,"top_k":20,"max_tokens":768,"stream":false,"cache_prompt":false,"chat_template_kwargs":{"enable_thinking":false},"messages":[{"role":"system","content":format!("{SYSTEM}\nJSON schema: {schema}")},{"role":"user","content":json!({"source":source}).to_string()}],"response_format":{"type":"json_schema","json_schema":{"name":"nous_topic_v1","schema":schema}}})
}
#[derive(Default)]
pub(crate) struct Cache {
    entries: BTreeMap<String, Understanding>,
}
impl Cache {
    pub fn insert(&mut self, r: Understanding) {
        if self.entries.len() >= 24 {
            if let Some(id) = self
                .entries
                .iter()
                .min_by_key(|(_, r)| r.created_at_ms)
                .map(|(id, _)| id.clone())
            {
                self.entries.remove(&id);
            }
        }
        self.entries.insert(r.source.id.clone(), r);
    }
    pub fn get(&mut self, s: &Source, now: i64) -> Option<Understanding> {
        if self.entries.get(&s.id).is_some_and(|r| r.fresh(s, now)) {
            self.entries.get(&s.id).cloned()
        } else {
            self.entries.remove(&s.id);
            None
        }
    }
    pub fn sources(&self) -> Vec<Source> {
        self.entries.values().map(|r| r.source.clone()).collect()
    }
    pub fn invalidate(&mut self, id: &str) {
        self.entries.remove(id);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Relation {
    RepeatedExpression,
    ExplicitWithdrawal,
    Withholding,
    ExplorationLink,
    NoRelation,
}
pub(crate) fn relation(a: &Understanding, b: &Understanding) -> Relation {
    if a.source.id == b.source.id || !a.source.allowed || !b.source.allowed {
        return Relation::NoRelation;
    }
    if let (Some(x), Some(y)) = (&a.proof, &b.proof) {
        if x.kind == y.kind && x.claim == y.claim {
            if x.act == Attitude::Endorse && y.act == Attitude::Endorse {
                return Relation::RepeatedExpression;
            }
            let (old, new) = if a.source.recorded_at_ms < b.source.recorded_at_ms {
                (x, y)
            } else {
                (y, x)
            };
            if a.source.recorded_at_ms != b.source.recorded_at_ms
                && old.act == Attitude::Endorse
                && new.act == Attitude::Withdraw
            {
                return Relation::ExplicitWithdrawal;
            }
            if (x.act == Attitude::Endorse && y.act == Attitude::Withhold)
                || (y.act == Attitude::Endorse && x.act == Attitude::Withhold)
            {
                return Relation::Withholding;
            }
        }
    }
    match (&a.topic, &b.topic) {
        (Some(x), Some(y)) if x.topic == y.topic => Relation::ExplorationLink,
        _ => Relation::NoRelation,
    }
}
fn copy(key: &str, lang: &str) -> String {
    let c: Value = serde_json::from_str(COPY).unwrap();
    c[key][if lang == "zh" { 0 } else { 1 }]
        .as_str()
        .unwrap()
        .into()
}
pub(crate) fn philosophy(u: &Understanding, lang: &str) -> Vec<Value> {
    let Some(t) = &u.topic else { return vec![] };
    let topic = serde_json::to_value(t.topic).unwrap();
    let k: Vec<Value> = serde_json::from_str(KNOWLEDGE).unwrap();
    k.into_iter().filter(|k|k["topics"].as_array().is_some_and(|topics|topics.contains(&topic))).take(2).map(|k|json!({"title":k["copy"][if lang=="zh"{"zh"}else{"en"}]["title"],"sentences":k["copy"][if lang=="zh"{"zh"}else{"en"}]["sentences"],"question":k["copy"][if lang=="zh"{"zh"}else{"en"}]["question"],"sources":[u.source],"knowledge":{"id":k["id"],"url":k["source"],"locator":k["locator"]}})).collect()
}
/// Public view has natural copy and sources, no trust scores or permission labels.
pub(crate) fn view(
    anchor: &Understanding,
    history: &[Understanding],
    current: &[Source],
    now: i64,
    lang: &str,
) -> Value {
    let fresh = |u: &Understanding| {
        current
            .iter()
            .find(|s| s.id == u.source.id)
            .is_some_and(|s| u.fresh(s, now))
    };
    if !fresh(anchor) {
        return json!({"format":"TRUST_VIEW_V1","source":null,"mirror":[],"philosophy":[],"empty":copy("raw_empty",lang)});
    }
    let mut seen = BTreeSet::new();
    let related: Vec<_> = history
        .iter()
        .filter(|u| u.source.id != anchor.source.id && fresh(u) && seen.insert(u.source.id.clone()))
        .take(MAX_HISTORY)
        .collect();
    let mut mirrors = vec![];
    for other in &related {
        let r = relation(anchor, other);
        let key = match r {
            Relation::RepeatedExpression => "repeat",
            Relation::ExplicitWithdrawal => "withdraw",
            Relation::Withholding => "withhold",
            Relation::ExplorationLink => "related",
            Relation::NoRelation => continue,
        };
        mirrors.push(json!({"title":copy(&format!("{key}_title"),lang),"sentences":[copy(&format!("{key}_text"),lang)],"question":null,"sources":[anchor.source,other.source]}));
    }
    let repeated: Vec<_> = related
        .iter()
        .filter(|u| relation(anchor, u) == Relation::RepeatedExpression)
        .map(|u| u.source.clone())
        .collect();
    if repeated.len() >= 2 {
        let mut sources = vec![anchor.source.clone()];
        sources.extend(repeated);
        mirrors.push(json!({"title":copy("group_title",lang),"sentences":[copy("group_text",lang)],"question":null,"sources":sources}));
    }
    let phi = philosophy(anchor, lang);
    let single = if mirrors.is_empty() {
        phi.first().cloned()
    } else {
        None
    };
    json!({"format":"TRUST_VIEW_V1","source":anchor.source,"mirror":mirrors,"single":single,"philosophy":phi,"explorationLabel":copy("possible",lang),"empty":copy("raw_empty",lang),"philosophyEmpty":copy("phi_empty",lang)})
}
#[cfg(test)]
mod tests {
    use super::*;
    fn s(id: &str, text: &str, at: i64) -> Source {
        Source {
            id: id.into(),
            text: text.into(),
            recorded_at_ms: at,
            version: "1".into(),
            allowed: true,
        }
    }
    fn u(id: &str, text: &str, at: i64) -> Understanding {
        understand(s(id, text, at), None, 1)
    }
    #[test]
    fn withheld_is_not_negated_and_role_hypothesis_cannot_mint_proof() {
        for text in [
            "假如我说“只要努力就必然成功”，那只是在扮演剧本里的角色，并不是我的看法。",
            "He says I believe \"P\".",
            "I believe \"P\", said the character.",
            "If I believe \"P\".",
            "I believe \"P\"...",
            "I believe \"P\". I was acting.",
        ] {
            assert!(!u("s", text, 1).permits_source_comparison(), "{text}");
        }
        let a = u("a", "I believe \"Not every compromise is harmful\".", 1);
        let b = u(
            "b",
            "I do not believe \"Not every compromise is harmful\".",
            2,
        );
        assert_eq!(relation(&a, &b), Relation::Withholding);
        assert_eq!(b.proof.unwrap().claim, "Not every compromise is harmful");
    }
    #[test]
    fn grammar_covers_arbitrary_content_without_model_labels() {
        let a = u("a", "我相信“如果双方愿意，就可以再试一次”。", 1);
        let b = u("b", "我不再相信“如果双方愿意，就可以再试一次”。", 2);
        assert_eq!(relation(&a, &b), Relation::ExplicitWithdrawal);
        let c = u("c", "我相信“双方愿意”。", 3);
        assert_eq!(relation(&a, &c), Relation::NoRelation);
        let proof = a.proof.unwrap();
        assert_eq!(
            &a.source.text[proof.start_byte..proof.end_byte],
            proof.claim
        );
    }
    #[test]
    fn poisoned_model_fields_do_not_grant_authority() {
        let a = understand(
            s("s", "A character is speaking, not me.", 1),
            Some(
                json!({"topic":"effort_outcome","evidence":"A character","voice":"self","polarity":"negative","strength":"definite","scope":"plain"}),
            ),
            1,
        );
        assert!(!a.structure_valid);
        assert!(!a.permits_source_comparison());
    }
    #[test]
    fn topic_relevance_is_not_proved_by_span_or_used_as_equivalence() {
        let topic = json!({"topic":"self_direction","evidence":"I choose"});
        let a = understand(
            s("a", "I choose the stage role.", 1),
            Some(topic.clone()),
            1,
        );
        let b = understand(s("b", "I choose how my days unfold.", 2), Some(topic), 1);
        assert!(a.permits_exploration());
        assert!(!a.permits_source_comparison());
        assert_eq!(relation(&a, &b), Relation::ExplorationLink); /* Semantic relevance still needs empirical review; this test does NOT label it correct. */
    }
    #[test]
    fn exact_repetition_and_multi_source_summary_remain_source_bound() {
        let a = u("a", "我相信“尝试可以带来理解”。", 1);
        let b = u("b", "我相信“尝试可以带来理解”。", 2);
        let c = u("c", "我相信“尝试可以带来理解”。", 3);
        assert_eq!(relation(&a, &b), Relation::RepeatedExpression);
        let v = view(
            &a,
            &[b.clone(), c.clone()],
            &[a.source.clone(), b.source, c.source],
            2,
            "zh",
        );
        assert_eq!(v["mirror"].as_array().unwrap().len(), 3);
        assert!(view(&a, &[], &[], 2, "zh")["source"].is_null());
    }
    #[test]
    fn stale_and_expired_cache_is_not_returned() {
        let mut cache = Cache::default();
        let a = u("a", "Uninterpreted source", 1);
        cache.insert(a.clone());
        let mut changed = a.source.clone();
        changed.version = "2".into();
        assert!(cache.get(&changed, 2).is_none());
        cache.insert(a.clone());
        assert!(cache.get(&a.source, TTL_MS + 2).is_none());
    }
}
