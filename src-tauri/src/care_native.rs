//! Offline Care routing. Uses the same bounded patterns as the frontend.
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Kind {
    Safety,
    Presence,
    Ordinary,
    CheckIn,
    None,
}

#[derive(Serialize)]
pub(crate) struct Reply {
    kind: Kind,
    signal: Option<&'static str>,
}

impl Reply {
    pub(crate) fn pauses_analysis(&self) -> bool {
        matches!(self.kind, Kind::Safety | Kind::Presence | Kind::CheckIn)
    }
}

#[derive(Deserialize)]
struct Rules {
    reported: String,
    #[serde(rename = "noReply")]
    no_reply: String,
    responses: Vec<ResponseRule>,
}

#[derive(Deserialize)]
struct ResponseRule {
    signal: String,
    pattern: String,
}

struct CareCatalog {
    reported: Regex,
    no_reply: Regex,
    responses: Vec<(String, Regex)>,
}

fn catalog() -> &'static CareCatalog {
    static CATALOG: OnceLock<CareCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../src/app/care_rules.json"))
            .expect("valid Care rules");
        CareCatalog {
            reported: Regex::new(&rules.reported).expect("valid attribution pattern"),
            no_reply: Regex::new(&rules.no_reply).expect("valid no-reply pattern"),
            responses: rules
                .responses
                .into_iter()
                .map(|rule| {
                    (
                        rule.signal,
                        Regex::new(&rule.pattern).expect("valid Care response pattern"),
                    )
                })
                .collect(),
        }
    })
}

fn without_quotes(text: &str) -> String {
    let mut output = String::new();
    let mut close = None;
    let mut previous = None;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(closer) = close {
            if ch == closer
                && (!matches!(ch, '\'' | '’')
                    || !chars.peek().is_some_and(char::is_ascii_alphabetic))
            {
                close = None;
                if previous
                    .is_some_and(|prior| matches!(prior, '。' | '.' | '!' | '！' | '?' | '？'))
                {
                    output.push('.');
                }
            }
        } else {
            close = match ch {
                '"' => Some('"'),
                '“' => Some('”'),
                '‘' => Some('’'),
                '「' => Some('」'),
                '『' => Some('』'),
                '\'' if previous.is_none_or(|prior: char| {
                    prior.is_whitespace() || matches!(prior, ':' | '：' | '(' | '[' | '{')
                }) =>
                {
                    Some('\'')
                }
                _ => None,
            };
            output.push(if close.is_some() { ' ' } else { ch });
        }
        previous = Some(ch);
    }
    output
}

fn signal(text: &str) -> Option<&'static str> {
    let catalog = catalog();
    let unquoted = without_quotes(text).to_lowercase().replace('’', "'");
    // Match attributed sentences before considering their subordinate clauses.
    let clauses = unquoted
        .split(['。', '.', '!', '！', '?', '？'])
        .map(str::trim)
        .filter(|sentence| !catalog.reported.is_match(sentence))
        .flat_map(|sentence| {
            let mut direct = true;
            sentence
                .split(['，', ',', '；', ';', '\n'])
                .map(str::trim)
                .map(move |clause| {
                    let item = (clause, direct);
                    direct = direct && catalog.no_reply.is_match(clause);
                    item
                })
        })
        .filter(|(clause, _)| !clause.is_empty() && !catalog.reported.is_match(clause))
        .collect::<Vec<_>>();
    catalog.responses.iter().find_map(|(key, pattern)| {
        clauses
            .iter()
            .any(|(clause, direct)| (key != "IMMEDIATE" || *direct) && pattern.is_match(clause))
            .then_some(key.as_str())
    })
}

pub(crate) fn reply(text: &str) -> Reply {
    let Some(signal) = signal(text) else {
        return Reply {
            kind: Kind::None,
            signal: None,
        };
    };
    let kind = match signal {
        "IMMEDIATE" | "SAFETY" => Kind::Safety,
        "PRESENCE" => Kind::Presence,
        "CHECK_IN" => Kind::CheckIn,
        _ => Kind::Ordinary,
    };
    Reply {
        kind,
        signal: Some(signal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn bounded_care_fixture_matches_each_guidance_key_in_both_languages() {
        let cases: Vec<Value> =
            serde_json::from_str(include_str!("../../tests/fixtures/task090-care-cases.json"))
                .unwrap();
        for case in cases {
            let expected = case["signal"].as_str();
            for locale in ["en", "zh-CN"] {
                let text = case[locale].as_str().unwrap();
                let actual = reply(text);
                assert_eq!(actual.signal, expected, "{text}");
                let wire = serde_json::to_value(&actual).unwrap();
                assert_eq!(wire["signal"].as_str(), expected, "{text}");
                assert!(wire.get("text").is_none());
                let kind = match expected {
                    Some("IMMEDIATE" | "SAFETY") => Kind::Safety,
                    Some("PRESENCE") => Kind::Presence,
                    Some("CHECK_IN") => Kind::CheckIn,
                    Some(_) => Kind::Ordinary,
                    None => Kind::None,
                };
                assert_eq!(actual.kind, kind, "{text}");
            }
        }
    }
}
