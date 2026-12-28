#[derive(serde::Serialize)]
pub struct DashboardOut
{
    pub phase_count: i64,
    pub active_phase_count: i64,
    pub exercise_count: i64,
    pub template_count: i64,
    pub plan_count: i64,
    pub current_phase: Option<DashboardPhase>,
    pub week: Vec<DashboardWeekDay>,
}

#[derive(serde::Serialize, sqlx::FromRow)]
pub struct DashboardWeekDay
{
    pub date: String,
    pub completed: i64,
    pub drafts: i64,
}

#[derive(serde::Serialize)]
pub struct DashboardPhase
{
    pub id: i64,
    pub name: String,
    pub days: i64,
}

pub async fn dashboard(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
) -> Result<axum::Json<DashboardOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    let (phase_count, active_phase_count) = sqlx::query_as::<_, (i64, i64)>(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE archived = 0) FROM phases WHERE user_id = ?",
    )
    .bind(user.id)
    .fetch_one(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;
    let exercise_count =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM exercises WHERE user_id = ?")
            .bind(user.id)
            .fetch_one(&pool)
            .await
            .map_err(crate::api::rest::ApiError::Database)?;
    let template_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM templates t INNER JOIN phases p ON t.phase_id = p.id
         WHERE p.user_id = ?",
    )
    .bind(user.id)
    .fetch_one(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;
    let plan_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM plans pl INNER JOIN phases p ON pl.phase_id = p.id
         WHERE p.user_id = ?",
    )
    .bind(user.id)
    .fetch_one(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;
    let current = sqlx::query_as::<_, crate::models::Phase>(
        "SELECT * FROM phases WHERE user_id = ? AND archived = 0
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(user.id)
    .fetch_optional(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;
    let week = sqlx::query_as::<_, DashboardWeekDay>(
        "WITH offsets(n) AS (
             VALUES (6), (5), (4), (3), (2), (1), (0)
         ),
         days(day) AS (
             SELECT date('now','localtime', '-' || n || ' days') FROM offsets
         ),
         activity AS (
             SELECT r.record_date, COUNT(*) FILTER (WHERE r.completed = 1) AS completed,
                    COUNT(*) FILTER (WHERE r.completed = 0) AS drafts
             FROM records r
             INNER JOIN exercises e ON e.id = r.exercise_id AND e.user_id = ?
             INNER JOIN phases p ON p.id = r.phase_id AND p.user_id = ?
             WHERE r.record_date BETWEEN date('now','localtime','-6 days') AND date('now','localtime')
             GROUP BY r.record_date
         )
         SELECT days.day AS date, COALESCE(activity.completed, 0) AS completed,
                COALESCE(activity.drafts, 0) AS drafts
         FROM days LEFT JOIN activity ON activity.record_date = days.day
         ORDER BY days.day",
    )
    .bind(user.id)
    .bind(user.id)
    .fetch_all(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;
    let current_phase = match current
    {
        Some(phase) =>
        {
            let days = match phase.start_date.as_deref()
            {
                Some(start) => sqlx::query_scalar::<_, i64>(
                    "SELECT CAST(julianday('now','localtime') - julianday(?) AS INTEGER)",
                )
                .bind(start)
                .fetch_one(&pool)
                .await
                .map_err(crate::api::rest::ApiError::Database)?,
                None => 0,
            };
            Some(DashboardPhase {
                id: phase.id,
                name: phase.name,
                days,
            })
        },
        None => None,
    };
    Ok(axum::Json(DashboardOut {
        phase_count,
        active_phase_count,
        exercise_count,
        template_count,
        plan_count,
        current_phase,
        week,
    }))
}

#[cfg(test)]
mod tests
{
    #[tokio::test]
    async fn week_counts_completed_records_by_local_day_and_scope()
    {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO users (id, username, password_hash) VALUES (1, 'owner', ''), (2, 'other', '');
             INSERT INTO phases (id, user_id, name, archived) VALUES (1, 1, 'active', 0), (2, 1, 'archived', 1), (3, 2, 'other', 0);
             INSERT INTO exercises (id, user_id, name) VALUES (1, 1, 'owner'), (2, 2, 'other');
             INSERT INTO records (id, phase_id, exercise_id, record_date, weight, sets, reps, completed) VALUES
                (1, 1, 1, date('now','localtime','-6 days'), 1, 1, 1, 1),
                (2, 2, 1, date('now','localtime','-3 days'), 1, 1, 1, 1),
                (3, 2, 1, date('now','localtime','-3 days'), 1, 1, 1, 1),
                (4, 1, 1, date('now','localtime'), 1, 1, 1, 1),
                (5, 1, 1, date('now','localtime','-2 days'), 1, 1, 1, 0),
                (6, 1, 1, date('now','localtime','-7 days'), 1, 1, 1, 1),
                (7, 1, 1, date('now','localtime','+1 days'), 1, 1, 1, 1),
                (8, 1, 2, date('now','localtime'), 1, 1, 1, 1),
                (9, 3, 1, date('now','localtime'), 1, 1, 1, 1),
                (10, 3, 2, date('now','localtime','-5 days'), 1, 1, 1, 1),
                (11, 3, 2, date('now','localtime','-1 day'), 1, 1, 1, 0),
                (12, 1, 1, date('now','localtime'), 1, 1, 1, 0);",
        )
        .execute(&pool)
        .await
        .unwrap();
        let expected_dates = sqlx::query_scalar::<_, String>(
            "SELECT date('now','localtime', '-' || n || ' days')
             FROM (SELECT 6 n UNION ALL SELECT 5 UNION ALL SELECT 4 UNION ALL SELECT 3
                   UNION ALL SELECT 2 UNION ALL SELECT 1 UNION ALL SELECT 0)
             ORDER BY n DESC",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let user = sqlx::query_as::<_, crate::models::User>("SELECT * FROM users WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        let response = super::dashboard(
            axum::extract::State(crate::AppState {
                pool: std::sync::Arc::new(tokio::sync::RwLock::new(pool)),
                config: crate::config::AppConfig::from_env(),
            }),
            crate::api::rest::auth::ApiAuthUser(user),
        )
        .await
        .unwrap();
        let out = response.0;
        assert_eq!(out.week.len(), 7);
        let counts = [1_i64, 0, 0, 2, 0, 0, 1];
        let drafts = [0, 0, 0, 0, 1, 0, 1];
        for (index, (day, expected_date)) in out.week.iter().zip(&expected_dates).enumerate()
        {
            assert_eq!(&day.date, expected_date);
            assert_eq!(day.completed, counts[index]);
            assert_eq!(day.drafts, drafts[index]);
        }
        let week = serde_json::to_value(&out.week).unwrap();
        assert_eq!(
            week[0],
            serde_json::json!({"date": expected_dates[0], "completed": 1, "drafts": 0})
        );
        assert_eq!(
            week[1],
            serde_json::json!({"date": expected_dates[1], "completed": 0, "drafts": 0})
        );
    }
}
