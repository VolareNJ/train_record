use sqlx::Row;

struct Point
{
    date: String,
    values: [f64; 3],
}

pub(crate) struct Trend(Vec<Point>);

pub(super) fn values(weight: f64, reps: i64) -> [f64; 3]
{
    let one = crate::calc::epley_1rm(weight, reps);
    let two = if reps > 2
    {
        weight.max(crate::calc::wathan_mrm(one, 2))
    }
    else
    {
        weight
    };
    [weight, one, two]
}

pub(crate) async fn load(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    exercise_id: i64,
) -> Result<Trend, crate::error::AppError>
{
    sqlx::query(
        "SELECT r.record_date, r.weight, r.reps
         FROM records r JOIN exercises e ON e.id = r.exercise_id
         WHERE r.exercise_id = ? AND e.user_id = ?
           AND r.record_date >= date('now', 'localtime', '-180 days')
         ORDER BY r.record_date, r.id",
    )
    .bind(exercise_id)
    .bind(user_id)
    .try_map(|row: sqlx::sqlite::SqliteRow| {
        Ok(Point {
            date: row.try_get(0)?,
            values: values(row.try_get(1)?, row.try_get(2)?),
        })
    })
    .fetch_all(pool)
    .await
    .map(Trend)
    .map_err(crate::error::AppError::Database)
}

fn text(page: &crate::page::Page) -> [&'static str; 4]
{
    if page.english
    {
        [
            "Training trend",
            "Last 180 days · kg",
            "Weight",
            "Two records in the last 180 days are needed to show a trend.",
        ]
    }
    else
    {
        [
            "训练趋势",
            "近 180 天 · kg",
            "实际重量",
            "近 180 天内至少需两次记录，方可显示趋势。",
        ]
    }
}

impl Trend
{
    pub(crate) fn render(
        &self,
        page: &crate::page::Page,
        show_empty: bool,
    ) -> impl std::fmt::Display
    {
        let [title, period, weight, empty] = text(page);
        std::fmt::from_fn(move |f| {
            let [first, .., last] = self.0.as_slice()
            else
            {
                return if show_empty
                {
                    write!(f, r#"<p class="empty-tip">{empty}</p>"#)
                }
                else
                {
                    Ok(())
                };
            };
            write!(
                f,
                r#"<figure class="trend">
                <figcaption><strong id="trendTitle">{title}</strong><span>{period}</span></figcaption>
                <div class="readout"><time>{date}</time><div class="legend">"#,
                date = crate::page::escape(&last.date),
            )?;
            for (i, (label, info)) in [
                (weight, weight),
                ("1RM", "1RM (Epley)"),
                ("2RM", "2RM (Wathan)"),
            ]
            .into_iter()
            .enumerate()
            {
                write!(
                    f,
                    r#"<button class="series{i}" type="button" title="{info}" aria-pressed="true">{label}<b>{:.1}</b></button>"#,
                    last.values[i],
                )?;
            }
            f.write_str(r#"</div></div><div class="plot"><div class="scale">"#)?;
            let (min, max) = self
                .0
                .iter()
                .flat_map(|point| point.values)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| {
                    (min.min(value), max.max(value))
                });
            let low = ((min / 5.0).floor() - 1.0).max(0.0) * 5.0;
            let step = ((max - low) / 10.0).ceil().max(1.0) * 2.5;
            let y = |value| 100.0 - 25.0 * (value - low) / step;
            for tick in (0..=4).rev()
            {
                write!(f, "<span>{}</span>", low + step * f64::from(tick))?;
            }
            let end = self.0.len() - 1;
            write!(
                f,
                r#"</div><svg id="trendChart" role="img" aria-labelledby="trendTitle" tabindex="0"
                xmlns="http://www.w3.org/2000/svg">
                <svg viewBox="0 0 {end} 100" preserveAspectRatio="none" overflow="visible">"#,
            )?;
            for series in 0..3
            {
                write!(
                    f,
                    r#"<polyline class="series{series}" vector-effect="non-scaling-stroke" points=""#
                )?;
                for (i, point) in self.0.iter().enumerate()
                {
                    write!(f, "{i},{:.3} ", y(point.values[series]))?;
                }
                f.write_str(r#""/>"#)?;
            }
            f.write_str("</svg>")?;
            for (i, point) in self.0.iter().enumerate()
            {
                let x = 100.0 * i as f64 / end as f64;
                write!(f, r#"<g data-date="{}">"#, crate::page::escape(&point.date))?;
                for (series, value) in point.values.iter().enumerate()
                {
                    write!(
                        f,
                        r#"<circle class="series{series}" cx="{x:.3}%" cy="{:.3}%" r="3" data-value="{value:.1}"/>"#,
                        y(*value),
                    )?;
                }
                f.write_str("</g>")?;
            }
            write!(
                f,
                r#"</svg><div class="dates"><time>{}</time><time>{}</time></div></div>
                </figure><script src="/static/trend.js" defer></script>"#,
                crate::page::escape(&first.date),
                crate::page::escape(&last.date),
            )
        })
    }
}

#[cfg(test)]
mod tests
{
    use tower::Service;

    #[tokio::test]
    async fn exercise_pages_render_recent_records_in_order_without_external_scripts()
    -> Result<(), crate::error::AppError>
    {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO users (id, username, password_hash) VALUES (42, 'sample', ''), (43, 'other', '');
             INSERT INTO sessions (user_id, token, expires_at) VALUES (42, 'test', datetime('now', '+1 day'));
             INSERT INTO phases (id, user_id, name) VALUES (1, 42, 'A');
             INSERT INTO exercises (id, user_id, name) VALUES (1, 42, 'A'), (2, 42, 'B'), (3, 43, 'C');
             INSERT INTO records (id, exercise_id, record_date, weight, reps, sets, phase_id) VALUES
               (1, 1, date('now', 'localtime', '-181 days'), 100, 5, 3, 1),
               (2, 1, date('now', 'localtime', '-180 days'), 60, 5, 3, 1),
               (4, 1, date('now', 'localtime'), 80, 2, 3, 1),
               (3, 1, date('now', 'localtime'), 40, 30, 3, 1),
               (5, 2, date('now', 'localtime'), 75, 8, 3, 1);",
        )
        .execute(&pool)
        .await?;
        let chart = super::load(&pool, 42, 1).await?;
        assert_eq!(chart.0.len(), 3);
        assert_eq!(chart.0[0].values, [60.0, 70.0, 60.0]);
        assert_eq!(chart.0[1].values[0..2], [40.0, 80.0]);
        assert!((chart.0[1].values[2] - 52.0833).abs() < 0.001);
        assert_eq!(chart.0[2].values[2], 80.0);
        assert!(super::load(&pool, 43, 1).await?.0.is_empty());

        let mut app = axum::Router::new()
            .route(
                "/exercises/{id}",
                axum::routing::get(crate::handlers::exercises::detail),
            )
            .route(
                "/exercises/{id}/stats",
                axum::routing::get(super::super::exercise_stats),
            )
            .with_state(crate::AppState {
                pool: std::sync::Arc::new(tokio::sync::RwLock::new(pool)),
                config: crate::config::AppConfig::from_env(),
            });
        for path in [
            "/exercises/1",
            "/exercises/1/stats",
            "/exercises/2",
            "/exercises/3",
        ]
        {
            let request = axum::http::Request::get(path)
                .header(axum::http::header::COOKIE, "session=test")
                .body(axum::body::Body::empty())
                .unwrap();
            let response = app.call(request).await.unwrap();
            if path == "/exercises/3"
            {
                assert_eq!(response.status(), axum::http::StatusCode::NOT_FOUND);
                continue;
            }
            assert_eq!(response.status(), axum::http::StatusCode::OK);
            let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
                .await
                .unwrap();
            let html = std::str::from_utf8(&bytes).unwrap();
            if path == "/exercises/2"
            {
                assert!(html.contains("empty-tip"));
                assert!(!html.contains("trendChart"));
                continue;
            }
            assert!(html.contains(r#"<svg id="trendChart""#));
            assert_eq!(html.matches("<polyline ").count(), 3);
            assert_eq!(html.matches("<g data-date=").count(), 3);
            assert!(html.contains(r#"data-value="52.1""#));
            assert!(!html.contains(r#"<script src="http"#));
        }
        Ok(())
    }
}
