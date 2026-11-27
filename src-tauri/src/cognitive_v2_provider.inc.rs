// Bounded proposal adapters to the existing single owned CUDA worker. No new model,
// server discovery, database write, or alternate CPU path.
impl LocalSemanticProvider {
    #[cfg(any(test, feature = "isolated-qa"))]
    pub(crate) fn cognitive_proposal(&self, source: &str, proposal: Option<&Value>, seed:u32) -> Result<Value,String> {
        self.cognitive_payload(source,crate::cognitive_v2::payload(source,proposal,seed),crate::cognitive_v2::contract())
    }
    #[cfg(any(test, feature = "isolated-qa"))]
    pub(crate) fn topic_proposal(&self, source:&str, seed:u32)->Result<Value,String>{
        self.cognitive_payload(source,crate::trustworthy_cognition::payload(source,seed),crate::trustworthy_cognition::contract())
    }
    pub(crate) fn discovery_proposal(&self, input: &str, locale: &str) -> Result<Value,String> {
        self.cognitive_payload(input, crate::candidate_review::discovery::payload(input,locale), "DISCOVERY-v2".into())
    }
    pub(crate) fn discovery_audit(&self, input:&str)->Result<Value,String>{
        self.cognitive_payload(input,crate::candidate_review::discovery::audit_payload(input),"DISCOVERY-GROUNDING-v1".into())
    }
    fn cognitive_payload(&self, source: &str, payload: Value, contract: String) -> Result<Value,String> {
        self.cognitive_payload_with_stop(source, payload, contract, Arc::new(AtomicBool::new(false)))
    }
    pub(crate) fn contextual_proposal(&self, source: &str, payload: Value, stop: Arc<AtomicBool>) -> Result<Value, String> {
        self.cognitive_payload_with_stop(source, payload, "PHILOSOPHY-CONTEXT-v1".into(), stop)
    }
    fn cognitive_payload_with_stop(&self,source:&str,mut payload:Value,contract:String,flag:Arc<AtomicBool>)->Result<Value,String>{
        if source.trim().is_empty() || source.len()>8192 {return Err("SOURCE_BUDGET".into());}
        let start=Instant::now();
        if flag.load(Ordering::SeqCst) {return Err("CANCELLED".into());}
        {
            let mut s=self.inner.lock().unwrap();
            if s.assets.is_none(){return Err("NOT_CONFIGURED".into());}
            if s.active.is_some(){return Err("BUSY".into());}
            s.active=Some(("task064-cognitive".into(),flag.clone()));
        }
        let result=(||->Result<Value,(&'static str,String)>{
            self.ensure_loaded(&flag,start)?;check(&flag,start)?;
            let (base,key)={let mut s=self.inner.lock().unwrap();s.status="BUSY";(s.base.clone(),s.key.clone())};
            let client=Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(TOTAL).build().map_err(|_|("FAILED","TRANSPORT".into()))?;
            let tokens:Value=client.post(format!("{base}/v1/chat/completions/input_tokens")).bearer_auth(&key).json(&payload).send().and_then(|r|r.error_for_status()).and_then(|r|r.json()).map_err(|_|("FAILED","TOKEN_BUDGET".into()))?;
            let budget=tokens["input_tokens"].as_u64().and_then(output_budget).ok_or(("UNAVAILABLE","CONTEXT_BUDGET".into()))?;
            payload["max_tokens"]=json!(budget.min(payload["max_tokens"].as_u64().unwrap_or(768).min(1536)));check(&flag,start)?;
            let response=client.post(format!("{base}/v1/chat/completions")).bearer_auth(&key).json(&payload).timeout(TOTAL.saturating_sub(start.elapsed())).send().and_then(|r|r.error_for_status()).map_err(|_|("FAILED","INFERENCE".into()))?;
            let mut body=String::new();response.take(262145).read_to_string(&mut body).map_err(|_|("FAILED","RESPONSE".into()))?;check(&flag,start)?;
            if body.len()>262144{return Err(("INVALID_RESULT","RESPONSE_BUDGET".into()));}
            let v:Value=serde_json::from_str(&body).map_err(|_|("INVALID_RESULT","HTTP_JSON".into()))?;
            if v["choices"][0]["finish_reason"]!="stop" {return Err(("INVALID_RESULT","INCOMPLETE".into()));}
            let parsed:Value=serde_json::from_str(v["choices"][0]["message"]["content"].as_str().ok_or(("INVALID_RESULT","CONTENT".into()))?).map_err(|_|("INVALID_RESULT","CONTENT_JSON".into()))?;
            Ok(json!({"parsed":parsed,"response":v,"inputTokens":tokens["input_tokens"],"seconds":start.elapsed().as_secs_f64(),"contract":contract,"contractSha256":digest(json!([payload["messages"][0],payload["response_format"]]).to_string().as_bytes())}))
        })();
        let mut s=self.inner.lock().unwrap();
        let result=if flag.load(Ordering::SeqCst){Err(("CANCELLED","CANCELLED".into()))}else{result};
        match &result {Ok(_)=>{s.status="READY";s.last_activity=Instant::now();},Err((status,_))=>stop(&mut s,status)}
        s.active=None;result.map_err(|(s,r)|format!("{s}:{r}"))
    }
}
#[cfg(test)]
mod task064_baseline {
 use super::*;
 #[test]
 #[ignore="Actual production provider on four frozen synthetic new inputs"]
 fn task064_production_baseline(){
  assert_eq!(std::env::var("NOUS_TASK064").as_deref(),Ok("1"));
  let out=Path::new("target/legacy-local-qa/cognitive-architecture-v2");assert!(!out.join("production-baseline.json").exists());
  let profile:Value=serde_json::from_slice(&fs::read("target/legacy-local-qa/local-model-profile-v1.json").unwrap()).unwrap();
  let provider=LocalSemanticProvider::default();provider.set_secret_dir(out.join("baseline-secrets"));provider.configure(PathBuf::from(profile["runtimePath"].as_str().unwrap()),PathBuf::from(profile["modelPath"].as_str().unwrap())).unwrap();
  let cases:Vec<Value>=serde_json::from_str(include_str!("../../experiments/cognitive-architecture-v2/heldout.json")).unwrap();let mut rows=vec![];
  for c in cases.iter().filter(|c|["authorship_zh","authorship_en","free_afternoon","quote_undecided"].contains(&c["id"].as_str().unwrap())){
   let id=format!("baseline-{}",c["id"].as_str().unwrap());
   let request=serde_json::from_value(json!({"requestId":id,"source":{"id":id,"text":c["text"],"submittedAtMs":1793556000000_i64},"context":{"revision":"task064-baseline","purpose":"record","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
   rows.push(json!({"id":c["id"],"text":c["text"],"response":provider.run(request)}));
  }
  provider.shutdown();fs::write(out.join("production-baseline.json"),serde_json::to_vec_pretty(&json!({"syntheticOnly":true,"results":rows})).unwrap()).unwrap();
 }
}
