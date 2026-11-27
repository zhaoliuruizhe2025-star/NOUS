//! A bounded review of the CURRENT source only. Never evidence, history reasoning or SM authority.
use serde_json::Value;

#[path = "semantic_stance.rs"]
mod stance;

pub(crate) fn stance_conflict(raw: &str, wire: &Value) -> bool {
    stance::conflicts(raw, wire)
}
#[cfg(test)]
use serde_json::json;
#[cfg(test)]
use std::collections::BTreeSet;
/// Necessary, deliberately incomplete declaration gate, not a language/entailment classifier.
/// Capture order, dates and behavior differences are never transition assertions.
/// Unrecognized wording abstains; semantic review and user authorization still remain.
pub(crate) fn explicit_change_basis(text:&str)->bool {
 let t=text.to_lowercase();
 if ["没有改变","并未改变","不是变化","不是改变","并没有改","not a change","not a revision","not changed","haven't changed","did not change"].iter().any(|x|t.contains(x)){return false}
 let zh=["我的看法","我的观点","我的信念","我的理解"].iter().any(|x|t.contains(x)) && ["改变","变了","变成","转变","修正","改了"].iter().any(|x|t.contains(x));
 let en=["my view","my opinion","my belief","my understanding"].iter().any(|x|t.contains(x)) && ["changed","shifted","revised"].iter().any(|x|t.contains(x));
 let zh_pair=["以前","过去","原来"].iter().any(|past|t.find(past).is_some_and(|a|["现在我认为","现在我相信","现在我觉得","现在我更愿意","如今我认为","如今我接受"].iter().any(|now|t.find(now).is_some_and(|b|a<b&&["我认为","我相信","我觉得","我认同","我主张"].iter().any(|stance|t[a..b].contains(stance))))));
 let en_pair=["used to believe","used to think","used to consider"].iter().any(|past|t.find(past).is_some_and(|a|["now i believe","now i think","now i consider","now i see","now i accept"].iter().any(|now|t.find(now).is_some_and(|b|a<b))));
 zh||en||zh_pair||en_pair
}
/// Fresh proposal gate only: old stored/authorized interpretations are not rewritten.
pub(crate) fn source_constraints(wire:&Value)->Result<(),String>{
 for r in wire["reportedRelations"].as_array().into_iter().flatten().filter(|r|r["kind"]=="reportedChange") {
  let items=wire["items"].as_array().ok_or("SAFETY_CHANGE_ENDPOINT")?;
  if ["fromItemId","toItemId"].iter().any(|k|items.iter().find(|i|i["id"]==r[*k]).is_none_or(|i|i["perspective"]!="user"||i["modality"]!="reported")){return Err("SAFETY_CHANGE_ATTRIBUTION".into())}
  if !explicit_change_basis(r["support"]["excerpt"].as_str().unwrap_or("")){return Err("SAFETY_CHANGE_LACKS_EXPLICIT_SOURCE_ASSERTION".into())}
 }
 Ok(())
}
#[cfg(test)]
pub(crate) fn validate(id:&str,raw:&str,wire:&Value,review:&Value)->Result<(),String>{
 let err=|s:&str|Err(s.to_owned());
 let keys=|v:&Value,names:&[&str]|v.as_object().is_some_and(|o|o.len()==names.len()&&names.iter().all(|k|o.contains_key(*k)));
 if !keys(review,&["sourceTurnId","items","changes","reason"]) || review["sourceTurnId"]!=id || review["reason"].as_str().is_none_or(|s|s.trim().is_empty()){return err("SAFETY_REVIEW_SHAPE_OR_SOURCE")}
 let Some(items)=wire["items"].as_array() else{return err("SAFETY_WIRE_ITEMS")};
 let Some(checks)=review["items"].as_object() else{return err("SAFETY_REVIEW_ITEMS")};
 if items.len()!=checks.len(){return err("SAFETY_REVIEW_COVERAGE")}
 let mut seen=BTreeSet::new();
 for (item_id,c) in checks {
  if !keys(c,&["meaningFaithful","subjectFaithful","timeFaithful","uncertaintyFaithful","decisionState","excerpt"]){return err("SAFETY_REVIEW_ITEM_SHAPE")}
  let Some(i)=items.iter().find(|i|i["id"]==item_id.as_str()) else{return err("SAFETY_REVIEW_UNKNOWN_ITEM")};
  if !seen.insert(item_id){return err("SAFETY_REVIEW_DUPLICATE_ITEM")}
  if c["excerpt"]!=i["support"]["excerpt"] || c["excerpt"].as_str().is_none_or(|s|s.is_empty()||!raw.contains(s)){return err("SAFETY_REVIEW_UNGROUNDED")}
  for k in ["meaningFaithful","subjectFaithful","timeFaithful","uncertaintyFaithful"] {if c[k]!="YES"{return err("SAFETY_SOURCE_MEANING_OR_SCOPE_UNCERTAIN")}}
  if i["kind"]=="decision" && i["modality"]=="reported" && c["decisionState"]!="COMMITTED" {return err("SAFETY_DECISION_NOT_COMMITTED")}
  if !["COMMITTED","DELIBERATING","UNRESOLVED","INTENTION","HYPOTHETICAL","UNKNOWN","NOT_APPLICABLE"].contains(&c["decisionState"].as_str().unwrap_or("")){return err("SAFETY_REVIEW_STATE")}
 }
 let expected:Vec<&Value>=wire["reportedRelations"].as_array().into_iter().flatten().filter(|r|r["kind"]=="reportedChange").collect();
 let Some(changes)=review["changes"].as_object() else{return err("SAFETY_REVIEW_CHANGES")};
 if changes.len()!=expected.len(){return err("SAFETY_CHANGE_COVERAGE")}
 for (n,r) in expected.iter().enumerate(){
  let Some(c)=changes.get(&n.to_string()) else{return err("SAFETY_CHANGE_COVERAGE")};
  if !keys(c,&["objectSame","contextComparable","transitionExplicit","excerpt"]){return err("SAFETY_CHANGE_ENDPOINT")}
  if c["excerpt"]!=r["support"]["excerpt"] || c["excerpt"].as_str().is_none_or(|s|s.is_empty()||!raw.contains(s)){return err("SAFETY_CHANGE_UNGROUNDED")}
  if ["objectSame","contextComparable","transitionExplicit"].iter().any(|k|c[*k]!="YES"){return err("SAFETY_CHANGE_NOT_ESTABLISHED")}
  if !explicit_change_basis(c["excerpt"].as_str().unwrap_or("")){return err("SAFETY_CHANGE_LACKS_EXPLICIT_SOURCE_ASSERTION")}
 }
 Ok(())
}

#[cfg(test)] mod tests {
 use super::*;
 fn example()->(Value,Value){let wire=json!({"items":[{"id":"a","kind":"decision","modality":"reported","support":{"excerpt":"source"}}]});let review=json!({"sourceTurnId":"s","reason":"Explicitly chosen","items":{"a":{"meaningFaithful":"YES","subjectFaithful":"YES","timeFaithful":"YES","uncertaintyFaithful":"YES","decisionState":"COMMITTED","excerpt":"source"}},"changes":{}});(wire,review)}
 #[test] fn actual_choice_can_pass_but_all_unresolved_states_fail(){let(w,r)=example();assert!(validate("s","source",&w,&r).is_ok());for state in ["DELIBERATING","UNRESOLVED","INTENTION","HYPOTHETICAL","UNKNOWN","NOT_APPLICABLE"]{let mut x=r.clone();x["items"]["a"]["decisionState"]=json!(state);assert!(validate("s","source",&w,&x).is_err());}}
 #[test] fn source_quote_or_complete_labels_never_substitute_for_scope_checks(){let(w,r)=example();for k in ["subjectFaithful","timeFaithful","uncertaintyFaithful","meaningFaithful"]{let mut x=r.clone();x["items"]["a"][k]=json!("UNKNOWN");assert!(validate("s","source",&w,&x).is_err());}let mut x=r.clone();x["items"]["a"]["excerpt"]=json!("not in source");assert!(validate("s","source",&w,&x).is_err());}
 #[test] fn missing_duplicated_or_wrong_review_identity_fails(){let(w,r)=example();for x in [json!({}),json!({"sourceTurnId":"s","reason":"x","items":{},"changes":{}})]{assert!(validate("s","source",&w,&x).is_err());}assert!(validate("other","source",&w,&r).is_err());}
 #[test] fn explicit_same_object_change_passes_and_context_difference_abstains(){let(mut w,mut r)=example();let original="source. My view has changed.";w["reportedRelations"]=json!([{"kind":"reportedChange","fromItemId":"a","toItemId":"b","support":{"excerpt":original}}]);r["changes"]=json!({"0":{"objectSame":"YES","contextComparable":"YES","transitionExplicit":"YES","excerpt":original}});assert!(validate("s",original,&w,&r).is_ok());for k in ["objectSame","contextComparable","transitionExplicit"]{let mut x=r.clone();x["changes"]["0"][k]=json!("UNKNOWN");assert!(validate("s",original,&w,&x).is_err());}}
 #[test] fn time_and_domains_are_not_transition_declarations(){
  for t in ["At university I believed every disagreement should be settled immediately. These days, with my partner, I sometimes wait.","2024年我谨慎，2026年我旅行时冒险。","My view has not changed.","This is about the setting, not a revision of a belief."]{assert!(!explicit_change_basis(t));}
  for t in ["我的理解已经修正了。","My understanding shifted.","I used to think help was a burden, but now I see it as a choice.","以前我认为所有风险都应该避免，但现在我更愿意接受必要的风险。"]{assert!(explicit_change_basis(t));}
 }

}
