//! Task064 research path: bounded semantic projections, never authorized beliefs.
//! Compiled only for tests / isolated QA until empirical qualification succeeds.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub(crate) const MAX_HISTORY: usize = 3;
pub(crate) const CACHE_CAPACITY: usize = 24;
pub(crate) const TTL_MS: i64 = 300_000;
// A failed reliability gate must not be replaced with a per-example exception list.
pub(crate) const PRODUCTION_QUALIFIED: bool = false;
const PROJECTION: &str = include_str!("../../experiments/cognitive-architecture-v2/projection.system.txt");
const SCHEMA: &str = include_str!("../../experiments/cognitive-architecture-v2/projection.schema.json");
const VERIFY: &str = include_str!("../../experiments/cognitive-architecture-v2/verify.system.txt");
const VERIFY_SCHEMA: &str = include_str!("../../experiments/cognitive-architecture-v2/verify.schema.json");
const KNOWLEDGE: &str = include_str!("../../experiments/cognitive-architecture-v2/knowledge.json");
pub(crate) fn digest(s: &str) -> String { format!("{:x}", Sha256::digest(s.as_bytes())) }
pub(crate) fn contract() -> String { digest(&[PROJECTION,SCHEMA,VERIFY,VERIFY_SCHEMA].concat()) }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    pub id: String,
    pub text: String,
    pub recorded_at_ms: i64,
    // Derived by the host from existing semantic revision, origin and access state.
    pub version: String,
    pub allowed: bool,
}
impl Source { pub fn fingerprint(&self) -> String { digest(&serde_json::to_string(self).unwrap()) } }
macro_rules! vocabulary {
 ($name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
  #[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
  pub(crate) enum $name { $(#[serde(rename=$wire)] $variant),+ }
 };
}
vocabulary!(Facet { Choice=>"choice_matters", Effort=>"effort_sufficient", Desire=>"desire_sufficient", None=>"none", Unknown=>"unknown" });
vocabulary!(Voice { SelfVoice=>"self", Other=>"other", Mixed=>"mixed", Unknown=>"unknown" });
vocabulary!(Polarity { Positive=>"positive", Negative=>"negative", Unknown=>"unknown" });
vocabulary!(Strength { Definite=>"definite", Tentative=>"tentative", Imagined=>"imagined", Unknown=>"unknown" });
vocabulary!(Scope { Plain=>"plain", Bounded=>"bounded", Mixed=>"mixed", Unknown=>"unknown" });
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Projection {
 pub reading:String, pub facet:Facet, pub voice:Voice, pub polarity:Polarity, pub strength:Strength, pub scope:Scope,
}
impl Projection {
 pub fn candidate(&self)->bool {
  !self.reading.trim().is_empty() && self.reading.len()<=4096 &&
  !matches!(self.facet,Facet::None|Facet::Unknown) && self.voice==Voice::SelfVoice &&
  self.polarity!=Polarity::Unknown && matches!(self.strength,Strength::Definite|Strength::Tentative) &&
  matches!(self.scope,Scope::Plain|Scope::Bounded)
 }
}
vocabulary!(Verdict { Supported=>"supported", Unsupported=>"unsupported", Unknown=>"unknown" });
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Verification { pub reason:String, pub verdict:Verdict, pub voice_ok:bool, pub polarity_ok:bool, pub strength_ok:bool, pub scope_ok:bool }
impl Verification { fn supports(&self)->bool { !self.reason.trim().is_empty() && self.reason.len()<=4096 && self.verdict==Verdict::Supported && self.voice_ok && self.polarity_ok && self.strength_ok && self.scope_ok } }
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Reading { pub source:Source, pub projection:Projection, pub verification:Verification, pub contract:String, pub created_at_ms:i64 }
impl Reading {
 pub fn fresh(&self,now:i64,current:&Source)->bool { self.source.allowed && current.allowed && self.source==*current && self.contract==contract() && now>=self.created_at_ms && now-self.created_at_ms<=TTL_MS }
}
#[derive(Debug, Serialize)]
pub(crate) struct Assessment { pub structure_valid:bool, pub status:&'static str, pub reading:Option<Reading> }
pub(crate) fn assess(source:Source,proposal:Value,check:Option<Value>,now:i64)->Assessment {
 let Ok(p)=serde_json::from_value::<Projection>(proposal) else{return Assessment{structure_valid:false,status:"INVALID_STRUCTURE",reading:None}};
 if p.reading.trim().is_empty()||p.reading.len()>4096 {return Assessment{structure_valid:false,status:"INVALID_READING",reading:None};}
 if !source.allowed || source.text.trim().is_empty() || source.text.len()>8192 {return Assessment{structure_valid:true,status:"SOURCE_UNAVAILABLE",reading:None};}
 if !p.candidate(){return Assessment{structure_valid:true,status:"ABSTAIN",reading:None};}
 let Some(v)=check.and_then(|v|serde_json::from_value::<Verification>(v).ok()).filter(Verification::supports) else{return Assessment{structure_valid:true,status:"NOT_SEMANTICALLY_SUPPORTED",reading:None};};
 Assessment{structure_valid:true,status:"MODEL_AGREEMENT_ONLY",reading:Some(Reading{source,projection:p,verification:v,contract:contract(),created_at_ms:now})}
}
pub(crate) fn payload(source:&str,proposal:Option<&Value>,seed:u32)->Value {
 let (system,schema,body)=match proposal {
  Some(p)=>(VERIFY,VERIFY_SCHEMA,json!({"source":source,"proposal":p})),
  None=>(PROJECTION,SCHEMA,json!({"source":source})),
 };
 let schema:Value=serde_json::from_str(schema).unwrap();
 json!({"seed":seed,"temperature":0.2,"top_p":0.8,"top_k":20,"max_tokens":768,"stream":false,"cache_prompt":false,"chat_template_kwargs":{"enable_thinking":false},"messages":[{"role":"system","content":format!("{system}\nJSON schema: {schema}")},{"role":"user","content":body.to_string()}],"response_format":{"type":"json_schema","json_schema":{"name":"nous_reading_v2","schema":schema}}})
}
#[derive(Default)]
pub(crate) struct Cache { entries:BTreeMap<String,Reading> }
impl Cache {
 pub fn insert(&mut self,r:Reading) {
  if self.entries.len()>=CACHE_CAPACITY {if let Some(k)=self.entries.iter().min_by_key(|(_,r)|r.created_at_ms).map(|(k,_)|k.clone()){self.entries.remove(&k);}}
  self.entries.insert(r.source.id.clone(),r);
 }
 pub fn get(&mut self,current:&Source,now:i64)->Option<Reading> {
  if self.entries.get(&current.id).is_some_and(|r|r.fresh(now,current)){return self.entries.get(&current.id).cloned();}
  self.entries.remove(&current.id);None
 }
 pub fn invalidate(&mut self,id:&str){self.entries.remove(id);}
 pub fn clear(&mut self){self.entries.clear();}
 pub fn sources(&self)->Vec<Source>{self.entries.values().map(|r|r.source.clone()).collect()}
}
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all="snake_case")]
pub(crate) enum Relation { ContinuityOfStatedValue, SharedQualifiedConcern, ContextualDifference, OpposedStatementsNotProvenChange, Unrelated, InsufficientEvidence }
pub(crate) fn compare(a:&Reading,b:&Reading)->Relation {
 let (a,b)=(&a.projection,&b.projection);
 if a.facet!=b.facet {return Relation::Unrelated;}
 if !a.candidate()||!b.candidate(){return Relation::InsufficientEvidence;}
 if a.scope!=Scope::Plain||b.scope!=Scope::Plain {return Relation::ContextualDifference;}
 if a.strength!=Strength::Definite||b.strength!=Strength::Definite{return Relation::SharedQualifiedConcern;}
 if a.polarity!=b.polarity{return Relation::OpposedStatementsNotProvenChange;}
 // Same finite proposition, not equivalence of complete utterances or stable personality.
 Relation::ContinuityOfStatedValue
}
pub(crate) fn cards(r:&Reading,language:&str)->Value {
 let lang=if language=="zh"{"zh"}else{"en"};
 let facet=serde_json::to_value(r.projection.facet).unwrap();let pol=serde_json::to_value(r.projection.polarity).unwrap();
 let k:Vec<Value>=serde_json::from_str(KNOWLEDGE).unwrap();
 let selected:Vec<Value>=k.into_iter().filter(|k|k["facet"]==facet && k["polarities"].as_array().is_some_and(|p|p.contains(&pol))).take(2).map(|k|json!({"id":k["id"],"content":k["copy"][lang],"sourceId":r.source.id,"sourceFingerprint":r.source.fingerprint(),"knowledgeSource":k["source"],"knowledgeLocator":k["locator"],"distinction":k["distinction"],"authority":"EXTERNAL_KNOWLEDGE_NOT_USER_BELIEF"})).collect();
 json!(selected)
}
pub(crate) fn reflection(a:&Reading,b:&Reading,language:&str)->Value {
 let relation=compare(a,b);let zh=language=="zh";
 let (title,text)=match relation {
 Relation::ContinuityOfStatedValue=>if zh{("不同说法，同一个重视","这两条记录都明确表达了同一个有限立场。它们能支持一次思想上的延续线索，还不能证明所有情境下都如此。")}else{("Different words, a shared position","Both records explicitly express the same limited position. This supports a thread of continuity, without establishing that it holds in every situation.")},
 Relation::ContextualDifference=>if zh{("先看适用的条件","这两条记录涉及同一个问题，但至少一条带有自己的条件或情境。应先对照原话中的限制，不能据此宣布矛盾或思想改变。")}else{("Look at the conditions first","The records concern the same issue, but at least one has its own conditions or context. Those limits need comparing before calling this a contradiction or a change.")},
 Relation::OpposedStatementsNotProvenChange=>if zh{("表达的方向不同","这两条记录对同一个有限命题表达了不同方向。记录先后并不能单独证明你改变了观点；情境或后续纠正仍可能影响理解。")}else{("Different directions","These records express opposing positions on the same limited proposition. Their recording dates alone cannot establish a change of mind; context or a later correction may matter.")},
 _=>if zh{("保留尚不确定的部分","现有依据不足以判断思想的延续或改变。")}else{("Keep what is uncertain open","The available evidence does not establish continuity or change.")},
 };
 let position=match (a.projection.facet,a.projection.polarity,zh) {
 (Facet::Choice,Polarity::Positive,true)=>"能参与决定自己的生活，是重要的",
 (Facet::Choice,Polarity::Negative,true)=>"自己掌握生活方向，并不是自己重视的事",
 (Facet::Effort,Polarity::Positive,true)=>"努力足以保证成功",
 (Facet::Effort,Polarity::Negative,true)=>"努力并不能保证成功",
 (Facet::Desire,Polarity::Positive,true)=>"当下的吸引足以判断长期相伴是否合适",
 (Facet::Desire,Polarity::Negative,true)=>"当下的需要不足以判断长期相伴是否合适",
 (Facet::Choice,Polarity::Positive,false)=>"having a say in one's life matters",
 (Facet::Choice,Polarity::Negative,false)=>"directing one's own life is not valued",
 (Facet::Effort,Polarity::Positive,false)=>"effort guarantees success",
 (Facet::Effort,Polarity::Negative,false)=>"effort does not guarantee success",
 (Facet::Desire,Polarity::Positive,false)=>"present attraction establishes lasting fit",
 (Facet::Desire,Polarity::Negative,false)=>"present need does not establish lasting fit",
 _=>"unknown",
 };
 let text=if relation==Relation::ContinuityOfStatedValue {if zh{format!("这两条不同措辞的记录都表达了：{position}。这里能看见这项重视的延续，但还不能据此判断所有情境下的选择。 ")}else{format!("These differently worded records both express that {position}. This supports continuity in that position, without establishing choices in every context.")}}else{text.to_owned()};
 json!({"relation":relation,"title":title,"text":text,"sources":[a.source,b.source],"basis":{"facet":a.projection.facet,"polarities":[a.projection.polarity,b.projection.polarity],"strengths":[a.projection.strength,b.projection.strength],"scopes":[a.projection.scope,b.projection.scope]},"authorized":false})
}
/// Caller must supply fresh, access-checked snapshots for every referenced source.
/// Retrieval rank is only candidate order; it never proves a semantic relationship.
pub(crate) fn explore(anchor:&Reading,history:&[Reading],current:&[Source],now:i64,language:&str)->Value {
 let fresh=|r:&Reading|current.iter().find(|s|s.id==r.source.id).is_some_and(|s|r.fresh(now,s));
 if !fresh(anchor){return json!({"status":"SOURCES_CHANGED","mirror":[],"philosophy":[],"selfModelWrites":false});}
 let candidates:Vec<_>=history.iter().filter(|r|r.source.id!=anchor.source.id&&fresh(r)).take(MAX_HISTORY).filter(|r|!matches!(compare(anchor,r),Relation::Unrelated|Relation::InsufficientEvidence)).collect();
 let mirrors:Vec<_>=candidates.iter().map(|r|reflection(anchor,r,language)).collect();
 let continuity:Vec<_>=candidates.iter().filter(|r|compare(anchor,r)==Relation::ContinuityOfStatedValue).map(|r|json!({"id":r.source.id,"fingerprint":r.source.fingerprint(),"recordedAtMs":r.source.recorded_at_ms})).collect();
 json!({"status":"RESEARCH_MODEL_AGREEMENT_NOT_QUALIFIED","source":anchor.source,"mirror":mirrors,"philosophy":cards(anchor,language),"thread":{"facet":anchor.projection.facet,"supportingSources":continuity,"stableTrait":false,"beliefChangeProven":false},"selfModelWrites":false,"contract":contract(),"knowledgeVersion":digest(KNOWLEDGE),"productionQualified":PRODUCTION_QUALIFIED})
}
#[cfg(test)]
mod tests {
 use super::*;
 fn source()->Source{Source{id:"s".into(),text:"An authored synthetic source".into(),recorded_at_ms:1,version:"1".into(),allowed:true}}
 fn reading()->Reading{assess(source(),json!({"reading":"Synthetic engineering fixture","facet":"choice_matters","voice":"self","polarity":"positive","strength":"definite","scope":"plain"}),Some(json!({"reason":"Engineering fixture, not model evidence","verdict":"supported","voice_ok":true,"polarity_ok":true,"strength_ok":true,"scope_ok":true})),1).reading.unwrap()}
 #[test]fn strict_contract_and_no_semantic_claim_from_spans(){let s=source();assert!(!assess(s.clone(),json!({"evidence":s.text}),None,1).structure_valid);let r=reading();let p=serde_json::to_value(&r.projection).unwrap();assert!(assess(s,p,None,1).reading.is_none());assert!(!PRODUCTION_QUALIFIED);}
 #[test]fn context_and_uncertainty_prevent_false_equivalence(){let a=reading();let mut b=a.clone();b.projection.scope=Scope::Bounded;assert_eq!(compare(&a,&b),Relation::ContextualDifference);b.projection.scope=Scope::Plain;b.projection.strength=Strength::Tentative;assert_eq!(compare(&a,&b),Relation::SharedQualifiedConcern);b.projection.strength=Strength::Definite;b.projection.polarity=Polarity::Negative;assert_eq!(compare(&a,&b),Relation::OpposedStatementsNotProvenChange);}
 #[test]fn cache_invalidates_content_permission_revision_and_expiry(){for kind in 0..4{let mut cache=Cache::default();let r=reading();cache.insert(r.clone());let mut s=r.source;let now=match kind{0=>{s.text.push('!');2},1=>{s.allowed=false;2},2=>{s.version="2".into();2},_=>TTL_MS+2};assert!(cache.get(&s,now).is_none());}}
 #[test]fn missing_source_removes_explanation_and_knowledge(){let a=reading();let result=explore(&a,&[],&[],2,"zh");assert_eq!(result["status"],"SOURCES_CHANGED");assert_eq!(result["philosophy"],json!([]));}
 #[test]fn external_knowledge_has_sources_and_distinct_arguments(){let cards=cards(&reading(),"zh");assert_eq!(cards.as_array().unwrap().len(),2);assert_ne!(cards[0]["distinction"],cards[1]["distinction"]);assert!(cards[0]["knowledgeSource"].as_str().unwrap().starts_with("https://"));}
}
