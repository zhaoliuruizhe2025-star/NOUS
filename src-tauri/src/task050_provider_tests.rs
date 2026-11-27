use super::*;

#[test]
fn clarification_parent_prose_never_enters_current_extraction() {
    let mut r:Request=serde_json::from_value(json!({"requestId":"r","source":{"id":"answer","text":"I have not decided.","submittedAtMs":1},"context":{"revision":"r","purpose":"understand","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
    r.clarification_context=Some(json!({"parentSourceId":"parent","originalExpression":"UNIQUE_HISTORY_ALREADY_COMMITTED","question":"UNIQUE_QUESTION_LEADING_PREMISE"}));
    let p=payload(&r);let serialized=p.to_string();
    assert!(!serialized.contains("UNIQUE_HISTORY_ALREADY_COMMITTED"));
    assert!(!serialized.contains("UNIQUE_QUESTION_LEADING_PREMISE"));
    let context:Value=serde_json::from_str(p["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(context["user_message"],"I have not decided.");
    assert_eq!(context["model_visible_context"]["clarificationContext"]["parentSourceId"],"parent");
    assert_eq!(context["model_visible_context"]["clarificationContext"]["role"],"LINK_ONLY_NOT_CURRENT_EVIDENCE");
    assert_eq!(p["temperature"],0.2);assert_eq!(p["top_p"],0.8);
}

#[test]
#[ignore="Task050 explicit synthetic Gemma CUDA only, independent cache and create-new results"]
fn task050_current_gemma_cuda() {
    assert_eq!(std::env::var("NOUS_TASK050_CUDA").as_deref(),Ok("1"));
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("work/task050-validation");
    assert!(root.join("isolation.json").is_file());
    let output=root.join("cuda-raw.json");assert!(!output.exists());
    let p=LocalSemanticProvider::default();p.set_secret_dir(root.join("provider-secrets"));
    p.configure(root.join("cache/runtime/llama-server.exe"),root.join("cache/models/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
    let cases:Value=serde_json::from_str(include_str!("../../tests/fixtures/task047-cuda-cases.json")).unwrap();
    let mut results=vec![];
    for case in cases.as_array().unwrap() {
        let id=format!("task050-{}",case["id"].as_str().unwrap());
        let request:Request=serde_json::from_value(json!({"requestId":id,"source":{"id":id,"text":case["text"],"submittedAtMs":1793289600000_i64},"context":{"revision":"task050-frozen","purpose":"understand","goal":"Understand the explicit cognition, attribution, endorsement and material unknowns. Do not require a question or long-term candidate.","controls":["ALLOW_CLARIFICATION"]}})).unwrap();
        let start=Instant::now();let response=p.run(request);
        results.push(json!({"id":case["id"],"source":case["text"],"expect":case["expect"],"response":response,"elapsedMs":start.elapsed().as_millis()}));
        fs::write(&output,serde_json::to_vec_pretty(&results).unwrap()).unwrap();
    }
    fs::write(root.join("cuda-runtime.log"),p.inner.lock().unwrap().logs.lock().unwrap().as_bytes()).unwrap();p.shutdown();
    assert_eq!(results.len(),10);assert!(results.iter().all(|r|r["response"]["requestSubmitted"]==true));
}
