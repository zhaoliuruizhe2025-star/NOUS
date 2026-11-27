// Synthetic-only production baseline. This does not enable the research contract.
use super::*;
#[test]
#[ignore = "Owner-authorized local CUDA production baseline; explicit environment gate"]
fn cognitive_production_baseline() {
 assert_eq!(std::env::var("NOUS_COGNITIVE_BASELINE").as_deref(),Ok("1"));
 let out=Path::new("target/legacy-local-qa/cognitive-semantic-v1");
 assert!(out.is_dir());assert!(!out.join("production-baseline.json").exists());
 let profile:Value=serde_json::from_slice(&fs::read("target/legacy-local-qa/local-model-profile-v1.json").unwrap()).unwrap();
 let p=LocalSemanticProvider::default();p.set_secret_dir(out.join("baseline-secrets"));
 p.configure(PathBuf::from(profile["runtimePath"].as_str().unwrap()),PathBuf::from(profile["modelPath"].as_str().unwrap())).unwrap();
 let cases:Value=serde_json::from_str(include_str!("development.json")).unwrap();let mut rows=vec![];
 for c in cases.as_array().unwrap().iter().filter(|c|["value_zh","leisure_zh","love_zh","agency_en","paraphrase_en","quote_zh"].contains(&c["id"].as_str().unwrap())) {
  let id=format!("baseline-{}",c["id"].as_str().unwrap());
  let r:Request=serde_json::from_value(json!({"requestId":id,"source":{"id":id,"text":c["text"],"submittedAtMs":1793556000000_i64},"context":{"revision":"cognitive-baseline","purpose":"record","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
  let start=Instant::now();let response=p.run(r);
  rows.push(json!({"id":c["id"],"text":c["text"],"seconds":start.elapsed().as_secs_f64(),"response":response}));
  fs::write(out.join("production-baseline.json"),serde_json::to_vec_pretty(&json!({"syntheticOnly":true,"function":"LocalSemanticProvider::run","results":rows})).unwrap()).unwrap();
 }
 p.shutdown();assert!(p.inner.lock().unwrap().child.is_none());
 assert_eq!(rows.len(),6);
 assert!(rows.iter().all(|r|r["response"]["requestSubmitted"]==true),"Transport/infrastructure failed; preserve rows, do not label as semantics pass");
}
