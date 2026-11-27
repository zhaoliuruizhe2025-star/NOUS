use super::*;
use crate::{
    domain::{RawUserTurn, RawUserTurnId, SelfSubject, SelfSubjectId},
    persistence::SqliteSelfModelRepository,
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::path::PathBuf;
fn run(f: impl std::future::Future<Output = ()>) {
    tauri::async_runtime::block_on(f)
}
fn examples() -> Vec<String> {
    vec!["2026-01-03: At work I asked to choose the order of my tasks instead of having every step assigned.".into(),"2026-03-12: With my partner I want closeness, but also room to make my own decisions.".into(),"2026-06-08: In a family discussion I pushed back when someone decided what would be best for me without asking.".into()]
}
fn proposed(s: &[Source]) -> Proposal {
    Proposal{kind:"RECURRING_THEME".into(),statement:"Having a say in choices may matter across work, family discussion and closeness, although these settings differ.".into(),context:"Choice within work and close relationships".into(),rationale:"These separate accounts concern retaining personal participation in choices even when sharing responsibilities or closeness.".into(),limits:vec!["These selected experiences do not establish a stable identity trait.".into()],alternatives:vec!["The particular arrangements may matter more than a general preference.".into()],assessments:s.iter().map(|s|Assessment{source_id:id(s).into(),role:"SUPPORTING".into(),excerpt:raw(s).into(),context:"A reported choice in a specific setting".into(),reason:"The user explicitly wants a say in the choice.".into(),date:String::new()}).collect(),change_source_id:String::new(),change_excerpt:String::new()}
}
async fn database(path: &std::path::Path, words: &[String]) -> SharedSqlitePool {
    assert!(!path.exists());
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let db = SharedSqlitePool::from_test_pool(
        SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(
                SqliteConnectOptions::new()
                    .filename(path)
                    .create_if_missing(true)
                    .foreign_keys(true),
            )
            .await
            .unwrap(),
    );
    for m in crate::migrations() {
        sqlx::raw_sql(m.sql).execute(db.pool()).await.unwrap();
    }
    let subject = SelfSubject::new(
        SelfSubjectId::new("self").unwrap(),
        "Synthetic discovery QA",
    )
    .unwrap();
    let repo = SqliteSelfModelRepository::new(db.clone());
    for (i, text) in words.iter().enumerate() {
        let id = format!("s{i}");
        let at = 1793890000000 + i as i64;
        let turn = RawUserTurn::new(
            RawUserTurnId::new(&id).unwrap(),
            SelfSubjectId::new("self").unwrap(),
            text,
            at,
        )
        .unwrap();
        repo.create_raw_user_turn_atomic(&turn, if i == 0 { Some(&subject) } else { None })
            .await
            .unwrap();
        crate::beta_loop::source_provenance(
            &db,
            &id,
            "USER_VOLUNTEERED",
            Some(format!("episode-{i}")),
        )
        .await
        .unwrap();
        history::record(&db,history::SemanticRecord{source_id:id.clone(),provider_identity:json!({"provider":"ENGINEERING_SOURCE_FIXTURE_NOT_MODEL_EXTRACTION"}),wire:json!({"sourceTurnId":id,"recommendedInteractionAction":"NO_QUESTION","items":[{"id":"report","kind":"thought","perspective":"user","modality":"reported","temporalScope":"past","meaning":text,"support":{"sourceTurnId":id,"excerpt":text}}]})}).await.unwrap();
    }
    db
}
async fn fixture() -> SharedSqlitePool {
    let path = std::env::temp_dir().join(format!(
        "discovery-{}-{}-{}.db",
        std::process::id(),
        {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        },
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    database(&path, &examples()).await
}
#[test]
fn existing_records_become_searchable_only_after_explicit_episode_review() {
    run(async {
        let db = fixture().await;
        sqlx::query("DELETE FROM beta_source_provenance")
            .execute(db.pool()).await.unwrap();
        assert_eq!(readiness(&db).await.unwrap(), DiscoveryReadiness {
            can_search: false, can_review_sources: true, limited_to_recent: false,
        });
        assert!(plan(&db, None).await.unwrap().is_empty());
        let page = source_review_materials(&db, 0).await.unwrap();
        assert_eq!(page.records.len(), 3);
        for (source, episode) in [("s0", "work"), ("s1", "work"), ("s2", "family")] {
            crate::beta_loop::source_provenance(
                &db, source, "USER_VOLUNTEERED", Some(episode.into()),
            ).await.unwrap();
            assert_eq!(readiness(&db).await.unwrap().can_search, source == "s2");
        }
        let sources = plan(&db, None).await.unwrap();
        assert_eq!(groups(&sources).into_iter().collect::<HashSet<_>>().len(), 2);
        assert!(assess(&sources, &proposed(&sources)).is_ok());
        assert!(load(&db).await.unwrap().versions.is_empty());
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM raw_user_turns")
                .fetch_one(db.pool()).await.unwrap(),
            3
        );
        sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='s2'")
            .execute(db.pool()).await.unwrap();
        assert_eq!(readiness(&db).await.unwrap(), DiscoveryReadiness {
            can_search: false, can_review_sources: false, limited_to_recent: false,
        });
        assert!(plan(&db, None).await.unwrap().is_empty());
        db.pool().close().await;
    });
}

#[test]
fn retellings_cannot_crowd_out_the_only_independent_record() {
    run(async {
        let path = std::env::temp_dir().join(format!("discovery-retellings-{}.db", now()));
        let mut words = examples();
        let retold = words[1].clone();
        words.extend(std::iter::repeat_n(retold, MAX + 1));
        let db = database(&path, &words).await;
        // s0 and the repeated text have a shared episode via s1, even when s1
        // is absent from the selected batch.
        sqlx::query("UPDATE beta_source_provenance SET episode_id='episode-0' WHERE source_id='s1'")
            .execute(db.pool()).await.unwrap();
        assert!(readiness(&db).await.unwrap().can_search);
        let sources = plan(&db, Some("s0")).await.unwrap();
        assert_eq!(sources.iter().map(id).collect::<Vec<_>>(), ["s0", "s2"]);
        db.pool().close().await;
    });
}

#[test]
fn older_review_page_can_supply_discovery_evidence() {
    run(async {
        let db = fixture().await;
        sqlx::query("DELETE FROM beta_source_provenance WHERE source_id='s0'")
            .execute(db.pool()).await.unwrap();
        sqlx::query(
            "WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<80)
             INSERT INTO raw_user_turns SELECT 'new-'||i,'self','A note.',1900000000000+i FROM n",
        ).execute(db.pool()).await.unwrap();
        sqlx::query(
            "INSERT INTO history_semantics(source_id,wire,provider_identity,state)
             SELECT id,json_object('sourceTurnId',id,'recommendedInteractionAction','STOP_OR_LIMIT','items',json('[]')),
             '{}','CURRENT' FROM raw_user_turns WHERE id LIKE 'new-%'",
        ).execute(db.pool()).await.unwrap();
        let current = readiness(&db).await.unwrap();
        assert!(current.can_search && current.can_review_sources);
        let recent = source_review_materials(&db, 0).await.unwrap();
        assert!(recent.records.is_empty());
        assert_eq!(recent.confirmed_examples.len(), 2);
        assert_eq!(source_review_materials(&db, 1).await.unwrap().records.len(), 3);
        assert_eq!(plan(&db, None).await.unwrap().len(), 2);
        db.pool().close().await;
    });
}

#[test]
fn experience_review_joins_corrects_and_withdraws_without_rewriting_published_evidence() {
    run(async {
        let db = fixture().await;
        sqlx::query("DELETE FROM beta_source_provenance")
            .execute(db.pool()).await.unwrap();
        sqlx::query("UPDATE history_semantics SET state='STALE' WHERE source_id='s2'")
            .execute(db.pool()).await.unwrap();

        async fn request(db: &SharedSqlitePool, id: &str, choice: ExperienceChoice) -> ExperienceReviewRequest {
            let page = source_review_materials(db, 0).await.unwrap();
            let record = page.records.into_iter().find(|record| record.raw["id"] == id).unwrap();
            ExperienceReviewRequest { source_id: id.into(), binding: record.binding, episode_id: record.episode_id, choice }
        }
        let first = request(&db, "s0", ExperienceChoice::Separate).await;
        review_experience(&db, first).await.unwrap();
        let page = source_review_materials(&db, 0).await.unwrap();
        assert_eq!(page.records.len(), 2);
        let example = page.confirmed_examples.into_iter().next().unwrap();
        let join = ExperienceChoice::Same {
            other_source_id: "s0".into(), other_episode_id: example.episode_id, other_binding: example.binding,
        };
        review_experience(&db, request(&db, "s1", join).await).await.unwrap();
        assert!(!readiness(&db).await.unwrap().can_search);
        review_experience(&db, request(&db, "s1", ExperienceChoice::Separate).await).await.unwrap();
        let planned = plan(&db, None).await.unwrap();
        assert_eq!(planned.len(), 2);
        let p = proposed(&planned);
        let withdraw = request(&db, "s1", ExperienceChoice::Withdraw).await;
        review_experience(&db, withdraw).await.unwrap();
        assert!(!readiness(&db).await.unwrap().can_search);
        assert!(commit(&db, &planned, &p, &json!({}), 0, now()).await.is_err());
        let mut connection = db.acquire_verified_connection().await.unwrap();
        let mut tx = connection.connection().begin().await.unwrap();
        assert!(crate::beta_loop::check_source_provenance(&mut tx,
            &planned.iter().find(|s| id(s) == "s1").unwrap().record["source"]).await.is_err());
        tx.rollback().await.unwrap();
        drop(connection);
        review_experience(&db, request(&db, "s1", ExperienceChoice::Separate).await).await.unwrap();
        let planned = plan(&db, None).await.unwrap();
        let published = commit(&db, &planned, &proposed(&planned), &json!({}), 0, now()).await.unwrap();
        assert!(review_experience(&db, request(&db, "s1", ExperienceChoice::Withdraw).await).await.is_err());
        assert_eq!(load(&db).await.unwrap().revision, published.revision);
        assert_eq!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM raw_user_turns")
            .fetch_one(db.pool()).await.unwrap(), 3);
        db.pool().close().await;
    });
}

#[test]
fn changing_an_unselected_bridge_rejects_the_in_flight_plan() {
    run(async {
        let path = std::env::temp_dir().join(format!("discovery-bridge-{}.db", now()));
        let mut words = examples();
        words[2] = words[1].clone();
        let db = database(&path, &words).await;
        sqlx::query("DELETE FROM beta_source_provenance WHERE source_id='s2'")
            .execute(db.pool()).await.unwrap();
        let mut connection = db.acquire_verified_connection().await.unwrap();
        let mut tx = connection.connection().begin().await.unwrap();
        let snapshot = provenance_snapshot(&mut tx).await.unwrap();
        tx.rollback().await.unwrap();
        drop(connection);
        let planned = plan(&db, None).await.unwrap();
        assert_eq!(planned.len(), 2);
        let page = source_review_materials(&db, 0).await.unwrap();
        let bridge = page.records.into_iter().find(|row| row.raw["id"] == "s2").unwrap();
        let other = page.confirmed_examples.into_iter().find(|row| row.raw["id"] == "s0").unwrap();
        review_experience(&db, ExperienceReviewRequest {
            source_id: "s2".into(), episode_id: None, binding: bridge.binding,
            choice: ExperienceChoice::Same { other_source_id: "s0".into(), other_episode_id: other.episode_id, other_binding: other.binding },
        }).await.unwrap();
        assert!(plan(&db, None).await.unwrap().is_empty());
        assert!(commit_with_provenance(&db, &planned, &proposed(&planned), &json!({}), 0, now(), Some(&snapshot)).await.is_err());
        assert!(load(&db).await.unwrap().versions.is_empty());
        db.pool().close().await;
    });
}

#[test]
fn integrity_duplicates_dates_and_unknowns() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        assert_eq!(s.len(), 3);
        let p = proposed(&s);
        assert_eq!(assess(&s, &p).unwrap().len(), 3);
        let mut duplicate = s[..2].to_vec();
        duplicate[1].record["source"]["episodeId"] =
            duplicate[0].record["source"]["episodeId"].clone();
        assert!(assess(&duplicate, &proposed(&duplicate)).is_err());
        duplicate[1].record["source"]["episodeId"] = json!("different-id");
        duplicate[1].record["source"]["raw"]["text"] =
            duplicate[0].record["source"]["raw"]["text"].clone();
        assert!(assess(&duplicate, &proposed(&duplicate)).is_err());
        let mut bad = p.clone();
        bad.assessments[0].excerpt = "invented memory".into();
        assert!(assess(&s, &bad).is_err());
        bad = p.clone();
        bad.kind = "TEMPORAL_CHANGE".into();
        assert!(assess(&s, &bad).is_err());
        bad = p.clone();
        bad.assessments[0].date = "2024-02-30".into();
        assert!(assess(&s, &bad).is_err());
        bad = p.clone();
        bad.assessments.pop();
        assert!(assess(&s, &bad).is_err());
        bad = p.clone();
        bad.assessments[1].source_id = bad.assessments[0].source_id.clone();
        assert!(assess(&s, &bad).is_err());
        assert!(assess(&s[..1], &proposed(&s[..1])).is_err());
        db.pool().close().await;
    });
}
#[test]
fn existing_review_rejection_and_authorization_remain_separate() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let p = proposed(&s);
        let d = commit(&db, &s, &p, &json!({"test":true}), 0, now())
            .await
            .unwrap();
        let cid = d.versions[0].candidate_id.clone();
        assert!(commit(&db, &s, &p, &json!({}), 1, now() + 1).await.is_err());
        let review = |revision, version, action: &str| Request {
            expected_revision: revision,
            operation: Operation::Review {
                candidate_id: cid.clone(),
                version,
                action: action.into(),
                details: None,
                retained_scope: None,
                changed_interpretation: None,
                correction_target: None,
            },
        };
        let accepted = apply(&db, review(1, 1, "ACCEPT"), now()).await.unwrap();
        assert_eq!(accepted.versions.last().unwrap().lifecycle, "ACCEPTED");
        let request=serde_json::from_value(json!({"expectedRevision":0,"operation":{"type":"proposeCandidate","candidateId":cid,"candidateVersion":2,"revisionType":"ADD","targetEntryId":null}})).unwrap();
        assert!(crate::self_model::apply(&db, request, now()).await.is_err());
        apply(&db, review(2, 2, "REJECT"), now()).await.unwrap();
        assert!(commit(&db, &s, &p, &json!({}), 3, now() + 2).await.is_err());
        assert!(
            serde_json::to_value(crate::self_model::load(&db).await.unwrap()).unwrap()["versions"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        db.pool().close().await;
    });
}
#[test]
fn correction_and_late_semantic_revision_invalidate_the_whole_selected_scope() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let mut p = proposed(&s);
        p.assessments[2].role = "COUNTEREVIDENCE".into();
        let d = commit(&db, &s, &p, &json!({}), 0, now()).await.unwrap();
        assert_eq!(
            d.versions[0].content.as_ref().unwrap()["counterevidence"],
            json!([id(&s[2])])
        );
        sqlx::query("UPDATE history_semantics SET revision=revision+1 WHERE source_id=?")
            .bind(id(&s[2]))
            .execute(db.pool())
            .await
            .unwrap();
        let stale = load(&db).await.unwrap();
        assert_eq!(stale.versions[0].validity, "STALE");
        assert!(commit(&db, &s, &p, &json!({}), stale.revision, now() + 1)
            .await
            .is_err());
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let p = proposed(&s);
        commit(&db, &s, &p, &json!({}), 0, now()).await.unwrap();
        apply(
            &db,
            Request {
                expected_revision: 1,
                operation: Operation::CorrectSource {
                    source_id: id(&s[0]).into(),
                    details: "This account was inaccurate.".into(),
                },
            },
            now(),
        )
        .await
        .unwrap();
        assert_eq!(load(&db).await.unwrap().versions[0].validity, "STALE");
        assert!(!plan(&db, None)
            .await
            .unwrap()
            .iter()
            .any(|r| id(r) == id(&s[0])));
        db.pool().close().await;
    });
}
#[test]
fn browser_cannot_publish_an_invented_discovery_receipt() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let (nodes, cid) = graph(&s, &proposed(&s), &json!({}), "forged", now()).unwrap();
        assert!(apply(
            &db,
            Request {
                expected_revision: 0,
                operation: Operation::Publish {
                    nodes,
                    candidate_node_id: cid
                }
            },
            now()
        )
        .await
        .is_err());
        assert!(load(&db).await.unwrap().versions.is_empty());
        db.pool().close().await;
    });
}
#[test]
#[ignore = "Explicit fresh synthetic native discovery session"]
fn seed_discovery_native_session() {
    run(async {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(root.ends_with("task073-discovery"));
        let dir = root.join("work/qa-sessions/session-073000000002");
        let db = database(&dir.join("nous-qa.db"), &fresh_examples()).await;
        sqlx::query("CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL)")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("INSERT INTO qa_sandbox_identity VALUES ('session-073000000002')")
            .execute(db.pool())
            .await
            .unwrap();
        std::fs::write(
            dir.join("qa.json"),
            r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"REOPEN"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("local-model-assets.json"),r#"{"runtime":"..\\experiments\\task-018-qualification\\runtime\\bin\\llama-b11146-cuda13.4\\llama-server.exe","model":"..\\experiments\\task-018-qualification\\runtime\\models\\C\\gemma-4-12b-it-qat-q4_0.gguf"}"#).unwrap();
        assert!(load(&db).await.unwrap().versions.is_empty());
        db.pool().close().await;
    });
}
#[test]
#[ignore = "One frozen compact synthetic discovery run on the approved CUDA provider"]
fn actual_cuda_discovery_review() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_CUDA").as_deref(), Ok("1"));
        let continuation = std::env::var("NOUS_TASK073_CONTINUE").as_deref() == Ok("1");
        let out = PathBuf::from(if continuation {
            "target/legacy-local-qa/task073-discovery/semantic-run-continuation"
        } else {
            "target/legacy-local-qa/task073-discovery/semantic-run"
        });
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases: Vec<Value> = serde_json::from_str(
            include_str!("../../experiments/task073/semantic-cases.json")
                .trim_start_matches('\u{feff}'),
        )
        .unwrap();
        let mut results = vec![];
        for c in cases.into_iter().skip(if continuation { 5 } else { 0 }) {
            let key = c["id"].as_str().unwrap();
            let words: Vec<String> = c["records"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().into())
                .collect();
            let db = database(&out.join(format!("{key}.db")), &words).await;
            if c["correctFirst"] == true {
                let correction = RawUserTurn::new(
                    RawUserTurnId::new("correction").unwrap(),
                    SelfSubjectId::new("self").unwrap(),
                    "That exercise account was inaccurate.",
                    now(),
                )
                .unwrap();
                SqliteSelfModelRepository::new(db.clone())
                    .create_raw_user_turn_atomic(&correction, None)
                    .await
                    .unwrap();
                history::correct(
                    &db,
                    history::CorrectionRequest {
                        source_id: "s0".into(),
                        correction_source_id: "correction".into(),
                        target_kind: "SOURCE".into(),
                    },
                )
                .await
                .unwrap();
            }
            let sources = plan(&db, None).await.unwrap();
            let current = load(&db).await.unwrap();
            let unique: HashSet<_> = sources.iter().map(|s| normalized(raw(s))).collect();
            let episodes: HashSet<_> = sources.iter().map(episode).collect();
            let result = if sources.len() < 2 || unique.len() < 2 || episodes.len() < 2 {
                json!({"status":"INSUFFICIENT_EVIDENCE","modelInvoked":false})
            } else if c["deterministicOnly"] == true {
                let p = proposed(&sources);
                let d = commit(
                    &db,
                    &sources,
                    &p,
                    &json!({"fixture":true}),
                    current.revision,
                    now(),
                )
                .await
                .unwrap();
                let cid = d.versions[0].candidate_id.clone();
                let rejected = apply(
                    &db,
                    Request {
                        expected_revision: 1,
                        operation: Operation::Review {
                            candidate_id: cid,
                            version: 1,
                            action: "REJECT".into(),
                            details: None,
                            retained_scope: None,
                            changed_interpretation: None,
                            correction_target: None,
                        },
                    },
                    now(),
                )
                .await
                .unwrap();
                let denied = commit(
                    &db,
                    &sources,
                    &p,
                    &json!({"fixture":true}),
                    rejected.revision,
                    now() + 1,
                )
                .await
                .unwrap_err();
                json!({"status":"REJECTION_PRESERVED","modelInvoked":false,"error":format!("{denied:?}")})
            } else {
                let local = provider.clone();
                let data = input(&sources);
                match tauri::async_runtime::spawn_blocking(move || {
                    local.discovery_proposal(&data, "en")
                })
                .await
                .unwrap()
                {
                    Err(error) => json!({"status":"UNAVAILABLE","error":error,"modelInvoked":true}),
                    Ok(receipt) => {
                        let identity = serde_json::to_value(provider.snapshot()).unwrap();
                        let result = match serde_json::from_value::<Proposal>(
                            receipt["parsed"].clone(),
                        ) {
                            Err(e) => json!({"status":"INVALID_RESULT","error":e.to_string()}),
                            Ok(p) if p.kind == "NONE" => json!({"status":"INSUFFICIENT_EVIDENCE"}),
                            Ok(p) => {
                                match commit(&db, &sources, &p, &identity, current.revision, now())
                                    .await
                                {
                                    Ok(d) => {
                                        json!({"status":"CANDIDATE_PROPOSED","candidate":d.versions.last()})
                                    }
                                    Err(e) => {
                                        json!({"status":"NOT_PUBLISHED","error":format!("{e:?}")})
                                    }
                                }
                            }
                        };
                        json!({"result":result,"receipt":receipt,"runtime":identity,"modelInvoked":true})
                    }
                }
            };
            results.push(json!({"case":c,"examinedSourceIds":sources.iter().map(id).collect::<Vec<_>>(),"result":result}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&results).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
        provider.shutdown();
    });
}

fn fresh_examples() -> Vec<String> {
    vec![
 "2026-03-04: Before submitting my design at work, I left two days free so I could respond if the requirements changed.".into(),
 "2026-05-10: When planning a train trip, I left a longer connection so a delay would not decide the rest of my day.".into(),
 "2026-09-02: I left Saturday afternoon unplanned so I could adapt if my family needed something.".into()]
}
#[test]
#[ignore = "Two new cases after structural nullable-result contract repair; never replay prior cases"]
fn fresh_cuda_contract_check() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task073-discovery/fresh-contract");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        let provider = LocalSemanticProvider::default();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases = vec![
            ("buffer", fresh_examples()),
            (
                "unrelated",
                vec![
                    "I posted a parcel on Monday.".into(),
                    "I saw a green chair in a shop window.".into(),
                ],
            ),
        ];
        std::fs::write(
            out.join("inputs-before-inference.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        for (key, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let data = input(&sources);
            let local = provider.clone();
            let response =
                tauri::async_runtime::spawn_blocking(move || local.discovery_proposal(&data, "en"))
                    .await
                    .unwrap();
            let result = match &response {
                Ok(r) if r["parsed"].get("candidate") == Some(&Value::Null) => {
                    json!({"status":"INSUFFICIENT_EVIDENCE"})
                }
                Ok(r) => match serde_json::from_value::<Proposal>(r["parsed"]["candidate"].clone())
                {
                    Ok(p) => match commit(
                        &db,
                        &sources,
                        &p,
                        &serde_json::to_value(provider.snapshot()).unwrap(),
                        0,
                        now(),
                    )
                    .await
                    {
                        Ok(d) => {
                            json!({"status":"CANDIDATE_PROPOSED","candidate":d.versions.last()})
                        }
                        Err(e) => json!({"status":"NOT_PUBLISHED","error":format!("{e:?}")}),
                    },
                    Err(e) => json!({"status":"INVALID_RESULT","error":e.to_string()}),
                },
                Err(e) => json!({"status":"UNAVAILABLE","error":e}),
            };
            std::fs::write(out.join(format!("{key}.json")),serde_json::to_vec_pretty(&json!({"words":words,"response":response,"result":result,"runtime":provider.snapshot()})).unwrap()).unwrap();
            db.pool().close().await;
        }
    });
}

#[test]
fn transitive_copies_and_temporal_conditions_are_deterministic() {
    run(async {
        let db = fixture().await;
        let mut s = plan(&db, None).await.unwrap();
        s[1].record["source"]["episodeId"] = s[0].record["source"]["episodeId"].clone();
        s[2].record["source"]["raw"]["text"] = s[1].record["source"]["raw"]["text"].clone();
        assert_eq!(groups(&s).iter().collect::<HashSet<_>>().len(), 1);
        assert!(assess(&s, &proposed(&s)).is_err());
        let mut s = plan(&db, None).await.unwrap();
        s.truncate(2);
        s[0].record["source"]["raw"]["text"] =
            json!("2021-04-01: I believed asking for help meant failure.");
        s[1].record["source"]["raw"]["text"] =
            json!("2026-04-01: My view has changed. I now welcome help.");
        let mut p = proposed(&s);
        p.kind = "TEMPORAL_CHANGE".into();
        p.statement =
            "The reported view of help may have shifted within these work accounts.".into();
        p.assessments[0].date = "2021-04-01".into();
        p.assessments[1].date = "2026-04-01".into();
        p.change_source_id = id(&s[1]).into();
        p.change_excerpt = "My view has changed.".into();
        assert!(assess(&s, &p).is_ok());
        let valid = p.clone();
        p.assessments[1].date.clear();
        assert!(assess(&s, &p).is_err());
        p = valid.clone();
        p.change_source_id = id(&s[0]).into();
        p.change_excerpt = raw(&s[0]).into();
        assert!(assess(&s, &p).is_err());
        p = valid;
        p.change_excerpt = "I now welcome help.".into();
        assert!(assess(&s, &p).is_err());
        bind_change_basis(&s, &mut p);
        assert_eq!(p.change_excerpt, raw(&s[1]));
        assert!(assess(&s, &p).is_ok());
        db.pool().close().await;
    });
}
#[test]
fn schema_binds_exact_selected_source_count_and_ids_and_no_provider_is_honest() {
    let p = payload(r#"[{"sourceId":"a"},{"sourceId":"b"}]"#, "en");
    let schema =
        &p["response_format"]["json_schema"]["schema"]["properties"]["candidate"]["anyOf"][1];
    assert_eq!(schema["properties"]["assessments"]["minItems"], 2);
    assert_eq!(schema["properties"]["assessments"]["maxItems"], 2);
    assert_eq!(
        schema["properties"]["assessments"]["items"]["properties"]["sourceId"]["enum"],
        json!(["a", "b"])
    );
    assert!(LocalSemanticProvider::default()
        .discovery_proposal("[]", "en")
        .unwrap_err()
        .contains("NOT_CONFIGURED"));
}
#[test]
fn restrictions_and_disputed_pairs_do_not_enter_discovery() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let p = proposed(&s);
        for text in [
            "Do not analyze this.",
            "Please listen.",
            "don't look back at family.",
        ] {
            let mut r = s[0].record.clone();
            r["source"]["raw"]["text"] = json!(text);
            assert!(!eligible(&r));
        }
        crate::beta_loop::advance(
            &db,
            crate::beta_loop::Advance {
                id: "disputed-run".into(),
                source_id: id(&s[0]).into(),
                expected_revision: None,
                state: "SAVED".into(),
                snapshot: Some(json!({})),
                diagnostic: None,
                source_refs: vec![id(&s[1]).into()],
            },
        )
        .await
        .unwrap();
        crate::beta_loop::feedback(
            &db,
            crate::beta_loop::Feedback {
                id: "test-denial".into(),
                run_id: Some("disputed-run".into()),
                candidate_id: None,
                revision_id: None,
                category: "SOURCES_DIFFER".into(),
                details: None,
                effect_event: None,
                selected_source_id: Some(id(&s[1]).into()),
                deny_relation: true,
            },
        )
        .await
        .unwrap();
        assert!(commit(&db, &s, &p, &json!({}), 0, now()).await.is_err());
        db.pool().close().await;
    });
}

#[test]
fn copied_withdrawn_proof_under_new_ids_cannot_return_as_new_evidence() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let d = commit(&db, &s, &proposed(&s), &json!({}), 0, now())
            .await
            .unwrap();
        let cid = d.versions[0].candidate_id.clone();
        apply(
            &db,
            Request {
                expected_revision: 1,
                operation: Operation::Review {
                    candidate_id: cid,
                    version: 1,
                    action: "REJECT".into(),
                    details: None,
                    retained_scope: None,
                    changed_interpretation: None,
                    correction_target: None,
                },
            },
            now(),
        )
        .await
        .unwrap();
        let repo = SqliteSelfModelRepository::new(db.clone());
        for (i, s) in s.iter().enumerate() {
            let sid = format!("copy-{i}");
            let turn = RawUserTurn::new(
                RawUserTurnId::new(&sid).unwrap(),
                SelfSubjectId::new("self").unwrap(),
                raw(s),
                now(),
            )
            .unwrap();
            repo.create_raw_user_turn_atomic(&turn, None).await.unwrap();
            crate::beta_loop::source_provenance(
                &db,
                &sid,
                "USER_VOLUNTEERED",
                Some(format!("copy-episode-{i}")),
            )
            .await
            .unwrap();
            let mut wire = s.record["semantic"]["wire"].clone();
            wire["sourceTurnId"] = json!(sid);
            wire["items"][0]["support"]["sourceTurnId"] = json!(sid);
            history::record(
                &db,
                history::SemanticRecord {
                    source_id: sid,
                    provider_identity: json!({"fixture":true}),
                    wire,
                },
            )
            .await
            .unwrap();
        }
        let copies: Vec<_> = plan(&db, None)
            .await
            .unwrap()
            .into_iter()
            .filter(|s| id(s).starts_with("copy-"))
            .collect();
        assert_eq!(copies.len(), 3);
        let err = commit(&db, &copies, &proposed(&copies), &json!({}), 2, now() + 1)
            .await
            .unwrap_err();
        assert!(format!("{err:?}").contains("Copied withdrawn proof"));
        assert_eq!(load(&db).await.unwrap().revision, 2);
        db.pool().close().await;
    });
}

#[test]
fn locale_and_audit_boundary_preserve_abstraction_but_withhold_bad_or_incomplete_reviews() {
    run(async {
        let db = fixture().await;
        let s = plan(&db, None).await.unwrap();
        let p = proposed(&s);
        let mut bounded = p.clone();
        bounded.limits.clear();
        bounded.alternatives.clear();
        bound_explanation(&mut bounded, "en");
        assert_eq!(bounded.alternatives,vec!["These may be separate choices in their own contexts rather than one recurring consideration."]);
        assert!(locale_ok(&s, &p, "en"));
        assert!(!locale_ok(&s, &p, "zh-CN"));
        let mut zh = p.clone();
        for (field, value) in claim_fields(&zh) {
            assert!(!field.is_empty() && !value.is_empty());
        }
        zh.statement = "这些记录提示，自主选择可能是工作与关系中反复出现的考虑。".into();
        zh.context = "工作和关系中的选择".into();
        zh.rationale = "不同情境中的记录都涉及自主参与选择，但这仍是暂定解释。".into();
        zh.limits = vec!["这些经历不足以确定稳定的人格特点。".into()];
        zh.alternatives = vec!["具体安排也可能比一般偏好更关键。".into()];
        for a in &mut zh.assessments {
            a.context = "不同情境中的选择".into();
            a.reason = "原话提及自主参与选择。".into();
        }
        assert!(locale_ok(&s, &zh, "zh-CN"));
        assert!(!locale_ok(&s, &zh, "en"));
        assert!(assess(&s, &zh).is_ok());
        let input = audit_input(&s, &p);
        let v: Value = serde_json::from_str(&input).unwrap();
        let claims = v["claims"].as_array().unwrap();
        let checks:Vec<Value>=claims.iter().map(|c|json!({"field":c["field"],"judgment":if c["field"]=="statement"{"GROUNDED_PROVISIONAL_INFERENCE"}else if c["field"].as_str().unwrap().starts_with("alternative:"){ "UNCERTAIN_NONCAUSAL_ALTERNATIVE" }else{"SOURCE_OBSERVATION"},"reason":"Reviewed against the selected records"})).collect();
        assert!(audit_ok(&input, &json!({"parsed":{"checks":checks}})));
        let mut bad = checks.clone();
        bad[4]["judgment"] = json!("UNSUPPORTED");
        assert!(!audit_ok(&input, &json!({"parsed":{"checks":bad}})));
        assert!(!audit_ok(
            &input,
            &json!({"parsed":{"checks":&checks[..checks.len()-1]}})
        ));
        db.pool().close().await;
    });
}

#[test]
#[ignore = "Focused real CUDA grounding and locale review, with fresh independent records"]
fn task073_fix_real_cuda() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_FIX_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task073-fix/real-cuda");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases:Vec<(&str,&str,Vec<String>)>=vec![
 ("zh_english","zh-CN",vec!["2026-02-11: Before a work demo I left Friday morning open so I could answer unexpected questions.".into(),"2026-06-03: I reserved an extra hour before a family gathering so I could adjust if the plan shifted.".into()]),
 ("en_chinese","en",vec!["2026-02-11：工作展示前，我留出半天，以便需求变化时调整。".into(),"2026-06-03：家人聚会前，我留出一小时，以便计划变化时调整。".into()]),
 ("mixed_limit","zh-CN",vec!["2026-04-08: I built extra time into a project review to handle changes.".into(),"2026-07-12：我给火车换乘留下余量，以免延误影响后续安排。".into(),"2026-09-15: When plans are fixed, I sometimes leave no extra time at all.".into()])];
        std::fs::write(
            out.join("frozen-inputs.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        let mut rows = vec![];
        for (key, locale, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let data = input(&sources);
            let local = provider.clone();
            let locale_owned = locale.to_string();
            let proposal = tauri::async_runtime::spawn_blocking(move || {
                local.discovery_proposal(&data, &locale_owned)
            })
            .await
            .unwrap();
            let mut result = json!({"status":"UNAVAILABLE"});
            let mut audit = Value::Null;
            if let Ok(receipt) = &proposal {
                if receipt["parsed"]["candidate"].is_null() {
                    result = json!({"status":"INSUFFICIENT_EVIDENCE"});
                } else if let Ok(p) =
                    serde_json::from_value::<Proposal>(receipt["parsed"]["candidate"].clone())
                {
                    result = if let Err(e) = assess(&sources, &p) {
                        json!({"status":"STRUCTURE_WITHHELD","error":format!("{e:?}")})
                    } else if !locale_ok(&sources, &p, locale) {
                        json!({"status":"LOCALE_WITHHELD"})
                    } else {
                        let input = audit_input(&sources, &p);
                        if input.len() > 8192 {
                            json!({"status":"SCOPE_WITHHELD"})
                        } else {
                            let local = provider.clone();
                            audit = match tauri::async_runtime::spawn_blocking(move || {
                                local.discovery_audit(&input)
                            })
                            .await
                            .unwrap()
                            {
                                Ok(v) => v,
                                Err(e) => json!({"error":e}),
                            };
                            let input = audit_input(&sources, &p);
                            if audit_ok(&input, &audit) {
                                let identity = json!({"runtime":provider.snapshot(),"requestedLocale":locale,"groundingAudit":audit,"contract":"DISCOVERY-v3"});
                                match commit(&db, &sources, &p, &identity, 0, now()).await {
                                    Ok(d) => {
                                        json!({"status":"PUBLISHED","candidate":d.versions.last()})
                                    }
                                    Err(e) => {
                                        json!({"status":"GOVERNANCE_WITHHELD","error":format!("{e:?}")})
                                    }
                                }
                            } else {
                                json!({"status":"GROUNDING_WITHHELD"})
                            }
                        }
                    };
                } else {
                    result = json!({"status":"INVALID_RESULT"});
                }
            }
            rows.push(json!({"key":key,"locale":locale,"words":words,"sourceIds":sources.iter().map(id).collect::<Vec<_>>(),"proposal":proposal,"audit":audit,"decision":result,"runtime":provider.snapshot()}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&rows).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
        // The old English-language native failure is labeled regression material, not fresh evaluation.
        let before: Value = serde_json::from_slice(
            &std::fs::read(
                "target/legacy-local-qa/task073-discovery/native-discovery-before-review.json",
            )
            .unwrap(),
        )
        .unwrap();
        let reason = before["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["kind"] == "REASONING_PROPOSAL")
            .unwrap();
        let p: Proposal = serde_json::from_value(reason["payload"]["discovery"].clone()).unwrap();
        let db = database(&out.join("old-regression.db"), &fresh_examples()).await;
        let sources = plan(&db, None).await.unwrap();
        let input = audit_input(&sources, &p);
        let local = provider.clone();
        let old = tauri::async_runtime::spawn_blocking(move || local.discovery_audit(&input))
            .await
            .unwrap();
        let allowed = old
            .as_ref()
            .is_ok_and(|r| audit_ok(&audit_input(&sources, &p), r));
        std::fs::write(out.join("old-regression.json"),serde_json::to_vec_pretty(&json!({"audit":old,"allowed":allowed,"oldLocaleZhAllowed":locale_ok(&sources,&p,"zh-CN")})).unwrap()).unwrap();
        db.pool().close().await;
    });
}

#[test]
#[ignore = "One final-contract real CUDA bilingual check on newly frozen records"]
fn task073_fix_final_cuda() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_FIX_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task073-fix/final-cuda");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases:Vec<(&str,&str,Vec<String>)>=vec![
 ("zh_autonomy_en_sources","zh-CN",vec!["2026-01-20: I chose the order of my assignments myself rather than waiting for a manager to decide.".into(),"2026-04-11: I told a friend I wanted to make the travel choice together rather than have it made for me.".into()]),
 ("en_creative_zh_sources","en",vec!["2026-03-05：我在绘画课前预留半小时，方便修改草图。".into(),"2026-07-09：我给写作练习留出一个晚上，方便调整结构。".into()])];
        std::fs::write(
            out.join("frozen-inputs.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        let mut rows = vec![];
        for (key, locale, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let data = input(&sources);
            let local = provider.clone();
            let locale_owned = locale.to_owned();
            let proposal = tauri::async_runtime::spawn_blocking(move || {
                local.discovery_proposal(&data, &locale_owned)
            })
            .await
            .unwrap();
            let mut audit = Value::Null;
            let mut result = json!({"status":"UNAVAILABLE"});
            if let Ok(r) = &proposal {
                if r["parsed"]["candidate"].is_null() {
                    result = json!({"status":"INSUFFICIENT_EVIDENCE"});
                } else if let Ok(mut p) =
                    serde_json::from_value::<Proposal>(r["parsed"]["candidate"].clone())
                {
                    if !p.limits.is_empty() || !p.alternatives.is_empty() {
                        result = json!({"status":"INVALID_SIDE_FIELDS"});
                    } else {
                        bound_explanation(&mut p, locale);
                        if let Err(e) = assess(&sources, &p) {
                            result =
                                json!({"status":"STRUCTURE_WITHHELD","error":format!("{e:?}")});
                        } else if !locale_ok(&sources, &p, locale) {
                            result = json!({"status":"LOCALE_WITHHELD"});
                        } else {
                            let input = audit_input(&sources, &p);
                            if input.len() > 8192 {
                                result = json!({"status":"SCOPE_WITHHELD"});
                            } else {
                                let local = provider.clone();
                                audit = match tauri::async_runtime::spawn_blocking(move || {
                                    local.discovery_audit(&input)
                                })
                                .await
                                .unwrap()
                                {
                                    Ok(v) => v,
                                    Err(e) => json!({"error":e}),
                                };
                                if audit_ok(&audit_input(&sources, &p), &audit) {
                                    let identity = json!({"runtime":provider.snapshot(),"requestedLocale":locale,"groundingAudit":audit,"contract":"DISCOVERY-v3"});
                                    result = match commit(&db, &sources, &p, &identity, 0, now())
                                        .await
                                    {
                                        Ok(d) => {
                                            json!({"status":"PUBLISHED","candidate":d.versions.last()})
                                        }
                                        Err(e) => {
                                            json!({"status":"GOVERNANCE_WITHHELD","error":format!("{e:?}")})
                                        }
                                    };
                                } else {
                                    result = json!({"status":"GROUNDING_WITHHELD"});
                                }
                            }
                        }
                    }
                } else {
                    result = json!({"status":"INVALID_RESULT"});
                }
            }
            rows.push(json!({"key":key,"locale":locale,"words":words,"proposal":proposal,"audit":audit,"decision":result,"runtime":provider.snapshot()}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&rows).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
    });
}

#[test]
#[ignore = "Fresh isolated native QA path for the final Chinese UI contract"]
fn seed_task073_fix_native_qa() {
    run(async {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .to_path_buf();
        assert!(root.ends_with("task073-discovery"));
        let dir = root.join("work/qa-sessions/session-073000000004");
        let words=vec!["2026-02-02: I set aside a morning before a work presentation so I could respond if its scope changed.".into(),"2026-05-14: I kept a spare evening before volunteering so I could adjust if the schedule shifted.".into(),"2026-08-21: I reserved an extra hour before a flight so delays would not disrupt a later plan.".into()];
        let db = database(&dir.join("nous-qa.db"), &words).await;
        sqlx::query("CREATE TABLE qa_sandbox_identity(session TEXT NOT NULL)")
            .execute(db.pool())
            .await
            .unwrap();
        sqlx::query("INSERT INTO qa_sandbox_identity VALUES ('session-073000000004')")
            .execute(db.pool())
            .await
            .unwrap();
        std::fs::write(
            dir.join("qa.json"),
            r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"REOPEN"}"#,
        )
        .unwrap();
        std::fs::write(dir.join("local-model-assets.json"),r#"{"runtime":"../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe","model":"../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf"}"#).unwrap();
        db.pool().close().await;
    });
}

#[test]
#[ignore = "One final-contract real CUDA bilingual check on newly frozen records"]
fn task074_depth_cuda() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_FIX_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task074-depth/real-cuda");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases:Vec<(&str,&str,Vec<String>)>=vec![
 ("context","zh-CN",vec!["2026-01-10: I selected my own project tasks because I wanted a say in the plan.".into(),"2026-04-20: I asked to choose my own training schedule rather than follow an assigned one.".into(),"2026-07-12: During a complex equipment repair I appreciated the technician choosing the steps for me.".into()]),
 ("change","en",vec!["2024-02-10: I preferred doing design reviews alone.".into(),"2026-08-15: I used to prefer doing design reviews alone, but now I prefer reviewing designs with colleagues.".into()])];
        std::fs::write(
            out.join("frozen-inputs.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        let mut rows = vec![];
        for (key, locale, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let data = input(&sources);
            let local = provider.clone();
            let locale_owned = locale.to_owned();
            let proposal = tauri::async_runtime::spawn_blocking(move || {
                local.discovery_proposal(&data, &locale_owned)
            })
            .await
            .unwrap();
            let mut audit = Value::Null;
            let mut result = json!({"status":"UNAVAILABLE"});
            if let Ok(r) = &proposal {
                if r["parsed"]["candidate"].is_null() {
                    result = json!({"status":"INSUFFICIENT_EVIDENCE"});
                } else if let Ok(mut p) =
                    serde_json::from_value::<Proposal>(r["parsed"]["candidate"].clone())
                {
                    if !p.limits.is_empty() || !p.alternatives.is_empty() {
                        result = json!({"status":"INVALID_SIDE_FIELDS"});
                    } else {
                        bound_explanation(&mut p, locale);
                        if let Err(e) = assess(&sources, &p) {
                            result =
                                json!({"status":"STRUCTURE_WITHHELD","error":format!("{e:?}")});
                        } else if !locale_ok(&sources, &p, locale) {
                            result = json!({"status":"LOCALE_WITHHELD"});
                        } else {
                            let input = audit_input(&sources, &p);
                            if input.len() > 8192 {
                                result = json!({"status":"SCOPE_WITHHELD"});
                            } else {
                                let local = provider.clone();
                                audit = match tauri::async_runtime::spawn_blocking(move || {
                                    local.discovery_audit(&input)
                                })
                                .await
                                .unwrap()
                                {
                                    Ok(v) => v,
                                    Err(e) => json!({"error":e}),
                                };
                                if audit_ok(&audit_input(&sources, &p), &audit) {
                                    let identity = json!({"runtime":provider.snapshot(),"requestedLocale":locale,"groundingAudit":audit,"contract":"DISCOVERY-v3"});
                                    result = match commit(&db, &sources, &p, &identity, 0, now())
                                        .await
                                    {
                                        Ok(d) => {
                                            json!({"status":"PUBLISHED","candidate":d.versions.last()})
                                        }
                                        Err(e) => {
                                            json!({"status":"GOVERNANCE_WITHHELD","error":format!("{e:?}")})
                                        }
                                    };
                                } else {
                                    result = json!({"status":"GROUNDING_WITHHELD"});
                                }
                            }
                        }
                    }
                } else {
                    result = json!({"status":"INVALID_RESULT"});
                }
            }
            rows.push(json!({"key":key,"locale":locale,"words":words,"proposal":proposal,"audit":audit,"decision":result,"runtime":provider.snapshot()}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&rows).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
    });
}

#[test]
#[ignore = "One final-contract real CUDA bilingual check on newly frozen records"]
fn task074_context_revision_cuda() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_FIX_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task074-depth/context-revision-cuda");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let cases:Vec<(&str,&str,Vec<String>)>=vec![
 ("context_replay","zh-CN",vec!["2026-04-08: I built extra time into a project review to handle changes.".into(),"2026-07-12：我给火车换乘留下余量，以免延误影响后续安排。".into(),"2026-09-15: When plans are fixed, I sometimes leave no extra time at all.".into()]),
 ("belief_revision","en",vec!["2023-02-10: My view was that all museum entry should be free.".into(),"2026-08-15: My view has changed. I now believe museums can charge entry if they also offer free admission days.".into()])];
        std::fs::write(
            out.join("frozen-inputs.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        let mut rows = vec![];
        for (key, locale, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let data = input(&sources);
            let local = provider.clone();
            let locale_owned = locale.to_owned();
            let proposal = tauri::async_runtime::spawn_blocking(move || {
                local.discovery_proposal(&data, &locale_owned)
            })
            .await
            .unwrap();
            let mut audit = Value::Null;
            let mut result = json!({"status":"UNAVAILABLE"});
            if let Ok(r) = &proposal {
                if r["parsed"]["candidate"].is_null() {
                    result = json!({"status":"INSUFFICIENT_EVIDENCE"});
                } else if let Ok(mut p) =
                    serde_json::from_value::<Proposal>(r["parsed"]["candidate"].clone())
                {
                    if !p.limits.is_empty() || !p.alternatives.is_empty() {
                        result = json!({"status":"INVALID_SIDE_FIELDS"});
                    } else {
                        bound_explanation(&mut p, locale);
                        if let Err(e) = assess(&sources, &p) {
                            result =
                                json!({"status":"STRUCTURE_WITHHELD","error":format!("{e:?}")});
                        } else if !locale_ok(&sources, &p, locale) {
                            result = json!({"status":"LOCALE_WITHHELD"});
                        } else {
                            let input = audit_input(&sources, &p);
                            if input.len() > 8192 {
                                result = json!({"status":"SCOPE_WITHHELD"});
                            } else {
                                let local = provider.clone();
                                audit = match tauri::async_runtime::spawn_blocking(move || {
                                    local.discovery_audit(&input)
                                })
                                .await
                                .unwrap()
                                {
                                    Ok(v) => v,
                                    Err(e) => json!({"error":e}),
                                };
                                if audit_ok(&audit_input(&sources, &p), &audit) {
                                    let identity = json!({"runtime":provider.snapshot(),"requestedLocale":locale,"groundingAudit":audit,"contract":"DISCOVERY-v3"});
                                    result = match commit(&db, &sources, &p, &identity, 0, now())
                                        .await
                                    {
                                        Ok(d) => {
                                            json!({"status":"PUBLISHED","candidate":d.versions.last()})
                                        }
                                        Err(e) => {
                                            json!({"status":"GOVERNANCE_WITHHELD","error":format!("{e:?}")})
                                        }
                                    };
                                } else {
                                    result = json!({"status":"GROUNDING_WITHHELD"});
                                }
                            }
                        }
                    }
                } else {
                    result = json!({"status":"INVALID_RESULT"});
                }
            }
            rows.push(json!({"key":key,"locale":locale,"words":words,"proposal":proposal,"audit":audit,"decision":result,"runtime":provider.snapshot()}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&rows).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
    });
}

#[test]
#[ignore = "One final-contract real CUDA bilingual check on newly frozen records"]
fn task074_bound_change_replay() {
    run(async {
        assert_eq!(std::env::var("NOUS_TASK073_FIX_CUDA").as_deref(), Ok("1"));
        let out = PathBuf::from("target/legacy-local-qa/task074-depth/bound-change-replay");
        assert!(!out.exists());
        std::fs::create_dir_all(&out).unwrap();
        struct Shutdown(LocalSemanticProvider);
        impl Drop for Shutdown {
            fn drop(&mut self) {
                self.0.shutdown();
            }
        }
        let provider = LocalSemanticProvider::default();
        let _shutdown = Shutdown(provider.clone());
        provider.set_secret_dir(out.join("secrets"));
        provider.configure(PathBuf::from("../experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),PathBuf::from("../experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let frozen: Value=serde_json::from_slice(&std::fs::read("target/legacy-local-qa/task074-depth/context-revision-cuda/results.json").unwrap()).unwrap();
        let words:Vec<String>=serde_json::from_value(frozen[1]["words"].clone()).unwrap();
        let cases=vec![("belief_revision_replay","en",words)];
        std::fs::write(
            out.join("frozen-inputs.json"),
            serde_json::to_vec_pretty(&cases).unwrap(),
        )
        .unwrap();
        let mut rows = vec![];
        for (key, locale, words) in cases {
            let db = database(&out.join(format!("{key}.db")), &words).await;
            let sources = plan(&db, None).await.unwrap();
            let proposal:Result<Value,String>=Ok(frozen[1]["proposal"]["Ok"].clone());
            let mut audit = Value::Null;
            let mut result = json!({"status":"UNAVAILABLE"});
            if let Ok(r) = &proposal {
                if r["parsed"]["candidate"].is_null() {
                    result = json!({"status":"INSUFFICIENT_EVIDENCE"});
                } else if let Ok(mut p) =
                    serde_json::from_value::<Proposal>(r["parsed"]["candidate"].clone())
                {
                    if !p.limits.is_empty() || !p.alternatives.is_empty() {
                        result = json!({"status":"INVALID_SIDE_FIELDS"});
                    } else {
                        bound_explanation(&mut p, locale);
                        bind_change_basis(&sources, &mut p);
                        if let Err(e) = assess(&sources, &p) {
                            result =
                                json!({"status":"STRUCTURE_WITHHELD","error":format!("{e:?}")});
                        } else if !locale_ok(&sources, &p, locale) {
                            result = json!({"status":"LOCALE_WITHHELD"});
                        } else {
                            let input = audit_input(&sources, &p);
                            if input.len() > 8192 {
                                result = json!({"status":"SCOPE_WITHHELD"});
                            } else {
                                let local = provider.clone();
                                audit = match tauri::async_runtime::spawn_blocking(move || {
                                    local.discovery_audit(&input)
                                })
                                .await
                                .unwrap()
                                {
                                    Ok(v) => v,
                                    Err(e) => json!({"error":e}),
                                };
                                if audit_ok(&audit_input(&sources, &p), &audit) {
                                    let identity = json!({"runtime":provider.snapshot(),"requestedLocale":locale,"groundingAudit":audit,"contract":"DISCOVERY-v3"});
                                    result = match commit(&db, &sources, &p, &identity, 0, now())
                                        .await
                                    {
                                        Ok(d) => {
                                            json!({"status":"PUBLISHED","candidate":d.versions.last()})
                                        }
                                        Err(e) => {
                                            json!({"status":"GOVERNANCE_WITHHELD","error":format!("{e:?}")})
                                        }
                                    };
                                } else {
                                    result = json!({"status":"GROUNDING_WITHHELD"});
                                }
                            }
                        }
                    }
                } else {
                    result = json!({"status":"INVALID_RESULT"});
                }
            }
            rows.push(json!({"key":key,"locale":locale,"words":words,"proposal":proposal,"audit":audit,"decision":result,"runtime":provider.snapshot()}));
            std::fs::write(
                out.join("results.json"),
                serde_json::to_vec_pretty(&rows).unwrap(),
            )
            .unwrap();
            db.pool().close().await;
        }
    });
}

async fn authorized(a:&crate::native_interaction::Authority)->crate::native_interaction::Ticket {
    let session=a.open("main").await.unwrap();
    a.update("main",&session,1,"ALLOW",false).await.unwrap();
    a.begin("main",&session,1).await.unwrap()
}
async fn stored(db:&SharedSqlitePool)->String {
    sqlx::query_scalar("SELECT document FROM candidate_review_workspace WHERE id=1").fetch_one(db.pool()).await.unwrap()
}
#[test]
fn native_revocation_before_commit_and_fresh_reauthorization() {run(async {
    for reason in ["NO_ANALYSIS","CARE"] {
        let db=fixture().await; let s=plan(&db,None).await.unwrap(); let p=proposed(&s);
        let a=crate::native_interaction::Authority::default(); let old=authorized(&a).await;
        let before=stored(&db).await;
        a.update("main",&old.session,2,reason,false).await.unwrap();
        assert_eq!(authorized_commit(&a,"main",&old,&db,&s,&p,&json!({}),0).await.unwrap_err(),"DISCOVERY_REVOKED");
        assert_eq!(stored(&db).await,before);
        a.update("main",&old.session,3,"ALLOW",false).await.unwrap();
        assert!(authorized_commit(&a,"main",&old,&db,&s,&p,&json!({}),0).await.is_err());
        let new=a.begin("main",&old.session,3).await.unwrap();
        let doc=authorized_commit(&a,"main",&new,&db,&s,&p,&json!({}),0).await.unwrap();
        assert_eq!(doc.versions.len(),1); assert_eq!(doc.versions[0].lifecycle,"PENDING");
        assert_ne!(stored(&db).await,before);db.pool().close().await;
    }
});}
#[test]
fn native_commit_linearizes_before_waiting_withdrawal() {run(async {
    use std::{future::Future,task::Poll};
    let db=fixture().await;let s=plan(&db,None).await.unwrap();let p=proposed(&s);
    let a=crate::native_interaction::Authority::default();let t=authorized(&a).await;
    let mut withdrawal=Box::pin(a.update("main",&t.session,2,"NO_ANALYSIS",false));
    // Explicitly poll the competing update while the production authority holds
    // its lock. No sleeps or dependence on model scheduling.
    a.with_commit("main",&t,async {
        std::future::poll_fn(|cx|{assert!(withdrawal.as_mut().poll(cx).is_pending());Poll::Ready(())}).await;
        commit(&db,&s,&p,&json!({}),0,now()).await.unwrap();
        std::future::poll_fn(|cx|{assert!(withdrawal.as_mut().poll(cx).is_pending());Poll::Ready(())}).await;
    }).await.unwrap();
    let committed=stored(&db).await;
    assert_eq!(withdrawal.await.unwrap(),2);
    assert_eq!(stored(&db).await,committed);
    assert_eq!(load(&db).await.unwrap().versions.len(),1);
    assert!(!a.current("main",&t).await); db.pool().close().await;
});}
#[test]
fn native_overlapping_reload_restart_and_window_scope() {run(async {
    let db=fixture().await;let s=plan(&db,None).await.unwrap();let p=proposed(&s);
    let a=crate::native_interaction::Authority::default();let old=authorized(&a).await;
    let latest=a.begin("main",&old.session,1).await.unwrap();
    assert!(authorized_commit(&a,"main",&old,&db,&s,&p,&json!({}),0).await.is_err());
    assert_eq!(load(&db).await.unwrap().versions.len(),0);
    let other=a.open("other-window").await.unwrap();
    a.update("other-window",&other,1,"CARE",false).await.unwrap();
    assert!(a.current("main",&latest).await);
    assert!(!a.current("other-window",&latest).await);
    let reopened=a.open("main").await.unwrap();assert_ne!(reopened,old.session);
    a.update("main",&reopened,1,"ALLOW",false).await.unwrap();
    assert!(authorized_commit(&a,"main",&latest,&db,&s,&p,&json!({}),0).await.is_err());
    let new=a.begin("main",&reopened,1).await.unwrap();
    let restarted=crate::native_interaction::Authority::default();
    assert!(!restarted.current("main",&new).await);
    authorized_commit(&a,"main",&new,&db,&s,&p,&json!({}),0).await.unwrap();
    assert_eq!(load(&db).await.unwrap().versions.len(),1);db.pool().close().await;
});}
#[test]
fn native_source_change_and_transaction_failure_leave_no_partial_candidate() {run(async {
    for correction in [true,false] {
        let db=fixture().await;let s=plan(&db,None).await.unwrap();let p=proposed(&s);
        let a=crate::native_interaction::Authority::default();let t=authorized(&a).await;
        let before=stored(&db).await;
        if correction {sqlx::query("UPDATE history_semantics SET revision=revision+1 WHERE source_id=?").bind(id(&s[0])).execute(db.pool()).await.unwrap();}
        else {sqlx::raw_sql("CREATE TRIGGER task075_fail BEFORE UPDATE ON candidate_review_workspace BEGIN SELECT RAISE(ABORT, 'injected transaction failure'); END").execute(db.pool()).await.unwrap();}
        assert_eq!(authorized_commit(&a,"main",&t,&db,&s,&p,&json!({}),0).await.unwrap_err(),"DISCOVERY_COMMIT_REJECTED");
        assert_eq!(stored(&db).await,before);
        assert!(!a.current("main",&t).await);
        if !correction {sqlx::raw_sql("DROP TRIGGER task075_fail").execute(db.pool()).await.unwrap();}
        assert_eq!(load(&db).await.unwrap().versions.len(),0);db.pool().close().await;
    }
});}
#[test]
fn native_assessment_and_out_of_order_intent_updates_fail_closed() {run(async {
    let a=crate::native_interaction::Authority::default();let t=authorized(&a).await;
    a.update("main",&t.session,3,"CARE",false).await.unwrap();
    assert_eq!(a.update("main",&t.session,2,"ALLOW",false).await.unwrap(),3);
    assert!(a.begin("main",&t.session,2).await.is_err());
    assert!(a.begin("main",&t.session,3).await.is_err());
    a.update("main",&t.session,4,"ALLOW",true).await.unwrap();
    assert!(a.begin("main",&t.session,4).await.is_err());
    a.update("main",&t.session,5,"ALLOW",false).await.unwrap();
    assert!(a.begin("main",&t.session,5).await.is_ok());
    assert!(!a.current("main",&t).await);
});}


#[test]
fn native_only_newest_overlapping_request_can_commit_once() {run(async {
    let db=fixture().await;let s=plan(&db,None).await.unwrap();let p=proposed(&s);
    let a=crate::native_interaction::Authority::default();let old=authorized(&a).await;
    let new=a.begin("main",&old.session,old.sequence).await.unwrap();
    assert!(authorized_commit(&a,"main",&old,&db,&s,&p,&json!({}),0).await.is_err());
    assert!(load(&db).await.unwrap().versions.is_empty());
    authorized_commit(&a,"main",&new,&db,&s,&p,&json!({}),0).await.unwrap();
    let final_document=stored(&db).await;
    assert!(authorized_commit(&a,"main",&old,&db,&s,&p,&json!({}),1).await.is_err());
    assert!(authorized_commit(&a,"main",&new,&db,&s,&p,&json!({}),1).await.is_err());
    assert_eq!(stored(&db).await,final_document);
    assert_eq!(load(&db).await.unwrap().versions.len(),1);db.pool().close().await;
});}



#[test]
fn task104_preexisting_reversed_stance_is_ineligible_for_new_discovery() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/task104-stance-replay.json"
    )).unwrap();
    // Both wires describe the same original; only the second uses the independent event.
    for (case, expected) in [(&cases[0], false), (&cases[2], true)] {
        let record = serde_json::json!({
            "source": { "origin": "USER_VOLUNTEERED", "episodeId": "episode",
                "raw": { "text": case["raw"] } },
            "semantic": { "wire": case["wire"] }
        });
        assert_eq!(eligible(&record), expected, "{}", case["name"]);
    }
}
