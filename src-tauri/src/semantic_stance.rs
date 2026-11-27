//! Deterministic checks for a few explicit bilingual stance and attribution constructions.
//! The same source grammar and cases are exercised at the frontend adapter.
use regex::{Regex, RegexBuilder};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Definition {
    clause: String,
    independent_clause: String,
    inference: String,
    quote: String,
    reported: String,
    negative: String,
    uncertainty: String,
    certainty: String,
    disavowal: String,
    stance: String,
    opposing_stances: Vec<[String; 2]>,
    lead: String,
    contractions: BTreeMap<String, String>,
}

struct Rules {
    clause: Regex,
    independent_clause: Regex,
    inference: Regex,
    quote: Regex,
    reported: Regex,
    negative: Regex,
    uncertainty: Regex,
    certainty: Regex,
    disavowal: Regex,
    stance: Regex,
    lead: Regex,
    words: Regex,
    opposing_stances: Vec<[String; 2]>,
    contractions: BTreeMap<String, String>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let d: Definition = serde_json::from_str(include_str!(
            "../../src/app/semantic_provider_assets/stance-boundaries.json"
        )).expect("stance boundary definitions");
        let compile = |pattern| RegexBuilder::new(pattern).case_insensitive(true)
            .build().expect("stance boundary expression");
        Rules {
            clause: compile(&d.clause),
            independent_clause: compile(&d.independent_clause),
            inference: compile(&d.inference),
            quote: compile(&d.quote),
            reported: compile(&d.reported),
            negative: compile(&d.negative),
            uncertainty: compile(&d.uncertainty),
            certainty: compile(&d.certainty),
            disavowal: compile(&d.disavowal),
            stance: compile(&d.stance),
            lead: compile(&d.lead),
            words: Regex::new(r"\b[a-z]+(?:'[a-z]+)?\b").expect("English word pattern"),
            opposing_stances: d.opposing_stances,
            contractions: d.contractions,
        }
    })
}

#[derive(Clone, Copy)]
struct Span<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

impl Span<'_> {
    fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }
}

fn spans<'a>(raw: &'a str, expression: &Regex) -> Vec<Span<'a>> {
    expression.find_iter(raw).filter_map(|found| {
        let text = found.as_str().trim();
        let start = found.start() + found.as_str().len() - found.as_str().trim_start().len();
        (!text.is_empty()).then_some(Span { start, end: start + text.len(), text })
    }).collect()
}

fn normalized(text: &str) -> String {
    let rules = rules();
    let lower = text.trim().to_lowercase().replace('’', "'");
    let body = rules.lead.replace(&lower, "");
    let body = body.trim_end_matches(['.', '!', '?', '。', '！', '？']);
    let expanded = rules.words.replace_all(body, |word: &regex::Captures<'_>| {
        let word = word.get(0).expect("word capture").as_str();
        rules.contractions.get(word).cloned().unwrap_or_else(|| word.to_owned())
    });
    let clean = expanded.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = rules.words.replace_all(&clean, |word: &regex::Captures<'_>| {
        match word.get(0).expect("word capture").as_str() {
            "you" => "i".to_owned(),
            "your" => "my".to_owned(),
            word => word.to_owned(),
        }
    });
    if let Some(rest) = clean.strip_prefix("i are ") { return format!("i am {rest}"); }
    if let Some(rest) = clean.strip_prefix("i were ") { return format!("i was {rest}"); }
    if let Some(rest) = clean.strip_prefix('你') { return format!("我{rest}"); }
    if let Some(rest) = clean.strip_prefix("i prefer having ")
        .or_else(|| clean.strip_prefix("i prefer to have ")) {
        return format!("i prefer {rest}");
    }
    clean.into_owned()
}

fn opposed(source: &str, meaning: &str, rules: &Rules) -> bool {
    let (Some(a), Some(b)) = (rules.stance.captures(source), rules.stance.captures(meaning)) else {
        return false;
    };
    fn phrase<'a>(c: &regex::Captures<'a>, en: usize, zh: usize) -> Option<&'a str> {
        c.get(en).or_else(|| c.get(zh)).map(|m| m.as_str())
    }
    if phrase(&a, 3, 6) != phrase(&b, 3, 6) { return false; }
    let from = phrase(&a, 2, 5);
    let to = phrase(&b, 2, 5);
    if from == to && phrase(&a, 1, 4).is_some() != phrase(&b, 1, 4).is_some() {
        return true;
    }
    rules.opposing_stances.iter().any(|[x, y]| {
        (from == Some(x.as_str()) && to == Some(y.as_str()))
            || (from == Some(y.as_str()) && to == Some(x.as_str()))
    })
}

fn same_predicate(left: &str, right: &str) -> bool {
    static ASPECT: OnceLock<Regex> = OnceLock::new();
    let aspect = ASPECT.get_or_init(|| Regex::new(r"([\u{3400}-\u{9fff}])了([\u{3400}-\u{9fff}])").unwrap());
    if aspect.replace(left, "$1$2") == aspect.replace(right, "$1$2") { return true; }

    let (Some((a, a_tail)), Some((b, b_tail))) = (left.split_once(' '), right.split_once(' ')) else {
        return false;
    };
    let letters = |word: &str| word.bytes().all(|b| b.is_ascii_lowercase());
    let inflects = |base: &str, form: &str| {
        form.strip_prefix(base).is_some_and(|end| matches!(end, "s" | "ed") || end == "d" && base.ends_with('e'))
    };
    a_tail == b_tail && letters(a) && letters(b) && (inflects(a, b) || inflects(b, a))
}

fn capture_scope<'a>(pattern: &Regex, subject: &'a str) -> Option<&'a str> {
    pattern.captures(subject)?.iter().skip(1).flatten().next().map(|m| m.as_str())
}

fn unlicensed_reversal(source: &str, meaning: &str, modality: &Value, rules: &Rules) -> bool {
    fn direct(text: &str) -> &str {
        text.strip_prefix("i ").or_else(|| text.strip_prefix('我')).unwrap_or(text)
    }
    if opposed(source, meaning, rules) { return true; }
    let s = capture_scope(&rules.negative, source);
    let m = capture_scope(&rules.negative, meaning);
    if (s.is_some_and(|p| m.is_none() && same_predicate(p, direct(meaning))))
        || (m.is_some_and(|p| s.is_none() && same_predicate(p, direct(source)))) { return true; }
    if modality != "reported" || rules.uncertainty.is_match(meaning) { return false; }
    let Some(p) = capture_scope(&rules.uncertainty, source) else { return false; };
    static NOT: OnceLock<Regex> = OnceLock::new();
    let not = NOT.get_or_init(|| Regex::new(r"\bnot ").unwrap());
    let assertion = rules.certainty.replace(meaning, "");
    not.replace(p, "") == not.replace(&assertion, "")
}

pub(super) fn conflicts(raw: &str, wire: &Value) -> bool {
    let rules = rules();
    let sentences = spans(raw, &rules.clause);
    let segments = spans(raw, &rules.independent_clause);
    let mut attribution = spans(raw, &rules.quote);
    let mut refusals = Vec::new();
    for sentence in sentences {
        if let Some(part) = segments.iter().find(|part| part.overlaps(sentence) &&
            rules.inference.is_match(part.text)) {
            refusals.push(Span { start: part.start, end: sentence.end, text: &raw[part.start..sentence.end] });
        }
    }
    for &part in &segments {
        if rules.reported.is_match(part.text) && !attribution.iter().any(|quote| quote.overlaps(part)) {
            attribution.push(part);
        }
    }

    wire["items"].as_array().into_iter().flatten().any(|item| {
        let Some(excerpt) = item["support"]["excerpt"].as_str().filter(|s| !s.is_empty()) else { return false };
        let meaning = normalized(item["meaning"].as_str().unwrap_or_default());
        raw.match_indices(excerpt).any(|(start, _)| {
            let support = Span { start, end: start + excerpt.len(), text: excerpt };
            let mut cited = segments.iter().filter(|part| part.overlaps(support));
            let independent = cited.clone().any(|part| support.contains(*part)
                && !refusals.iter().chain(&attribution).any(|scope| scope.overlaps(*part))
                && normalized(part.text) == meaning);
            if independent {
                return false;
            }
            if refusals.iter().any(|scope| scope.overlaps(support))
                && !(item["perspective"] == "user" && refusals.iter().any(|scope| {
                    support.contains(*scope) && normalized(scope.text) == meaning
                })) {
                return true;
            }
            if attribution.iter().any(|scope| scope.overlaps(support)) {
                let separate_disavowal = item["perspective"] == "user" && rules.disavowal.is_match(&meaning)
                    && cited.clone().any(|part| support.contains(*part)
                        && !attribution.iter().any(|scope| scope.overlaps(*part))
                        && rules.disavowal.is_match(&normalized(part.text)));
                if !separate_disavowal && (item["perspective"] != "quotedThirdParty" || item["endorsement"] == "explicit") {
                    return true;
                }
            }
            item["perspective"] == "user" && cited.any(|part| {
                unlicensed_reversal(&normalized(part.text), &meaning, &item["modality"], rules)
            })
        })
    })
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task104_bilingual_stance_replay_agrees_with_adapter() {
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../../tests/fixtures/task104-stance-replay.json"
        )).unwrap();
        for case in cases {
            let raw = case["raw"].as_str().unwrap();
            let wire = &case["wire"];
            crate::historical_retrieval::validate_wire(wire, "turn", raw).unwrap();
            assert_eq!(!conflicts(raw, wire), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }
}
