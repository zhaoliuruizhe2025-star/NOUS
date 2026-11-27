// Synthetic episodes enter through existing CR-v1 publication + ACCEPT + SM-v1 AUTHORIZE.
async fn task042_pair() -> (Fixture, Workspace) {
    let f = Fixture::new(true).await;
    f.authorized().await;
    let mut req:Value=serde_json::from_str(include_str!("../../tests/fixtures/task025-foundation-publication.json")).unwrap();
    fn rewrite(v:&mut Value,key:&str) {
        match v {
            Value::String(s)=>{
                *s=s.replace("06f4fec4-368d-4220-9195-5b7c42eab2e1", "task042-second");
                if key!="temporalScope" && ["current","prior"].contains(&s.as_str()) {s.push_str("-second");}
                if key=="episodeId" {s.push_str("-second");}
            },
            Value::Array(a)=>for x in a {rewrite(x,key)},
            Value::Object(o)=>for (k,x) in o {rewrite(x,k)},_=>{}
        }
    }
    rewrite(&mut req,"");
    let cr=serde_json::to_value(candidate_review::load(&f.db).await.unwrap()).unwrap();
    req["expectedRevision"]=cr["revision"].clone();
    for n in req["operation"]["nodes"].as_array().unwrap().iter().filter(|n|n["kind"]=="RAW_SOURCE") {
        let r=&n["payload"]["raw"];
        sqlx::query("INSERT INTO raw_user_turns(id,subject_id,text,submitted_at_ms) VALUES (?,'owner',?,?)").bind(r["id"].as_str().unwrap()).bind(r["text"].as_str().unwrap()).bind(r["submittedAtMs"].as_i64().unwrap()).execute(f.db.pool()).await.unwrap();
    }
    let id=req["operation"]["candidateNodeId"].as_str().unwrap().to_string();
    let cr=candidate_review::apply(&f.db,serde_json::from_value(req).unwrap(),50).await.unwrap();
    let j=serde_json::to_value(cr).unwrap();
    candidate_review::apply(&f.db,serde_json::from_value(json!({"expectedRevision":j["revision"],"operation":{"type":"review","candidateId":id,"version":1,"action":"ACCEPT"}})).unwrap(),51).await.unwrap();
    let p=f.op(json!({"type":"proposeCandidate","candidateId":id,"candidateVersion":2,"revisionType":"ADD"})).await.unwrap();
    let d=f.decision(&p,"AUTHORIZE",None).await.unwrap();
    (f,d)
}
async fn task042_propose(f:&Fixture,d:&Workspace)->Workspace {
    f.op(json!({"type":"proposeSynthesis","componentVersionIds":d.versions.iter().filter(|v|v.lifecycle_status=="ACTIVE").map(|v|v.version_id.clone()).collect::<Vec<_>>()})).await.unwrap()
}
#[test]
fn task042_synthesis_review_correction_restart_and_evidence_identity() {
    run(async {
        let (mut f,d)=task042_pair().await;
        assert_eq!(d.versions.len(),2);
        let p=task042_propose(&f,&d).await;
        assert_eq!(p.versions.len(),2);assert_eq!(p.proposals.last().unwrap().assessment,synthesis::ASSESSMENT);
        let d=f.decision(&p,"AUTHORIZE",None).await.unwrap();
        assert_eq!(d.versions.len(),3);assert!(d.authored_sources.is_empty());
        assert_eq!(synthesis::components(&d,&d.versions[2].dependency_refs).len(),2);
        assert_eq!(d.versions[2].evidence.len(),4);
        assert!(d.authorizations.iter().all(|a|!a.independent_evidence));
        let raw_before:Vec<(String,String)>=sqlx::query_as("select id,text from raw_user_turns order by id").fetch_all(f.db.pool()).await.unwrap();
        let p=f.direct(&d,"CORRECT","计划改变时，我也可以重新安排。","计划变化").await;
        assert_eq!(p.versions[2].lifecycle_status,"REVIEW_REQUIRED");
        let d=f.decision(&p,"AUTHORIZE",None).await.unwrap();
        assert_eq!(d.versions[3].epistemic_status,"USER_AUTHORED_UNVERIFIED");
        assert_eq!(d.versions[3].statement.as_deref(),Some("计划改变时，我也可以重新安排。"));
        f.restart().await;
        let reopened=load(&f.db).await.unwrap();
        assert_eq!(reopened.versions[3].statement,d.versions[3].statement);
        assert!(f.op(json!({"type":"proposeSynthesis","componentVersionIds":[d.versions[0].version_id,d.versions[1].version_id]})).await.is_err());
        let raw_after:Vec<(String,String)>=sqlx::query_as("select id,text from raw_user_turns order by id").fetch_all(f.db.pool()).await.unwrap();
        assert_eq!(raw_before,raw_after);
    });
}
#[test]
fn task042_rejected_composition_is_not_reproposed_or_deleted() {
    run(async {let (mut f,d)=task042_pair().await;let p=task042_propose(&f,&d).await;let d=f.decision(&p,"REJECT_REVISION",None).await.unwrap();f.restart().await;assert_eq!(load(&f.db).await.unwrap().versions.len(),2);assert_eq!(d.proposals.last().unwrap().status,"REJECTED");assert!(f.op(json!({"type":"proposeSynthesis","componentVersionIds":[d.versions[1].version_id,d.versions[0].version_id]})).await.is_err());});
}
#[test]
fn task042_source_correction_and_deletion_close_composition_dependencies() {
    run(async {let (f,d)=task042_pair().await;let p=task042_propose(&f,&d).await;f.decision(&p,"AUTHORIZE",None).await.unwrap();f.correct_source().await;let d=load(&f.db).await.unwrap();assert_eq!(d.versions[2].lifecycle_status,"REVIEW_REQUIRED");assert_eq!(d.versions[1].lifecycle_status,"ACTIVE");f.delete("current").await;let d=load(&f.db).await.unwrap();assert!(d.versions[2].statement.is_none());assert_eq!(d.versions[1].lifecycle_status,"ACTIVE");});
}
#[test]
fn task042_no_semantic_shortcuts_or_authorization_from_labels() {
    run(async {let (_f,d)=task042_pair().await;let refs=d.versions.iter().map(|v|v.version_id.clone()).collect::<Vec<_>>();assert!(synthesis::proposal(&d,&refs,1).is_ok());
        for variant in ["unrelated","negated","quoted","scope","time","stale","authored","counter"] {
            let mut bad=d.clone();let v=&mut bad.versions[1];
            match variant {
                "unrelated"=>v.statement=Some("公交时刻表与烤面包没有关系。".into()),
                "negated"=>v.statement=Some(format!("我并不认同{}",v.statement.as_deref().unwrap())),
                "quoted"=>v.evidence[0].origin="QUOTED_THIRD_PARTY".into(),
                "scope"=>v.scope="工作规划，不包括运动".into(),
                "time"=>{v.temporal_scope.from="2027-01-01".into();v.temporal_scope.through="2027-01-02".into();},
                "stale"=>v.evidence[0].valid=false,
                "authored"=>v.authored_source_refs.push("not-independent".into()),
                "counter"=>v.evidence[0].role="COUNTEREVIDENCE".into(),_=>unreachable!()
            }
            assert!(synthesis::proposal(&bad,&refs,1).is_err(),"{variant}");
        }
        let mut bad=d.clone();bad.authorizations.clear();assert!(synthesis::proposal(&bad,&refs,1).is_err());
        assert!(synthesis::proposal(&d,&[refs[0].clone(),refs[0].clone()],1).is_err());
        assert!(synthesis::proposal(&d,&[refs[0].clone(),"missing".into()],1).is_err());
    });
}

#[test]
#[ignore = "Explicit disposable GUI fixture export only"]
fn task042_export_gui_fixture() {
    run(async {
        let (f,_)=task042_pair().await;
        for m in crate::migrations().into_iter().skip(9) {
            sqlx::raw_sql(m.sql).execute(f.db.pool()).await.unwrap();
            sqlx::query("INSERT INTO _sqlx_migrations VALUES (?,true)").bind(m.version).execute(f.db.pool()).await.unwrap();
        }
        sqlx::raw_sql("UPDATE onboarding_workspace SET status='SKIPPED'; UPDATE story_calibration_workspace SET status='SKIPPED';").execute(f.db.pool()).await.unwrap();
        let target=PathBuf::from(std::env::var("NOUS_TASK042_SYNTHETIC_EXPORT").expect("Explicit synthetic export path required"));
        assert_eq!(target.file_name().unwrap(),"synthetic-gui.db");
        assert!(target.parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task042-evidence-"));
        assert!(!target.exists());
        f.db.pool().close().await;
        std::fs::copy(&f.path,&target).unwrap();
    });
}

#[test]
#[ignore = "Explicit protected old-database copy compatibility check only"]
fn task042_old_owner_copy_compatibility() {
    run(async {
        let path=PathBuf::from(std::env::var("NOUS_TASK042_COMPAT_COPY").expect("Explicit isolated copy required"));
        assert_eq!(path.file_name().unwrap(),"compatibility.db");
        assert!(path.exists());
        assert_eq!(path.parent().unwrap().file_name().unwrap(),"private");
        assert!(path.parent().unwrap().parent().unwrap().file_name().unwrap().to_string_lossy().starts_with("task042-evidence-"));
        let db=SharedSqlitePool::from_test_pool(SqlitePoolOptions::new().max_connections(1).connect_with(SqliteConnectOptions::new().filename(&path).create_if_missing(false).foreign_keys(true)).await.unwrap());
        let before:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(db.pool()).await.unwrap();
        let d=load(&db).await.unwrap();assert_eq!(d.format,"SM-v1");
        let after:String=sqlx::query_scalar("SELECT document FROM self_model_revision_workspace").fetch_one(db.pool()).await.unwrap();assert_eq!(before,after);
        assert_eq!(sqlx::query_scalar::<_,String>("SELECT value FROM app_metadata WHERE key='schema_version'").fetch_one(db.pool()).await.unwrap(),"15");
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM raw_user_turns").fetch_one(db.pool()).await.unwrap(),35);
        db.pool().close().await;
    });
}
