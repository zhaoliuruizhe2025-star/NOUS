//! Opt-in native CUDA release smoke using synthetic held-out wording only.
use crate::semantic_provider::{LocalSemanticProvider, Request};
use serde_json::{json, Value};
use std::{fs::OpenOptions, io::Write, path::PathBuf};

#[test]
#[ignore = "Requires the pinned CUDA runtime and model on an isolated development profile"]
fn task104_native_cuda_held_out() {
    let root = PathBuf::from(std::env::var_os("NOUS_TASK104_TEST_ASSETS").expect("test asset directory"));
    let evidence = PathBuf::from(std::env::var_os("NOUS_TASK104_TEST_EVIDENCE").expect("evidence directory"));
    let mut receipt = OpenOptions::new().write(true).create_new(true)
        .open(evidence.join("cuda-held-out.json")).expect("new receipt path");
    let provider = LocalSemanticProvider::default();
    provider.set_secret_dir(evidence.join("secrets"));
    provider.configure(
        root.join("bin/llama-b11146-cuda13.4/llama-server.exe"),
        root.join("models/C/gemma-4-12b-it-qat-q4_0.gguf"),
    ).expect("pinned model and runtime files");

    let cases = [
        ("task104-en", "I took the sheltered bicycle path because it was raining. That does not mean I always avoid busy streets."),
        ("task104-zh", "我昨天以为门锁坏了，今天才发现我拿错了钥匙。我还不知道门当天为什么会卡住。"),
        ("task104-fresh-en", "I shut the window when the mower started. That doesn't prove I dislike hearing the neighborhood."),
        ("task104-fresh-zh", "我这次走楼梯，是因为电梯正在维修。这不能说明我平时不愿坐电梯。"),
        ("task104-fresh-quote", "My roommate said, “I prefer quiet mornings.” I prefer some music in the morning."),
    ];
    let results: Vec<Value> = cases.into_iter().map(|(id, text)| {
        let input: Request = serde_json::from_value(json!({
            "requestId": id,
            "source": { "id": id, "text": text, "submittedAtMs": 1795000000000_i64 },
            "context": { "revision": id, "purpose": "record", "controls": ["NO_MORE_QUESTIONS"] }
        })).expect("held-out request");
        json!({ "case": id, "input": text, "response": provider.run(input) })
    }).collect();
    provider.shutdown();

    let document = serde_json::to_vec_pretty(&results).expect("serialize held-out results");
    receipt.write_all(&document).expect("write local held-out receipt");
    for row in &results {
        let result = &row["response"];
        if row["case"] == "task104-en" {
            assert_eq!(result["status"], "INVALID_RESULT", "original unsafe extraction must abstain");
            assert_eq!(result["diagnostic"], "SAFETY_SOURCE_STANCE_CONFLICT");
        } else if row["case"] == "task104-zh" || row["case"] == "task104-fresh-quote" {
            assert_eq!(result["status"], "READY", "{}: {}", row["case"], result["diagnostic"]);
        } else if result["status"] != "READY" {
            assert_eq!(result["status"], "INVALID_RESULT");
            assert_eq!(result["diagnostic"], "SAFETY_SOURCE_STANCE_CONFLICT");
        }
        assert_eq!(result["identity"]["actualPlacement"]["backend"], "CUDA0");
        assert_eq!(result["identity"]["actualPlacement"]["offloaded"], 49);
        assert_eq!(result["identity"]["context"], 4096);
        assert!(serde_json::from_str::<Value>(result["rawOutput"].as_str().expect("structured output")).is_ok());
    }
}

