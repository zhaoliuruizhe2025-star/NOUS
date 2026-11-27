use super::*;
use sqlx::sqlite::SqlitePoolOptions;

fn wording(description: &str, reported_date: Option<&str>, user_meaning: Option<&str>) -> Wording {
    Wording {
        description: description.into(),
        reported_date: reported_date.map(str::to_owned),
        user_meaning: user_meaning.map(str::to_owned),
    }
}

fn decision(id: &str, wording: Wording) -> Change {
    Change::Decision {
        id: DecisionId::new(id).unwrap(),
        wording,
    }
}

fn outcome(id: &str, parent: &str, wording: Wording) -> Change {
    Change::Outcome {
        id: OutcomeId::new(id).unwrap(),
        decision_id: DecisionId::new(parent).unwrap(),
        wording,
    }
}

fn correct(kind: Kind, id: &str, expected_revision: i64, wording: Wording) -> Change {
    Change::Correct {
        kind,
        id: id.into(),
        expected_revision,
        wording,
    }
}

fn delete(kind: Kind, id: &str, expected_revision: i64) -> Change {
    Change::Delete {
        kind,
        id: id.into(),
        expected_revision,
    }
}

async fn database() -> SharedSqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    for migration in crate::migrations() {
        sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
    }
    SharedSqlitePool::from_test_pool(pool)
}

#[test]
fn actual_reports_and_later_corrections_keep_originals_and_independent_outcomes() {
    tauri::async_runtime::block_on(async {
        let db = database().await;
        assert!(load_records(&db, false).await.unwrap().is_empty());
        assert_eq!(
            change(
                &db,
                outcome("early", "absent", wording("Opened the ledger.", None, None)),
                1
            )
            .await,
            Err(UNAVAILABLE)
        );
        assert_eq!(
            change(
                &db,
                decision(
                    "invalid",
                    wording("I renewed the lease.", Some("2024-02-30"), None)
                ),
                2
            )
            .await,
            Err(INVALID)
        );
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM self_subjects")
                .fetch_one(db.pool())
                .await
                .unwrap(),
            0
        );

        let original = "  I extended the workshop lease.\n";
        change(
            &db,
            decision(
                "studio",
                wording(
                    original,
                    Some("2024-01-10"),
                    Some("It mattered to have room for tools."),
                ),
            ),
            100,
        )
        .await
        .unwrap();
        change(
            &db,
            decision("course", wording("I enrolled in a course.", None, None)),
            101,
        )
        .await
        .unwrap();
        let before = load_records(&db, false).await.unwrap();
        assert_eq!(before.len(), 2);
        assert!(before.iter().all(|record| record.decision_id.is_none()));
        change(
            &db,
            outcome(
                "time",
                "studio",
                wording("I spent a week moving tools.", Some("2024-02-03"), None),
            ),
            200,
        )
        .await
        .unwrap();
        change(
            &db,
            outcome(
                "cost",
                "studio",
                wording("I paid a larger deposit.", Some("2024-01-20"), None),
            ),
            300,
        )
        .await
        .unwrap();
        let corrected = wording("I renewed the workshop lease.", Some("2024-01-11"), None);
        change(
            &db,
            correct(Kind::Decision, "studio", 0, corrected.clone()),
            400,
        )
        .await
        .unwrap();
        assert_eq!(
            change(
                &db,
                correct(Kind::Decision, "studio", 0, corrected.clone()),
                401
            )
            .await,
            Err(CHANGED)
        );
        change(
            &db,
            correct(
                Kind::Outcome,
                "time",
                0,
                wording(
                    "The move took two days.",
                    None,
                    Some("I had overestimated the time."),
                ),
            ),
            500,
        )
        .await
        .unwrap();
        let rows = load_records(&db, false).await.unwrap();
        let studio = rows.iter().find(|row| row.id == "studio").unwrap();
        assert_eq!(studio.versions[0].wording.description, original);
        assert_eq!(studio.versions[0].recorded_at_ms, 100);
        assert_eq!(
            studio.versions[0].wording.reported_date.as_deref(),
            Some("2024-01-10")
        );
        assert_eq!(studio.versions[1].wording, corrected);
        assert_eq!(studio.versions[1].recorded_at_ms, 400);
        let time = rows.iter().find(|row| row.id == "time").unwrap();
        assert_eq!(time.decision_id.as_deref(), Some("studio"));
        assert_eq!(time.versions[0].recorded_at_ms, 200);
        assert_eq!(
            time.versions[1].wording.user_meaning.as_deref(),
            Some("I had overestimated the time.")
        );
        assert_eq!(
            rows.iter()
                .filter(|row| row.decision_id.as_deref() == Some("studio"))
                .count(),
            2
        );
        assert_eq!(
            rows.iter()
                .find(|row| row.id == "cost")
                .unwrap()
                .versions
                .len(),
            1
        );
        assert_eq!(
            rows.iter()
                .find(|row| row.id == "course")
                .unwrap()
                .versions
                .len(),
            1
        );
        let snapshot = SqliteSelfModelRepository::new(db.clone())
            .load_portable_user_data_snapshot()
            .await
            .unwrap();
        assert_eq!(snapshot.decision_outcome_revisions.unwrap().len(), 6);
        assert!(snapshot.evidence_links.is_empty() && snapshot.raw_user_turns.is_empty());
        assert!(snapshot.beliefs.is_empty() && snapshot.values.is_empty());
        assert_eq!(
            change(&db, delete(Kind::Decision, "studio", 1), 600).await,
            Err(DEPENDENCIES)
        );
        change(&db, delete(Kind::Outcome, "time", 1), 601)
            .await
            .unwrap();
        let mut connection = db.acquire_verified_connection().await.unwrap();
        assert!(export(connection.connection())
            .await
            .unwrap()
            .iter()
            .all(|row| row.outcome_id.as_deref() != Some("time")));
        drop(connection);
        assert_eq!(load_records(&db, false).await.unwrap().len(), 3);
        crate::local_reset::clear(&db).await.unwrap();
        assert!(load_records(&db, false).await.unwrap().is_empty());
    });
}

#[test]
fn legacy_record_gets_no_inferred_date_and_withdrawn_original_stays_out_of_life_paths() {
    tauri::async_runtime::block_on(async {
        let db = database().await;
        sqlx::raw_sql(
            "INSERT INTO self_subjects VALUES ('self', 'Synthetic', 1);
            INSERT INTO decisions VALUES ('legacy','self',NULL,'请不要分析。我选了短课。',10);
            INSERT INTO outcomes VALUES ('legacy-outcome','self','legacy','我完成了课程。',11);",
        )
        .execute(db.pool())
        .await
        .unwrap();
        let rows = load_records(&db, false).await.unwrap();
        assert_eq!(rows[0].versions[0].recorded_at_ms, 10);
        assert_eq!(rows[0].versions[0].wording.reported_date, None);
        change(
            &db,
            correct(
                Kind::Decision,
                "legacy",
                0,
                wording("我报名了短课。", None, None),
            ),
            20,
        )
        .await
        .unwrap();
        let rows = load_records(&db, true).await.unwrap();
        assert!(!rows[0].exploration_allowed);
        assert_eq!(
            rows.into_iter().next().unwrap().into_current().2,
            "我报名了短课。"
        );
    });
}

#[test]
fn whole_report_eligibility_retains_originals_and_checks_old_outcome_meanings() {
    tauri::async_runtime::block_on(async {
        let db = database().await;
        change(
            &db,
            decision("lease", wording("I renewed the lease.", None, None)),
            10,
        )
        .await
        .unwrap();
        change(
            &db,
            outcome(
                "keys",
                "lease",
                wording("后来拿到了钥匙。", None, Some("这段先不要分析。")),
            ),
            20,
        )
        .await
        .unwrap();
        change(
            &db,
            correct(
                Kind::Outcome,
                "keys",
                0,
                wording("后来收到了备用钥匙。", None, None),
            ),
            30,
        )
        .await
        .unwrap();

        let rows = load_records(&db, false).await.unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows[0].exploration_allowed);
        assert!(!rows[1].exploration_allowed);
        assert_eq!(rows[1].decision_id.as_deref(), Some("lease"));
        assert_eq!(
            rows[1].versions[0].wording.user_meaning.as_deref(),
            Some("这段先不要分析。")
        );
        assert_eq!(
            rows[1].versions[1].wording.description,
            "后来收到了备用钥匙。"
        );
        assert_eq!(
            serde_json::to_value(&rows[1]).unwrap()["explorationAllowed"],
            false
        );
    });
}
