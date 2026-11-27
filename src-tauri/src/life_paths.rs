//! Read-only view of the user's explicitly recorded choices and reported outcomes.
use crate::{decision_history, persistence::SharedSqlitePool};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PastDecision {
    id: String,
    description: String,
    recorded_at_ms: i64,
    reported_date: Option<String>,
    outcomes: Vec<PastOutcome>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PastOutcome {
    id: String,
    description: String,
    recorded_at_ms: i64,
    reported_date: Option<String>,
}

async fn load_history(database: &SharedSqlitePool) -> Result<Vec<PastDecision>, String> {
    let records = decision_history::load_records(database, true)
        .await
        .map_err(|_| "LIFE_PATHS_HISTORY_UNAVAILABLE".to_owned())?;
    let mut decisions: Vec<PastDecision> = Vec::new();
    for record in records
        .into_iter()
        .filter(|record| record.exploration_allowed)
    {
        let (id, parent_id, description, recorded_at_ms, reported_date) = record.into_current();
        if let Some(parent_id) = parent_id {
            if let Some(decision) = decisions
                .iter_mut()
                .find(|decision| decision.id == parent_id)
            {
                decision.outcomes.push(PastOutcome {
                    id,
                    description,
                    recorded_at_ms,
                    reported_date,
                });
            }
        } else {
            decisions.push(PastDecision {
                id,
                description,
                recorded_at_ms,
                reported_date,
                outcomes: Vec::new(),
            });
        }
    }
    Ok(decisions)
}

#[tauri::command]
pub(crate) async fn load_life_paths_history(
    database: State<'_, SharedSqlitePool>,
) -> Result<Vec<PastDecision>, String> {
    load_history(database.inner()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    #[test]
    fn life_paths_reads_only_linked_eligible_past_records() {
        tauri::async_runtime::block_on(async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect("sqlite::memory:")
                .await
                .unwrap();
            for migration in crate::migrations() {
                sqlx::raw_sql(migration.sql).execute(&pool).await.unwrap();
            }
            let database = SharedSqlitePool::from_test_pool(pool.clone());
            assert!(load_history(&database).await.unwrap().is_empty());
            sqlx::raw_sql(
                "INSERT INTO self_subjects VALUES ('me', 'Synthetic', 1);
                 INSERT INTO decisions VALUES
                    ('old', 'me', NULL, 'I took a shorter course.', 2),
                    ('new', 'me', NULL, 'I extended the lease.', 5),
                    ('restricted', 'me', NULL, 'Do not analyze this. I moved my workshop.', 6);
                 INSERT INTO outcomes VALUES
                    ('late', 'me', 'old', 'I had more time for practice.', 4),
                    ('private', 'me', 'old', '不要分析。', 3),
                    ('unattached', 'me', 'restricted', 'This is outside the selected scope.', 7);",
            )
            .execute(&pool)
            .await
            .unwrap();
            let history = load_history(&database).await.unwrap();
            assert_eq!(
                history.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(),
                ["new", "old"]
            );
            assert!(history[0].outcomes.is_empty());
            assert_eq!(history[1].recorded_at_ms, 2);
            assert_eq!(history[1].outcomes.len(), 1);
            assert_eq!(history[1].outcomes[0].id, "late");
            assert_eq!(history[1].outcomes[0].recorded_at_ms, 4);
            let decisions = sqlx::query_scalar::<_, i64>("SELECT count(*) FROM decisions")
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(decisions, 3);
            sqlx::query("INSERT INTO self_subjects VALUES ('another', 'Synthetic', 1)")
                .execute(&pool)
                .await
                .unwrap();
            assert!(load_history(&database).await.unwrap().is_empty());
        });
    }
}
