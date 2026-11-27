//! Task054 isolated native research only. No production command, schema, or Self Model write.
//! The source interface is the existing historical_retrieval service; the fixture
//! supplies reviewed synthetic annotations, never inferred from text similarity.
use crate::{domain::{RawUserTurn,RawUserTurnId,SelfSubject,SelfSubjectId},historical_retrieval::{self,CorrectionRequest,SemanticRecord},persistence::{SharedSqlitePool,SqliteSelfModelRepository}};
use serde_json::{json,Value};
use tauri::State;

fn fixture()->Value { serde_json::from_str(include_str!("../../experiments/mind-mirror-philosophy-v0/lab_fixtures.json")).expect("checked Task053 synthetic fixture") }
fn issue()->String { "TASK054_ISOLATED_SOURCE_UNAVAILABLE".into() }

/// Re-read the live native service on every request. Old revision annotations
/// cannot follow a corrected, deleted, withdrawn or replaced source.
pub(crate) async fn load(db:&SharedSqlitePool)->Result<Value,String>{
    let data=fixture();
    let owner_count:i64=sqlx::query_scalar("SELECT count(*) FROM self_subjects").fetch_one(db.pool()).await.map_err(|_|issue())?;
    if owner_count==0 {return Ok(json!({"format":"TASK054_LIVE_NATIVE_RESEARCH","schema":14,"sources":[],
        "scenarios":data["scenarios"],"readOnly":true,"researchAnnotationsOnly":true}));}
    if owner_count!=1 {return Err(issue());}
    let mut page=0u32;
    let mut records=Vec::<Value>::new();
    loop {
        let result=historical_retrieval::review_materials(db,page).await.map_err(|_|issue())?;
        records.extend(result["materials"].as_array().ok_or_else(issue)?.iter().filter_map(|m|m.get("record").cloned()));
        if result["hasMore"]!=true {break;}
        page+=1;
        if page>100 {return Err("TASK054_RESEARCH_SCOPE_TOO_LARGE".into());}
    }
    let mut sources=Vec::new();
    for item in data["records"].as_array().ok_or_else(issue)? {
        let id=item["id"].as_str().ok_or_else(issue)?;
        let Some(h)=records.iter().find(|r|r["source"]["raw"]["id"]==id) else {continue};
        if historical_retrieval::load_source(db,id).await.map_err(|_|issue())?.is_none(){continue;}
        let raw=&h["source"]["raw"];
        let sem=&h["semantic"];
        let wire=&sem["wire"];
        let Some(w)=wire["items"].as_array().and_then(|items|items.iter().find(|i|i["id"]=="item-1")) else {continue};
        if h["semanticRevision"]!=1 || sem["sourceId"]!=id || wire["sourceTurnId"]!=id ||
            raw["text"]!=item["raw"] || w["meaning"]!=item["meaning"] ||
            w["support"]["sourceTurnId"]!=id || w["support"]["excerpt"]!=item["raw"] ||
            w["perspective"]!=item["perspective"] || w["modality"]!=item["wireModality"] {
            continue;
        }
        sources.push(json!({"id":id,"excerpt":raw["text"],"meaning":w["meaning"],
            "recordedAt":raw["submittedAtMs"],"semanticRevision":h["semanticRevision"],"itemId":w["id"],
            "subject":if w["perspective"]=="user"{"user"}else{"third-party"},
            "modality":if w["modality"]=="reported"{"asserted"}else{w["modality"].as_str().unwrap_or("unknown")},
            "status":"active","proposition":item["proposition"],"stance":item["stance"],
            "eventAt":item["eventAt"],"context":item["context"],"topic":item["topic"],"revises":item["revises"],
            "annotationAuthority":"REVIEWED_SYNTHETIC_RESEARCH_ONLY"}));
    }
    Ok(json!({"format":"TASK054_LIVE_NATIVE_RESEARCH","schema":14,"sources":sources,
        "scenarios":data["scenarios"],"readOnly":true,"researchAnnotationsOnly":true}))
}

async fn add_raw(db:&SharedSqlitePool,id:&str,text:&str,ms:i64)->Result<(),String>{
    let turn=RawUserTurn::new(RawUserTurnId::new(id).map_err(|_|issue())?,SelfSubjectId::new("self").map_err(|_|issue())?,text,ms).map_err(|_|issue())?;
    let subject=SelfSubject::new(SelfSubjectId::new("self").map_err(|_|issue())?,"Synthetic research user").map_err(|_|issue())?;
    let count:i64=sqlx::query_scalar("SELECT count(*) FROM self_subjects").fetch_one(db.pool()).await.map_err(|_|issue())?;
    SqliteSelfModelRepository::new(db.clone()).create_raw_user_turn_atomic(&turn,if count==0 {Some(&subject)} else {None}).await.map_err(|_|issue())?;
    Ok(())
}

/// Only fixed, synthetic fixture records may be written, and only in the
/// explicit isolated QA app state. This function is absent from normal builds.
pub(crate) async fn seed(db:&SharedSqlitePool)->Result<(),String>{
    let existing:i64=sqlx::query_scalar("SELECT count(*) FROM raw_user_turns").fetch_one(db.pool()).await.map_err(|_|issue())?;
    if existing!=0 {return Err("TASK054_SEED_REQUIRES_EMPTY_QA_DATABASE".into());}
    for r in fixture()["records"].as_array().ok_or_else(issue)? {
        let id=r["id"].as_str().ok_or_else(issue)?;
        let raw=r["raw"].as_str().ok_or_else(issue)?;
        add_raw(db,id,raw,r["submittedAtMs"].as_i64().ok_or_else(issue)?).await?;
        let item=json!({"id":"item-1","kind":r["itemKind"],"perspective":r["perspective"],
            "modality":r["wireModality"],"meaning":r["meaning"],
            "support":{"sourceTurnId":id,"excerpt":raw}});
        historical_retrieval::record(db,SemanticRecord{source_id:id.into(),provider_identity:json!({"provider":"TASK054_SYNTHETIC_QA"}),
            wire:json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[item],"unknowns":[]})}).await.map_err(|_|issue())?;
    }
    Ok(())
}

pub(crate) async fn change(db:&SharedSqlitePool,operation:&str)->Result<(),String>{
    match operation {
        "correct"=>{
            add_raw(db,"task054-correct-r2","I correct this synthetic source",1760000000001).await?;
            historical_retrieval::correct(db,CorrectionRequest{source_id:"task053-r2".into(),correction_source_id:"task054-correct-r2".into(),target_kind:"SOURCE".into()}).await.map_err(|_|issue())?;
        },
        "delete"=>SqliteSelfModelRepository::new(db.clone()).delete_raw_user_turn(&RawUserTurnId::new("task053-r4").map_err(|_|issue())?).await.map_err(|_|issue())?,
        "revoke"=>{
            add_raw(db,"task054-revoke-r6","I withdraw this synthetic interpretation",1760000000002).await?;
            historical_retrieval::correct(db,CorrectionRequest{source_id:"task053-r6".into(),correction_source_id:"task054-revoke-r6".into(),target_kind:"INTERPRETATION".into()}).await.map_err(|_|issue())?;
        },
        "replace"=>{
            let data=fixture();let r=&data["records"][7];let raw=r["raw"].as_str().ok_or_else(issue)?;
            historical_retrieval::record(db,SemanticRecord{source_id:"task053-r8".into(),provider_identity:json!({"provider":"TASK054_SYNTHETIC_REPLACEMENT"}),
                wire:json!({"sourceTurnId":"task053-r8","recommendedInteractionAction":"NO_QUESTION","unknowns":[],"items":[{"id":"item-1","kind":"opinion","perspective":"user","modality":"reported","meaning":"New synthetic meaning awaiting annotation review","support":{"sourceTurnId":"task053-r8","excerpt":raw}}]})}).await.map_err(|_|issue())?;
        },
        _=>return Err("TASK054_UNKNOWN_OPERATION".into())
    }
    Ok(())
}

#[cfg(feature="isolated-qa")]
#[tauri::command]
pub(crate) async fn task054_load(database:State<'_,SharedSqlitePool>,_session:State<'_,crate::qa_isolation::SessionDirectory>)->Result<Value,String>{load(database.inner()).await}
#[cfg(feature="isolated-qa")]
#[tauri::command]
pub(crate) async fn task054_seed(database:State<'_,SharedSqlitePool>,_session:State<'_,crate::qa_isolation::SessionDirectory>)->Result<Value,String>{seed(database.inner()).await?;load(database.inner()).await}
#[cfg(feature="isolated-qa")]
#[tauri::command]
pub(crate) async fn task054_change(database:State<'_,SharedSqlitePool>,_session:State<'_,crate::qa_isolation::SessionDirectory>,operation:String)->Result<Value,String>{change(database.inner(),&operation).await?;load(database.inner()).await}
