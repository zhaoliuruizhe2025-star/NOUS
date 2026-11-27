use super::*;
use sqlx::sqlite::SqlitePoolOptions;

#[test]
fn record_recall_searches_live_sources_and_retained_report_versions_without_writes() {
    tauri::async_runtime::block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1)
            .connect("sqlite::memory:").await.unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        let db = SharedSqlitePool::from_test_pool(pool);
        sqlx::raw_sql("
            INSERT INTO self_subjects VALUES ('self','Self',1);
            INSERT INTO raw_user_turns VALUES
                ('raw','self','At the old bridge,  I stopped. 桥边散步',10),
                ('raw2','self','OLD BRIDGE after lunch',11),
                ('withdrawn','self','old bridge quarantined',12),
                ('stale-reading','self','桥边散步 after lunch',13),
                ('correction','self','independent correction text',14),
                ('calibration','self','old bridge calibration',15);
            INSERT INTO story_calibration_versions
                VALUES ('story:decision:1','decision','calibration',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',15);
            INSERT INTO history_corrections VALUES
                ('withdrawn','correction','SOURCE'), ('stale-reading','correction','INTERPRETATION');
            INSERT INTO history_documents(source_id,body,excluded) VALUES ('withdrawn','',1);
            INSERT INTO situations(id,subject_id,description,created_at_ms)
                VALUES ('s','self','old bridge in rain',16);
            INSERT INTO observations(id,subject_id,situation_id,content,created_at_ms)
                VALUES ('o','self','s','old bridge was quiet',17);
            INSERT INTO thoughts(id,subject_id,situation_id,content,created_at_ms)
                VALUES ('t','self','s','old bridge sounded better',18);
            INSERT INTO decisions(id,subject_id,description,created_at_ms)
                VALUES ('decision','self','old bridge route',20), ('legacy','self','old bridge legacy',22);
            INSERT INTO outcomes(id,subject_id,decision_id,description,created_at_ms)
                VALUES ('outcome','self','decision','old bridge reached',21);
            INSERT INTO decision_outcome_revisions VALUES
                ('decision',NULL,0,NULL,'2020-02-02',NULL,20),
                ('decision',NULL,1,'new river route',NULL,NULL,30),
                ('legacy',NULL,1,'new river legacy',NULL,NULL,31);
        ").execute(db.pool()).await.unwrap();
        let changes = || sqlx::query_scalar::<_, i64>("SELECT total_changes()").fetch_one(db.pool());
        let before = changes().await.unwrap();
        let result = search(&db, "  old bridge  ").await.unwrap();
        assert!(!result.has_more);
        assert_eq!(result.hits.iter().map(|hit| hit.id.as_str()).collect::<Vec<_>>(),
            ["legacy", "outcome", "decision", "t", "o", "s", "raw2", "raw"]);
        assert_eq!(result.hits[0].status, "historical");
        assert_eq!(result.hits[2].status, "historical");
        assert_eq!(result.hits[2].reported_date.as_deref(), Some("2020-02-02"));
        assert_eq!(result.hits.last().unwrap().excerpt, "At the old bridge,  I stopped. 桥边散步");
        assert_eq!(search(&db, "桥边散步").await.unwrap().hits.len(), 2);
        assert!(search(&db, "not recorded").await.unwrap().hits.is_empty());
        assert!(search(&db, " ").await.unwrap().hits.is_empty());
        assert_eq!(search(&db, "new RIVER").await.unwrap().hits[0].status, "corrected");
        assert!(read_raw(&db, "calibration").await.unwrap().is_none());
        assert!(read_raw(&db, "withdrawn").await.unwrap().is_none());
        assert_eq!(read_raw(&db, "raw").await.unwrap().unwrap().text,
            "At the old bridge,  I stopped. 桥边散步");
        assert_eq!(changes().await.unwrap(), before);

        sqlx::raw_sql("DELETE FROM raw_user_turns WHERE id='raw';
            DELETE FROM outcomes WHERE id='outcome';").execute(db.pool()).await.unwrap();
        assert!(!search(&db, "old bridge").await.unwrap().hits.iter()
            .any(|hit| hit.id == "raw" || hit.id == "outcome"));
        assert!(read_raw(&db, "raw").await.unwrap().is_none());
    });
}

#[test]
fn record_recall_bounds_excerpts_and_returns_a_stable_limit() {
    tauri::async_runtime::block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1)
            .connect("sqlite::memory:").await.unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        let db = SharedSqlitePool::from_test_pool(pool);
        sqlx::raw_sql("
            INSERT INTO self_subjects VALUES ('self','Self',1);
            WITH RECURSIVE numbers(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM numbers WHERE n<52)
            INSERT INTO raw_user_turns
            SELECT printf('id-%02d',n),'self',
                printf('%s桥边%%号%s',hex(zeroblob(40)),hex(zeroblob(40))),n FROM numbers
        ").execute(db.pool()).await.unwrap();

        let result = search(&db, "桥边%号").await.unwrap();
        assert!(result.has_more);
        assert_eq!(result.hits.len(), PAGE_SIZE);
        assert_eq!(result.hits[0].id, "id-52");
        assert_eq!(result.hits[49].id, "id-03");
        let first = &result.hits[0];
        assert!(first.omitted_before && first.omitted_after);
        assert_eq!(first.excerpt.chars().count(), 94);
        assert!(first.excerpt.contains("桥边%号"));
    });
}

#[test]
fn record_recall_related_uses_only_live_original_words_and_preserves_versions() {
    tauri::async_runtime::block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1)
            .connect("sqlite::memory:").await.unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        let db = SharedSqlitePool::from_test_pool(pool);
        sqlx::raw_sql("
            INSERT INTO self_subjects VALUES ('self','Self',1);
            INSERT INTO raw_user_turns VALUES
                ('en','self','  I went running.\nThat felt useful. ',10),
                ('zh','self','我最近睡觉时间晚。',11),
                ('unrelated','self','I painted a spoon.',12),
                ('substring','self','The network cable is short.',13),
                ('technical','self','I am running the database migration.',19),
                ('exact','self','exercise',14),
                ('protected','self','Only for storage. Do not analyze. I went running.',15),
                ('withdrawn','self','I went running outside.',16),
                ('calibration','self','I went running before school.',17),
                ('correction','self','I changed my account of the weekend.',18);
            INSERT INTO story_calibration_versions VALUES
                ('story:decision:1','decision','calibration',1,NULL,'CURRENT','USER_VOLUNTEERED_ONBOARDING_CONTEXT',17);
            INSERT INTO history_corrections VALUES ('withdrawn','correction','SOURCE');
            INSERT INTO history_semantics(source_id,wire,provider_identity,state) VALUES
                ('unrelated','{}','{}','CURRENT'), ('en','{}','{}','STALE');
            INSERT INTO history_features VALUES ('unrelated','TOPIC','exercise');
            INSERT INTO decisions VALUES
                ('report','self',NULL,'I enrolled in the course.',20),
                ('stopped','self',NULL,'I went running and remembered the hill.',19);
            INSERT INTO outcomes VALUES ('meaning','self','report','It helped to go running.',25);
            INSERT INTO decision_outcome_revisions VALUES
                ('report',NULL,0,NULL,'2024-01-02',NULL,20),
                ('report',NULL,1,'I decided to take the exam.',NULL,NULL,30),
                ('stopped',NULL,1,'Do not analyze this record.',NULL,NULL,31),
                (NULL,'meaning',0,NULL,NULL,'Just record this. Do not analyze.',25);
        ").execute(db.pool()).await.unwrap();

        let changes = || sqlx::query_scalar::<_, i64>("SELECT total_changes()").fetch_one(db.pool());
        let before = changes().await.unwrap();

        let english = search_related(&db, "exercise").await.unwrap();
        assert_eq!(english.hits.len(), 1);
        assert_eq!(english.hits[0].id, "en");
        assert_eq!(english.hits[0].excerpt, "  I went running.\nThat felt useful. ");
        assert_eq!(read_raw(&db, "en").await.unwrap().unwrap().text, english.hits[0].excerpt);
        assert_eq!(search(&db, "exercise").await.unwrap().hits[0].id, "exact");
        let chinese = search_related(&db, "睡眠").await.unwrap();
        assert_eq!(chinese.hits[0].id, "zh");
        assert_eq!(chinese.hits[0].excerpt, "我最近睡觉时间晚。");
        assert!(search(&db, "睡眠").await.unwrap().hits.is_empty());
        assert!(search_related(&db, "career").await.unwrap().hits.is_empty());
        assert!(search_related(&db, "spoon").await.unwrap().hits.is_empty());
        assert!(search_related(&db, "I am running the migration").await.unwrap().hits.is_empty());
        assert_eq!(search(&db, "remembered the hill").await.unwrap().hits[0].status, "historical");
        assert_eq!(search(&db, "It helped to go running").await.unwrap().hits[0].kind, "outcome");

        let reports = search_related(&db, "school").await.unwrap();
        assert_eq!(reports.hits.len(), 2);
        assert_eq!((reports.hits[0].kind.as_str(), reports.hits[0].revision, reports.hits[0].status.as_str()),
                   ("decision", 1, "corrected"));
        assert_eq!((reports.hits[1].revision, reports.hits[1].status.as_str(), reports.hits[1].reported_date.as_deref()),
                   (0, "historical", Some("2024-01-02")));
        assert_eq!(changes().await.unwrap(), before);

        sqlx::query("DELETE FROM raw_user_turns WHERE id = 'en'").execute(db.pool()).await.unwrap();
        assert!(search_related(&db, "exercise").await.unwrap().hits.is_empty());
    });
}

#[test]
fn record_recall_related_bounds_the_result_window_and_preserves_unicode_excerpts() {
    tauri::async_runtime::block_on(async {
        let pool = SqlitePoolOptions::new().max_connections(1)
            .connect("sqlite::memory:").await.unwrap();
        for migration in crate::migrations() {
            sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
        }
        let db = SharedSqlitePool::from_test_pool(pool);
        sqlx::raw_sql("
            INSERT INTO self_subjects VALUES ('self','Self',1);
            WITH RECURSIVE rows(n) AS (VALUES(1) UNION ALL SELECT n+1 FROM rows WHERE n<13)
            INSERT INTO raw_user_turns
            SELECT printf('related-%02d',n),'self',
                printf('%s运动%s',hex(zeroblob(40)),hex(zeroblob(40))),n FROM rows
        ").execute(db.pool()).await.unwrap();
        let results = search_related(&db, "跑步").await.unwrap();
        assert_eq!(results.hits.len(), RELATED_PAGE_SIZE);
        assert!(results.has_more);
        assert_eq!(results.hits[0].id, "related-13");
        assert_eq!(results.hits[11].id, "related-02");
        let hit = &results.hits[0];
        assert!(hit.omitted_before && hit.omitted_after);
        assert_eq!(hit.excerpt, format!("{}运动{}", "0".repeat(36), "0".repeat(54)));
    });
}
