async fn task047_seed(f:&Fixture, answer:bool)->Value {
 let data:Value=serde_json::from_str(include_str!("../../tests/fixtures/task047-formation.json")).unwrap();
 task047_seed_data(f, answer, &data).await;
 data
}
async fn task047_seed_data(f: &Fixture, answer: bool, data: &Value) {
 assert_eq!(data["syntheticOnly"],true);
 for m in data["materials"].as_array().unwrap() {
  let h=&m["record"];let r=&h["source"]["raw"];let id=r["id"].as_str().unwrap();
  if id.starts_with("clarification-answer:"){continue;}
  f.raw(id,r["text"].as_str().unwrap(),r["submittedAtMs"].as_i64().unwrap()).await;
  record(&f.db,SemanticRecord{source_id:id.into(),wire:h["semantic"]["wire"].clone(),provider_identity:h["semantic"]["providerIdentity"].clone()}).await.unwrap();
  crate::beta_loop::source_provenance(&f.db,id,"USER_VOLUNTEERED",Some(h["source"]["episodeId"].as_str().unwrap().into())).await.unwrap();
 }
 let parent=&data["materials"][2]["record"];let snapshot=json!({"receipt":{"source":parent["source"]["raw"],"persistence":"saved","candidateCreated":false,"selfModelChanged":false},"context":{"revision":"qa","purpose":"understand","goal":"理解信念范围","controls":["ALLOW_CLARIFICATION"]},"semantic":{"experienceSaved":true,"semanticUnderstandingAvailable":true,"intake":{"status":"ASSESSED","action":"CLARIFY","reason":"ALLOWED","question":"这是持续认可的看法，还是当前情境中的想法？可以保留未知。","candidateCreated":false,"selfModelChanged":false},"trace":{"providerStatus":"READY","validation":{"state":"VALID"},"guard":{"action":"CLARIFY","reason":"ALLOWED"},"adapted":{"interpretation":parent["semantic"]["wire"]}}},"presentation":{"experienceSaved":true,"semanticUnderstandingAvailable":true,"candidateAvailable":false}});
 for (revision,state) in [(None,"SAVED"),(Some(0),"CLARIFICATION_REQUIRED")] {crate::beta_loop::advance(&f.db,serde_json::from_value(json!({"id":"question","sourceId":"parent","expectedRevision":revision,"state":state,"snapshot":snapshot,"sourceRefs":["parent"]})).unwrap()).await.unwrap();}
 if answer {
  let h=&data["materials"][3]["record"];let r=&h["source"]["raw"];let id=r["id"].as_str().unwrap();f.raw(id,r["text"].as_str().unwrap(),r["submittedAtMs"].as_i64().unwrap()).await;
  crate::beta_loop::link_answer(&f.db,"question",id).await.unwrap();
  record(&f.db,SemanticRecord{source_id:id.into(),wire:h["semantic"]["wire"].clone(),provider_identity:h["semantic"]["providerIdentity"].clone()}).await.unwrap();
 }
}
#[test]
fn task093_deletion_erases_copied_clarification_claim_and_keeps_independent_sources() {
    run(check_task093_clarification_deletion(false));
}

#[test]
fn task093_deletion_of_clarification_parent_preserves_the_reply_as_an_original() {
    run(check_task093_clarification_deletion(true));
}

async fn check_task093_clarification_deletion(delete_parent_first: bool) {
    const ANSWER: &str = "clarification-answer:question";
    fn vary_answer(value: &mut Value, previous: &str, unique: &str) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| vary_answer(item, previous, unique)),
            Value::Object(fields) => {
                let is_answer = ["id", "sourceTurnId"].iter().any(|key| {
                    fields.get(*key).and_then(Value::as_str) == Some(ANSWER)
                });
                for (key, value) in fields {
                    if (is_answer && matches!(key.as_str(), "text" | "excerpt"))
                        || (matches!(key.as_str(), "claim" | "statement") && value.as_str() == Some(previous))
                    {
                        if let Some(words) = value.as_str() {
                            *value = json!(words.replace(previous, unique));
                        }
                    } else {
                        vary_answer(value, previous, unique);
                    }
                }
            }
            _ => {}
        }
    }

    let mut f = Fixture::version(14).await;
    let mut data: Value = serde_json::from_str(include_str!("../../tests/fixtures/task047-formation.json")).unwrap();
    let previous = data["materials"][3]["record"]["semantic"]["wire"]["items"][0]["support"]["excerpt"]
        .as_str().unwrap().to_owned();
    let unique = format!("就这份合成记录而言，{previous}");
    vary_answer(&mut data, &previous, &unique);
    task047_seed_data(&f, true, &data).await;
    let mut before: Vec<(String, String)> = sqlx::query_as(
        "SELECT id,text FROM raw_user_turns WHERE id<>? ORDER BY id"
    ).bind(ANSWER).fetch_all(f.db.pool()).await.unwrap();
    let cr = serde_json::to_value(crate::candidate_review::apply(
        &f.db, serde_json::from_value(json!({"expectedRevision":0,"operation":data["publication"]})).unwrap(), 10
    ).await.unwrap()).unwrap();
    let cid = data["publication"]["candidateNodeId"].as_str().unwrap();
    crate::candidate_review::apply(&f.db, serde_json::from_value(json!({
        "expectedRevision":cr["revision"],
        "operation":{"type":"review","candidateId":cid,"version":1,"action":"ACCEPT"}
    })).unwrap(), 20).await.unwrap();
    let p = task045_sm_op(&f, json!({"type":"proposeCandidate","candidateId":cid,"candidateVersion":2,"revisionType":"ADD"})).await;
    let d = task045_sm_op(&f, json!({"type":"decide","proposalId":p["proposals"][0]["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
    assert_eq!(d["versions"][0]["lifecycleStatus"], "ACTIVE");
    assert_eq!(d["versions"][0]["statement"], unique);
    assert_eq!(d["versions"][0]["evidence"].as_array().unwrap().len(), 2);
    assert!(d["versions"][0]["evidence"].as_array().unwrap().iter().all(|e| e["origin"] == "USER_VOLUNTEERED"));

    let repo = crate::persistence::SqliteSelfModelRepository::new(f.db.clone());
    if delete_parent_first {
        repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new("parent").unwrap()).await.unwrap();
        let reply: String = sqlx::query_scalar("SELECT text FROM raw_user_turns WHERE id=?")
            .bind(ANSWER).fetch_one(f.db.pool()).await.unwrap();
        assert!(reply.contains(&unique));
        let after_parent = serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();
        assert!(after_parent["versions"][0]["statement"].is_null());
        assert_eq!(after_parent["authorizations"], d["authorizations"]);
        before.retain(|(id, _)| id != "parent");
    }
    repo.delete_raw_user_turn(&crate::domain::RawUserTurnId::new(ANSWER).unwrap()).await.unwrap();
    let export = f.path.with_extension("json");
    crate::application::export_user_data_to_path(&repo, &export, 99).await.unwrap();
    let exported = std::fs::read_to_string(&export).unwrap();
    std::fs::remove_file(&export).unwrap();
    assert!(!exported.contains(&unique));
    f.restart().await;
    let after = serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();
    assert_eq!(after["versions"][0]["lifecycleStatus"], "INVALIDATED");
    assert!(after["versions"][0]["statement"].is_null());
    assert_eq!(after["authorizations"], d["authorizations"]);
    assert_eq!(before, sqlx::query_as::<_, (String, String)>(
        "SELECT id,text FROM raw_user_turns ORDER BY id"
    ).fetch_all(f.db.pool()).await.unwrap());
    assert_eq!(sqlx::query_scalar::<_, String>("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap(), "ok");
    f.close().await;
}
#[test]
fn task047_answer_review_authorization_correction_reopen_preserves_sources() {run(async{
 let mut f=Fixture::version(14).await;let data=task047_seed(&f,true).await;
 let before:Vec<(String,String)>=sqlx::query_as("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap();
 let context=crate::beta_loop::answer_context(&f.db,"clarification-answer:question").await.unwrap().unwrap();assert_eq!(context["parentSourceId"],"parent");
 assert_eq!(context["originalExpression"],data["materials"][2]["record"]["source"]["raw"]["text"]);
 crate::beta_loop::link_answer(&f.db,"question","clarification-answer:question").await.unwrap();
 assert!(crate::beta_loop::link_answer(&f.db,"question","prior-a").await.is_err());
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM beta_clarification_answers").fetch_one(f.db.pool()).await.unwrap(),1);
 let cr=crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":0,"operation":data["publication"]})).unwrap(),10).await.unwrap();
 let cid=data["publication"]["candidateNodeId"].as_str().unwrap();
 assert_eq!(serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap()["versions"].as_array().unwrap().len(),0);
 crate::candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":serde_json::to_value(cr).unwrap()["revision"],"operation":{"type":"review","candidateId":cid,"version":1,"action":"ACCEPT"}})).unwrap(),20).await.unwrap();
 let p=task045_sm_op(&f,json!({"type":"proposeCandidate","candidateId":cid,"candidateVersion":2,"revisionType":"ADD"})).await;
 assert!(p["versions"].as_array().unwrap().is_empty());
 let d=task045_sm_op(&f,json!({"type":"decide","proposalId":p["proposals"][0]["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
 assert_eq!(d["versions"][0]["lifecycleStatus"],"ACTIVE");
 assert_eq!(d["versions"][0]["evidence"].as_array().unwrap().iter().filter(|e|e["origin"]=="USER_VOLUNTEERED"&&e["role"]=="SUPPORTING").count(),2);
 let p=task045_sm_op(&f,json!({"type":"proposeDirect","entryId":d["versions"][0]["entryId"],"entryVersion":1,"revisionType":"CORRECT","statement":"合成验收：努力是降低风险的一种方式，并非唯一方式。","scope":d["versions"][0]["scope"],"temporalScope":d["versions"][0]["temporalScope"]})).await;
 let p=p["proposals"].as_array().unwrap().last().unwrap();task045_sm_op(&f,json!({"type":"decide","proposalId":p["id"],"proposalVersion":1,"action":"AUTHORIZE"})).await;
 f.restart().await;let d=serde_json::to_value(crate::self_model::load(&f.db).await.unwrap()).unwrap();assert_eq!(d["versions"][0]["lifecycleStatus"],"INVALIDATED");assert_eq!(d["versions"][1]["lifecycleStatus"],"ACTIVE");
 assert_eq!(before,sqlx::query_as::<_,(String,String)>("SELECT id,text FROM raw_user_turns ORDER BY id").fetch_all(f.db.pool()).await.unwrap());
 assert_eq!(sqlx::query_scalar::<_,String>("PRAGMA integrity_check").fetch_one(f.db.pool()).await.unwrap(),"ok");f.close().await;
});}
#[test]
fn task047_pending_question_survives_restart_then_invalidation_closes_only_it(){run(async{
 let mut f=Fixture::version(14).await;task047_seed(&f,false).await;f.restart().await;
 let before=crate::beta_loop::load(&f.db,true).await.unwrap();assert_eq!(before["runs"][0]["state"],"CLARIFICATION_REQUIRED");
 sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='parent'").execute(f.db.pool()).await.unwrap();
 let after=crate::beta_loop::load(&f.db,false).await.unwrap();assert_eq!(after["runs"][0]["diagnostic"],"QUESTION_SOURCE_CHANGED");
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM history_semantics WHERE state='CURRENT'").fetch_one(f.db.pool()).await.unwrap(),2);f.close().await;
});}

#[test]
fn task047_stale_question_rejects_late_answer_and_context(){run(async{
 let f=Fixture::version(14).await;task047_seed(&f,false).await;
 f.raw("late","synthetic late answer",4).await;
 sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='parent'").execute(f.db.pool()).await.unwrap();
 assert!(crate::beta_loop::link_answer(&f.db,"question","late").await.is_err());
 assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM beta_clarification_answers").fetch_one(f.db.pool()).await.unwrap(),0);f.close().await;
 let f=Fixture::version(14).await;task047_seed(&f,true).await;
 sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='parent'").execute(f.db.pool()).await.unwrap();
 assert!(crate::beta_loop::answer_context(&f.db,"clarification-answer:question").await.is_err());f.close().await;
});}
#[test]
fn task047_pending_question_is_not_hidden_by_diagnostic_retention(){run(async{
 let f=Fixture::version(14).await;task047_seed(&f,false).await;
 for i in 0..205 {sqlx::query("INSERT INTO beta_runs(id,source_id,revision,state,created_at,updated_at) VALUES(?,'prior-a',0,'NO_QUESTION',9999999999999,9999999999999)").bind(format!("recent-{i}")).execute(f.db.pool()).await.unwrap();}
 let d=crate::beta_loop::load(&f.db,false).await.unwrap();assert!(d["runs"].as_array().unwrap().iter().any(|r|r["id"]=="question"&&r["state"]=="CLARIFICATION_REQUIRED"));f.close().await;
});}
