use tower::Service;

async fn request(
    app: &mut axum::Router,
    method: &str,
    path: &str,
    body: serde_json::Value,
    expected: u16,
) -> serde_json::Value
{
    request_with_cookie(app, method, path, body, expected, "session=sample").await
}

async fn request_with_cookie(
    app: &mut axum::Router,
    method: &str,
    path: &str,
    body: serde_json::Value,
    expected: u16,
    cookie: &str,
) -> serde_json::Value
{
    let req = axum::http::Request::builder()
        .method(method)
        .uri(path)
        .header(axum::http::header::COOKIE, cookie)
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let response = app.call(req).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .unwrap();
    assert_eq!(status.as_u16(), expected, "{method} {path}: {bytes:?}");
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn dashboard_today_and_history_scope_dates_and_completed_references()
{
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO users (id, username, password_hash) VALUES (1, 'first', ''), (2, 'other', '');
         INSERT INTO sessions (user_id, token, expires_at) VALUES (1, 'sample', datetime('now', '+1 day'));
         INSERT INTO phases (id, user_id, name, archived) VALUES (1, 1, 'A', 0), (2, 1, 'B', 1), (3, 2, 'C', 0);
         INSERT INTO exercises (id, user_id, name, body_part, sort_order) VALUES (1, 1, 'press', 'chest', 5), (2, 1, 'row', 'back', 1), (3, 2, 'other', 'back', 1);
         INSERT INTO plans (id, phase_id, date) VALUES (1, 1, date('now','localtime'));
         INSERT INTO plan_items (id, plan_id, exercise_id, plan_bar_weight) VALUES (1, 1, 1, 10), (2, 1, 2, NULL);
         INSERT INTO templates (id, phase_id, name) VALUES (1, 1, 'A'), (2, 2, 'B'), (3, 3, 'C');
         INSERT INTO template_items (id, template_id, exercise_id) VALUES (1, 1, 1), (2, 1, 2), (3, 2, 1), (4, 3, 3);
         UPDATE template_items SET plan_sets = 4, plan_reps = 9 WHERE id = 1;
         INSERT INTO records (id, plan_item_id, exercise_id, record_date, weight, sets, reps, phase_id, completed) VALUES
            (1, NULL, 1, '2011-01-02', 50, 3, 6, 2, 1),
            (2, NULL, 1, date('now','localtime','-180 days'), 55, 3, 6, 2, 1),
            (3, NULL, 1, date('now','localtime','-180 days'), 60, 3, 6, 2, 1),
            (4, NULL, 1, date('now','localtime','-1 day'), 65, 4, 4, 1, 0),
            (5, 1, 1, date('now','localtime'), 70, 5, 2, 1, 0),
            (6, NULL, 3, '2012-01-02', 50, 3, 6, 3, 1);",
    ).execute(&pool).await.unwrap();
    let mut app = super::router().with_state(crate::AppState {
        pool: std::sync::Arc::new(tokio::sync::RwLock::new(pool)),
        config: crate::config::AppConfig::from_env(),
    });
    let dashboard = request(
        &mut app,
        "GET",
        "/api/v1/dashboard",
        serde_json::Value::Null,
        200,
    )
    .await;
    assert_eq!(dashboard["current_phase"]["id"], 1);
    assert_eq!(dashboard["active_phase_count"], 1);
    assert_eq!(dashboard["phase_count"], 2);
    let today = request(
        &mut app,
        "GET",
        "/api/v1/today",
        serde_json::Value::Null,
        200,
    )
    .await;
    let press = &today["plan"]["items"][0];
    assert_eq!(press["last_record"]["id"], 5);
    assert_eq!(press["previous_completed"]["id"], 3);
    assert!(today["plan"]["items"][1]["previous_completed"].is_null());
    let stats = request(
        &mut app,
        "GET",
        "/api/v1/exercises/1/stats",
        serde_json::Value::Null,
        200,
    )
    .await;
    assert_eq!(stats["records"][0]["recent"], false);
    assert_eq!(stats["records"][1]["recent"], true);
    assert_eq!(stats["records"][1]["bar_weight"], 20.0);
    assert_eq!(stats["records"][4]["bar_weight"], 10.0);
    let history = request(
        &mut app,
        "GET",
        "/api/v1/history?year=2011&month=01",
        serde_json::Value::Null,
        200,
    )
    .await;
    let years = history["training_years"].as_array().unwrap();
    assert!(years.contains(&serde_json::json!(2011)));
    assert!(!years.contains(&serde_json::json!(2012)));
    assert_eq!(history["train_days"], serde_json::json!(["2011-01-02"]));
    request(
        &mut app,
        "POST",
        "/api/v1/phases/1/plans",
        serde_json::json!({
            "date": today["date"], "items": [{"exercise_id":1}]
        }),
        400,
    )
    .await;
    for (path, status) in [
        ("/api/v1/templates/1/items/3/move?dir=down", 404),
        ("/api/v1/templates/2/items/3/move?dir=up", 403),
        ("/api/v1/templates/3/items/4/move?dir=down", 404),
        ("/api/v1/templates/1/items/1/move?dir=invalid", 400),
    ]
    {
        request(&mut app, "POST", path, serde_json::Value::Null, status).await;
    }
    for path in [
        "/api/v1/templates/1/items/1/move?dir=down",
        "/api/v1/plans/1/items/2/move?dir=up",
    ]
    {
        let response = request(&mut app, "POST", path, serde_json::Value::Null, 200).await;
        assert_eq!(response["items"][0]["exercise_id"], 2);
        assert_eq!(response["items"][1]["exercise_id"], 1);
    }
    let template = request(
        &mut app,
        "PATCH",
        "/api/v1/templates/1",
        serde_json::json!({"name": "renamed", "items": [{"exercise_id": 2}, {"exercise_id": 1}]}),
        200,
    )
    .await;
    assert_eq!(template["items"][1]["plan_sets"], 4);
    assert_eq!(template["items"][1]["plan_reps"], 9);
    assert!(template["items"][0]["plan_sets"].is_null());
}

#[tokio::test]
async fn record_writes_scope_to_local_today_and_isolate_users()
{
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO users (id, username, password_hash) VALUES (1, 'first', ''), (2, 'other', '');
         INSERT INTO sessions (user_id, token, expires_at) VALUES
            (1, 'sample', datetime('now', '+1 day')),
            (2, 'other_token', datetime('now', '+1 day'));
         INSERT INTO phases (id, user_id, name, archived) VALUES (1, 1, 'A', 0), (2, 2, 'B', 0);
         INSERT INTO exercises (id, user_id, name, body_part, sort_order) VALUES
            (1, 1, 'press', 'chest', 1),
            (2, 2, 'row', 'back', 1);
         INSERT INTO plans (id, phase_id, date) VALUES (1, 1, date('now','localtime'));
         INSERT INTO plan_items (id, plan_id, exercise_id) VALUES (1, 1, 1);
         INSERT INTO records (id, plan_item_id, exercise_id, record_date, weight, sets, reps, phase_id, completed)
            VALUES (1, 1, 1, date('now','localtime','-1 day'), 40, 3, 8, 1, 1);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let yesterday: String = sqlx::query_scalar("SELECT date('now','localtime','-1 day')")
        .fetch_one(&pool)
        .await
        .unwrap();
    let mut app = super::router().with_state(crate::AppState {
        pool: std::sync::Arc::new(tokio::sync::RwLock::new(pool.clone())),
        config: crate::config::AppConfig::from_env(),
    });

    let today = request(
        &mut app,
        "GET",
        "/api/v1/today",
        serde_json::Value::Null,
        200,
    )
    .await;
    let item = &today["plan"]["items"][0];
    assert!(item["last_record"].is_null());
    assert_eq!(item["previous_completed"]["id"], 1);

    let draft = request(
        &mut app,
        "POST",
        "/api/v1/plans/1/items/1/records",
        serde_json::json!({
            "weight": 60.0,
            "sets": 4,
            "reps": 8,
            "rest": 90,
            "feeling": "draft",
            "strategy": "keep",
            "key_points": "",
            "completed": false
        }),
        200,
    )
    .await;
    let today_id = draft["id"].as_i64().unwrap();
    assert_ne!(today_id, 1);
    assert_eq!(draft["record_date"], today["date"]);
    assert_eq!(draft["weight"], 60.0);

    let historical: (f64, String, bool) =
        sqlx::query_as("SELECT weight, record_date, completed FROM records WHERE id = 1")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(historical.0, 40.0);
    assert_eq!(historical.1, yesterday);
    assert!(historical.2);
    assert_eq!(
        crate::db::today_record(&pool, 1, 1, Some(yesterday.as_str()))
            .await
            .unwrap()
            .map(|record| record.id),
        Some(1)
    );
    let local_today = crate::db::today_record(&pool, 1, 1, None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(local_today.id, today_id);
    assert!(!local_today.completed);
    assert!(
        crate::db::today_record(&pool, 2, 1, None)
            .await
            .unwrap()
            .is_none()
    );

    let completed = request(
        &mut app,
        "POST",
        "/api/v1/plans/1/items/1/records",
        serde_json::json!({
            "weight": 62.5,
            "sets": 4,
            "reps": 8,
            "rest": 90,
            "feeling": "done",
            "strategy": "add",
            "completed": true
        }),
        200,
    )
    .await;
    assert_eq!(completed["id"], today_id);
    assert_eq!(completed["completed"], true);

    let edited = request(
        &mut app,
        "POST",
        "/api/v1/plans/1/items/1/records",
        serde_json::json!({
            "weight": 61.0,
            "sets": 4,
            "reps": 8,
            "rest": 90,
            "feeling": "edited",
            "strategy": "keep",
            "completed": false
        }),
        200,
    )
    .await;
    assert_eq!(edited["id"], today_id);
    assert_eq!(edited["weight"], 61.0);
    assert_eq!(edited["completed"], false);

    let count_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM records WHERE plan_item_id = 1 AND record_date = date('now','localtime')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count_today, 1);
    let count_all: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM records WHERE plan_item_id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count_all, 2);

    let today = request(
        &mut app,
        "GET",
        "/api/v1/today",
        serde_json::Value::Null,
        200,
    )
    .await;
    let item = &today["plan"]["items"][0];
    assert_eq!(item["last_record"]["id"], today_id);
    assert_eq!(item["last_record"]["weight"], 61.0);
    assert_eq!(item["last_record"]["completed"], false);
    assert_eq!(item["previous_completed"]["id"], 1);

    let other_today = request_with_cookie(
        &mut app,
        "GET",
        "/api/v1/today",
        serde_json::Value::Null,
        200,
        "session=other_token",
    )
    .await;
    assert!(other_today["plan"].is_null());
    let records_path = format!("/api/v1/records?date={}", today["date"].as_str().unwrap());
    let other_records = request_with_cookie(
        &mut app,
        "GET",
        &records_path,
        serde_json::Value::Null,
        200,
        "session=other_token",
    )
    .await;
    assert!(other_records.as_array().unwrap().is_empty());
    request_with_cookie(
        &mut app,
        "POST",
        "/api/v1/plans/1/items/1/records",
        serde_json::json!({"weight": 70.0, "sets": 3, "reps": 5}),
        404,
        "session=other_token",
    )
    .await;
    let weight: f64 = sqlx::query_scalar("SELECT weight FROM records WHERE id = ?")
        .bind(today_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(weight, 61.0);

    for delta in ["-1 day", "+1 day"]
    {
        sqlx::query("UPDATE plans SET date = date('now','localtime', ?) WHERE id = 1")
            .bind(delta)
            .execute(&pool)
            .await
            .unwrap();
        request(
            &mut app,
            "POST",
            "/api/v1/plans/1/items/1/records",
            serde_json::json!({
                "weight": 99.0, "sets": 9, "reps": 7, "completed": true,
                "key_points": "stale", "sync_defaults": true
            }),
            409,
        )
        .await;
    }
    let unchanged: (i64, f64, f64, bool) = sqlx::query_as(
        "SELECT COUNT(*), MIN(r.weight), MAX(r.weight), e.key_points != 'stale'
         FROM records r JOIN exercises e ON e.id = r.exercise_id
         WHERE e.user_id = 1 AND r.plan_item_id = 1 GROUP BY e.id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(unchanged, (2, 40.0, 61.0, true));

    let historical = request(
        &mut app,
        "PATCH",
        "/api/v1/records/1",
        serde_json::json!({"weight": 42.5}),
        200,
    )
    .await;
    assert_eq!(historical["record_date"], yesterday);
    assert_eq!(historical["weight"], 42.5);
}
