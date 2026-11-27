use super::*;
use serde_json::{json, Value};
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::future::ready;

async fn fixture() -> (SqlitePool, SharedSqlitePool) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    for migration in crate::migrations() {
        sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
    }
    sqlx::raw_sql(
        r#"INSERT INTO self_subjects VALUES('test','Synthetic profile',1);
         INSERT INTO raw_user_turns VALUES
            ('original','test','synthetic reference 中文',2),
            ('answer','test','synthetic clarification 补充',3),
            ('legacy','test','synthetic earlier answer',4),
            ('story','test','synthetic newer answer',5);
         INSERT INTO onboarding_context_versions VALUES
            ('legacy-version','attention','legacy',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',4);
         INSERT INTO story_calibration_versions VALUES
            ('story-version','misunderstood','story',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',5);
         INSERT INTO beta_runs VALUES('run','original',1,'CLARIFYING',1,2,'synthetic payload',NULL);
         INSERT INTO beta_clarification_answers VALUES('answer','original','run');
         INSERT INTO beta_run_sources VALUES('run','original');
         INSERT INTO beta_feedback VALUES('feedback','run','candidate','revision','fixture','fixture','OPEN',2,'synthetic comment',NULL,'original');
         INSERT INTO beta_feedback_sources VALUES('feedback','original');
         INSERT INTO observations VALUES('o','test',NULL,'synthetic observation',6);
         INSERT INTO observation_representation_origins VALUES('o','test',0,NULL,'userManualEntry');
         INSERT INTO observation_source_references VALUES('o-source','o','test',0,'original','available');
         INSERT INTO beliefs VALUES('b','test',6);
         INSERT INTO belief_revisions (id,belief_id,revision_number,proposition,origin,created_at_ms) VALUES
            ('br','b',1,'synthetic belief','InitialUserEntry',6),
            ('br2','b',2,'synthetic revision','UserCorrection',7);
         INSERT INTO evidence_links
            (id,subject_id,relationship_kind,provenance,source_kind,source_observation_id,
             target_kind,target_belief_id,target_belief_revision_id,created_at_ms)
         VALUES('e','test','Contextualizes','UserAuthored','Observation','o','BeliefRevision','b','br',8);
         INSERT INTO history_documents(source_id,body) VALUES('answer','syntheticclarification');
         UPDATE candidate_review_workspace SET revision=4,
           document=json_set(document,'$.revision',4,'$.nodes',json('[{"id":"candidate","sourceId":"original"}]'));
         UPDATE self_model_revision_workspace SET revision=8,
           document=json_set(document,'$.revision',8,'$.authorizations',json('[{"id":"receipt","candidateId":"candidate"}]'));
         UPDATE onboarding_workspace SET current_question=4, revision=2, updated_at_ms=8, completed_at_ms=8, status='COMPLETED';
         UPDATE story_calibration_workspace SET current_question=4, revision=6, updated_at_ms=8, status='COMPLETED';
         UPDATE app_metadata SET value='true' WHERE key='automatic_understanding';
         INSERT INTO app_metadata VALUES('history_cr_imported','1');"#,
    )
    .execute(&pool)
    .await
    .unwrap();
    (pool.clone(), SharedSqlitePool::from_test_pool(pool))
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM \"{table}\""))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[test]
fn clears_dependency_graph_keeps_preferences_and_supports_new_records() {
    tauri::async_runtime::block_on(async {
        let (pool, database) = fixture().await;
        assert_eq!(count(&pool, "evidence_links").await, 1);
        let matches =
            "SELECT count(*) FROM history_fts WHERE history_fts MATCH 'syntheticclarification'";
        assert_eq!(
            sqlx::query_scalar::<_, i64>(matches)
                .fetch_one(&pool)
                .await
                .unwrap(),
            1
        );
        let schema_before: Vec<String> =
            sqlx::query_scalar("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")
                .fetch_all(&pool)
                .await
                .unwrap();

        clear(&database).await.unwrap();

        for table in PERSONAL_TABLES {
            assert_eq!(count(&pool, table).await, 0, "{table}");
        }
        assert_eq!(
            sqlx::query_scalar::<_, i64>(matches)
                .fetch_one(&pool)
                .await
                .unwrap(),
            0
        );
        let metadata: Vec<(String, String)> =
            sqlx::query_as("SELECT key,value FROM app_metadata ORDER BY key")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(
            metadata,
            [
                ("automatic_understanding".into(), "true".into()),
                ("schema_version".into(), "15".into())
            ]
        );
        let schema_after: Vec<String> =
            sqlx::query_scalar("SELECT sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")
                .fetch_all(&pool)
                .await
                .unwrap();
        assert_eq!(schema_before, schema_after);

        for (table, expected) in [
            (
                "candidate_review_workspace",
                json!({"format":"CR-v1","revision":5,"nodes":[],"versions":[],"reviews":[]}),
            ),
            (
                "self_model_revision_workspace",
                json!({"format":"SM-v1","revision":9,"proposals":[],"versions":[],"authorizations":[],"authoredSources":[],"events":[],"relations":[]}),
            ),
        ] {
            let document: String = sqlx::query_scalar(&format!("SELECT document FROM {table}"))
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(serde_json::from_str::<Value>(&document).unwrap(), expected);
        }
        for (table, revision) in [
            ("onboarding_workspace", 3),
            ("story_calibration_workspace", 7),
        ] {
            let state: (String, i64, i64, i64) = sqlx::query_as(&format!(
                "SELECT status,current_question,revision,updated_at_ms FROM {table}",
            ))
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(state, ("SKIPPED".to_owned(), 0, revision, 0));
        }
        assert!(sqlx::query("PRAGMA foreign_key_check")
            .fetch_all(&pool)
            .await
            .unwrap()
            .is_empty());
        assert_eq!(
            sqlx::query_scalar::<_, String>("PRAGMA integrity_check")
                .fetch_one(&pool)
                .await
                .unwrap(),
            "ok"
        );

        let repo = crate::persistence::SqliteSelfModelRepository::new(database.clone());
        let entry = crate::application::SubmitRawUserTurnInput {
            id: "fresh".into(),
            text: "A new note 新的一条记录".into(),
        };
        crate::application::submit_raw_user_turn(&repo, entry, 10)
            .await
            .unwrap();
        assert_eq!(count(&pool, "raw_user_turns").await, 1);
    });
}

#[test]
fn late_storage_failure_rolls_back_deletes_and_authorization_documents() {
    tauri::async_runtime::block_on(async {
        let (pool, database) = fixture().await;
        sqlx::query(
            "CREATE TRIGGER blocked_reset BEFORE UPDATE ON story_calibration_workspace
             BEGIN SELECT RAISE(ABORT,'synthetic storage failure'); END",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(clear(&database).await.is_err());
        for (table, expected) in [
            ("raw_user_turns", 4),
            ("evidence_links", 1),
            ("beta_clarification_answers", 1),
            ("history_documents", 1),
        ] {
            assert_eq!(count(&pool, table).await, expected);
        }
        let count: i64 = sqlx::query_scalar(
            "SELECT json_array_length(document,'$.authorizations') FROM self_model_revision_workspace",
        ).fetch_one(&pool).await.unwrap();
        assert_eq!(count, 1);
    });
}

#[test]
fn rejects_unclassified_storage_without_touching_records() {
    tauri::async_runtime::block_on(async {
        let (pool, database) = fixture().await;
        sqlx::query("CREATE TABLE unknown_future_model (private_data TEXT)")
            .execute(&pool)
            .await
            .unwrap();
        assert!(clear(&database).await.is_err());
        assert_eq!(count(&pool, "raw_user_turns").await, 4);
    });
}

#[test]
fn reset_revokes_pending_discovery_and_fences_old_writes_before_refresh() {
    tauri::async_runtime::block_on(async {
        let (pool, database) = fixture().await;
        let authority = Authority::default();
        let session = authority.open("main").await.unwrap();
        authority
            .update("main", &session, 1, "ALLOW", false)
            .await
            .unwrap();
        let committed = authority.begin("main", &session, 1).await.unwrap();
        authority
            .with_commit("main", &committed, async {
                sqlx::query("UPDATE candidate_review_workspace SET revision=5")
                    .execute(&pool)
                    .await
                    .unwrap();
            })
            .await
            .unwrap();
        let pending = authority.begin("main", &session, 1).await.unwrap();

        authority
            .with_model_reset("main", &session, clear(&database))
            .await
            .unwrap()
            .unwrap();

        assert!(!authority.current("main", &pending).await);
        assert_eq!(
            authority
                .with_commit("main", &pending, async {
                    panic!("revoked discovery committed")
                })
                .await,
            Err::<(), _>("DISCOVERY_REVOKED".to_owned())
        );
        for old in [Some(session.as_str()), None] {
            assert_eq!(
                authority
                    .with_source_write("main", old, async { panic!("pre-clear write ran") })
                    .await,
                Err::<(), _>("historySessionStale")
            );
        }
        let fresh = authority.open("main").await.unwrap();
        assert!(!authority.current("main", &pending).await);
        authority
            .with_source_write("main", Some(&fresh), ready(()))
            .await
            .unwrap();
        let state: (i64, i64) = sqlx::query_as(
            "SELECT revision,json_array_length(document,'$.nodes') FROM candidate_review_workspace",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(state, (6, 0));
    });
}

#[test]
fn failed_reset_leaves_session_available_but_revokes_pending_work() {
    tauri::async_runtime::block_on(async {
        let authority = Authority::default();
        let session = authority.open("main").await.unwrap();
        authority
            .update("main", &session, 1, "ALLOW", false)
            .await
            .unwrap();
        let pending = authority.begin("main", &session, 1).await.unwrap();
        assert_eq!(
            authority
                .with_model_reset("main", &session, ready(Err::<(), _>("failed")))
                .await,
            Ok(Err("failed"))
        );
        assert!(!authority.current("main", &pending).await);
        authority
            .with_source_write("main", Some(&session), ready(()))
            .await
            .unwrap();
    });
}
