// ============================================================
// api/stats.rs —— 历史统计 API（M8 第 7 步）
// ============================================================
// 【教学说明】
// 历史统计只读不写（没有 INSERT/UPDATE，不需要事务）：
//
//   GET /api/v1/history                历史日历（?year=2026&month=03）
//   GET /api/v1/history/{date}         某天全部记录（含 1RM）
//   GET /api/v1/exercises/{id}/stats   某动作全部历史 + best_1rm
//
// 【教学：1RM 不落库 —— 实时计算】
// records 表没有 1RM 列：1RM = epley_1rm(weight, reps) 现算。
// 好处：改训练量（weight/reps）历史 1RM 自动变，不用回写历史。
// API 层复用 calc::epley_1rm（M5 第 1 步写的纯函数）。
//
//  阶段要求：M8 你来实现本文件所有函数。
//   完整实现已备份在 docs/learning_path/M8_ref/，实现完成后对照检查。
// ============================================================

// ============================================================
// 【教学：DTO —— 历史日历】
// ============================================================
// {
//   "year": "2026",
//   "month": "03",
//   "train_days": ["2026-03-01", "2026-03-15", ...]
// }
// 客户端自己按 train_days 画日历（iced 不需要渲染 HTML）。
#[derive(serde::Serialize)]
pub struct CalendarOut
{
    pub year: String,
    pub month: String,
    /// 该月有训练记录的日期（YYYY-MM-DD 列表）
    pub train_days: Vec<String>,
    pub training_years: Vec<i32>,
}

// ============================================================
// 历史日历（GET /api/v1/history?year=2026&month=03）
// ============================================================
/// 历史日历：某月有记录的日期列表
///
/// 【教学：与页面层 calendar 的差异】
/// 页面层渲染 HTML 日历网格；API 层只返回数据（train_days），
/// 客户端自己画。缺省参数 → 当前年月。
///
/// 【实现步骤】
/// 1. 签名：State + ApiAuthUser + Query<CalendarQuery>
/// 2. 目标年月：query 传了就校验（4 位年 + 2 位月），没传用当前年月
///    SELECT strftime('%Y-%m', date('now','localtime'))
/// 3. 查该月有记录的日期：
///    SELECT DISTINCT record_date FROM records r
///    INNER JOIN exercises e ON r.exercise_id = e.id
///    WHERE e.user_id = ? AND record_date LIKE ? ORDER BY record_date
///    （LIKE '2026-03%' 前缀匹配）
/// 4. 组装 CalendarOut
#[derive(serde::Deserialize)]
pub struct CalendarQuery
{
    pub year: Option<String>,
    pub month: Option<String>,
}

pub async fn calendar(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Query(query): axum::extract::Query<CalendarQuery>,
) -> Result<axum::Json<CalendarOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 calendar_view（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(
        calendar_view(
            &pool,
            user.id,
            query.year.as_deref(),
            query.month.as_deref(),
        )
        .await?,
    ))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn calendar_view(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    year: Option<&str>,
    month: Option<&str>,
) -> Result<CalendarOut, crate::api::rest::ApiError>
{
    // 目标年月：参数优先，默认当前年月
    let now_ym =
        sqlx::query_scalar::<_, String>("SELECT strftime('%Y-%m', date('now','localtime'))")
            .fetch_one(pool)
            .await
            .map_err(crate::api::rest::ApiError::Database)?;

    let year = year.unwrap_or(&now_ym[..4]).to_string();
    let month = month.unwrap_or(&now_ym[5..7]).to_string();

    // 校验：年份 4 位数字、月份 2 位数字
    if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit())
    {
        return Err(crate::api::rest::ApiError::Validation(
            "年份格式错误".to_string(),
        ));
    }
    if month.len() != 2 || !month.chars().all(|c| c.is_ascii_digit())
    {
        return Err(crate::api::rest::ApiError::Validation(
            "月份格式错误".to_string(),
        ));
    }

    let prefix = format!("{year}-{month}");

    let train_days = sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT record_date FROM records r
        INNER JOIN exercises e ON r.exercise_id = e.id
        WHERE e.user_id = ? AND record_date LIKE ?
        ORDER BY record_date",
    )
    .bind(user_id)
    .bind(format!("{prefix}%"))
    .fetch_all(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    let training_years = sqlx::query_scalar::<_, i32>(
        "SELECT DISTINCT CAST(substr(r.record_date, 1, 4) AS INTEGER) AS year
         FROM records r JOIN exercises e ON r.exercise_id = e.id
         WHERE e.user_id = ? ORDER BY year DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    Ok(CalendarOut {
        year,
        month,
        train_days,
        training_years,
    })
}

// ============================================================
// 某天详情（GET /api/v1/history/{date}）
// ============================================================
/// 某天全部训练记录（含 1RM）
///
/// 【教学：数据隔离 —— records 表没有 user_id，走 JOIN exercises】
/// 页面层同款 SQL（M5 注释里的"数据隔离纪律"）：
///   SELECT ... FROM records r
///    INNER JOIN exercises e ON r.exercise_id = e.id
///   WHERE e.user_id = ?
/// records 只挂 exercise_id/plan_item_id，用户归属经 exercises 确定。
///
/// 【教学：1RM 字段名 —— "1rm" 不是合法 Rust 标识符】
/// JSON 键用 serde rename："1rm"（全小写，和 M8.md 一致）
/// 或 epley 1rm 计算。页面层显示 "1RM(Epley)"，API 键名简化。
///
/// 【实现步骤】
/// 1. 签名：State + ApiAuthUser + Path(date)
/// 2. 校验日期格式（YYYY-MM-DD）
/// 3. 查该天全部记录（JOIN exercises 数据隔离）
///    → 元组查询（和页面层同款，拿部位/模式/杆重）
/// 4. 查动作索引（id → 名字）
/// 5. 组装 DayRecordOut（含 1rm）
#[derive(serde::Serialize, sqlx::FromRow)]
pub struct DayRecordOut
{
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub body_part: String,
    pub mode: String,
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    pub rest: i64,
    pub feeling: String,
    pub strategy: String,
    pub key_points: String,
    pub bar_weight: f64,
    pub unit: String,
    pub completed: bool,
    /// Epley 1RM（实时计算，无效记录 → 0.0）
    #[serde(rename = "1rm")]
    #[sqlx(skip)]
    pub one_rm: f64,
}

pub async fn history_day(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Path(date): axum::extract::Path<String>,
) -> Result<axum::Json<Vec<DayRecordOut>>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 day_records（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(day_records(&pool, user.id, &date).await?))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn day_records(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    date: &str,
) -> Result<Vec<DayRecordOut>, crate::api::rest::ApiError>
{
    // 日期格式校验
    validate_date(date)?;

    let mut out = sqlx::query_as::<_, DayRecordOut>(
        "SELECT r.id, r.exercise_id, e.name AS exercise_name, e.body_part,
        r.mode, r.weight, r.sets, r.reps, r.rest, r.feeling, r.strategy,
        r.key_points, COALESCE(pi.plan_bar_weight, e.bar_weight) AS bar_weight,
        e.default_unit AS unit, r.completed
        FROM records r
        INNER JOIN exercises e ON r.exercise_id = e.id
        INNER JOIN phases p ON r.phase_id = p.id
        LEFT JOIN plan_items pi ON r.plan_item_id = pi.id
        WHERE e.user_id = ? AND p.user_id = ? AND r.record_date = ?
        ORDER BY e.sort_order ASC, r.id",
    )
    .bind(user_id)
    .bind(user_id)
    .bind(date)
    .fetch_all(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    for row in &mut out
    {
        row.one_rm = crate::calc::epley_1rm(row.weight, row.reps);
    }

    Ok(out)
}

// ============================================================
// 某动作统计（GET /api/v1/exercises/{id}/stats）
// ============================================================
/// 某动作全部历史 + best_1rm
///
/// 【教学：与页面层 exercise_stats 的差异】
/// 页面层渲染表格 + SVG 折线图；API 层只返回数据：
/// {
///   "exercise": {"id": 1, "name": "深蹲"},
///   "records": [{"date": "...", "weight": 100, "sets": 5, "reps": 5, "1rm": 113.6}, ...],
///   "best_1rm": 120.5
/// }
/// 客户端自己画趋势图（iced 用 plotters 或简单折线）。
///
/// 【实现步骤】
/// 1. 签名：State + ApiAuthUser + Path(id)
/// 2. 归属验证：SELECT * FROM exercises WHERE id = ? AND user_id = ?
/// 3. 查全部记录：SELECT * FROM records WHERE exercise_id = ?
///    ORDER BY record_date ASC, id ASC
/// 4. 组装 ExerciseStatsOut（1rm 实时算，best_1rm = max）
#[derive(serde::Serialize)]
pub struct ExerciseStatsOut
{
    pub exercise: ExerciseBriefOut,
    pub records: Vec<ExerciseRecordOut>,
    pub best_1rm: f64,
    pub best_2rm: f64,
    pub best_3rm: f64,
}

#[derive(serde::Serialize)]
pub struct ExerciseBriefOut
{
    pub id: i64,
    pub name: String,
    pub body_part: String,
    pub default_mode: String,
    pub bar_weight: f64,
    pub default_unit: String,
    pub default_sets: i64,
    pub default_reps: i64,
    pub key_points: String,
}

#[derive(serde::Serialize)]
pub struct ExerciseRecordOut
{
    pub date: String,
    pub recent: bool,
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    pub rest: i64,
    pub feeling: String,
    pub strategy: String,
    pub mode: String,
    pub bar_weight: f64,
    pub unit: String,
    pub completed: bool,
    #[serde(rename = "1rm")]
    pub one_rm: f64,
    #[serde(rename = "2rm")]
    pub two_rm: f64,
    #[serde(rename = "3rm")]
    pub three_rm: f64,
}

pub async fn exercise_stats(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<axum::Json<ExerciseStatsOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 exercise_stats_view（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(exercise_stats_view(&pool, user.id, id).await?))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn exercise_stats_view(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    exercise_id: i64,
) -> Result<ExerciseStatsOut, crate::api::rest::ApiError>
{
    // 归属验证
    let ex = sqlx::query_as::<_, crate::models::Exercise>(
        "SELECT * FROM exercises WHERE id = ? AND user_id = ?",
    )
    .bind(exercise_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("动作不存在".to_string()))?;

    // 全部记录（升序 → 趋势自然有序）
    #[derive(sqlx::FromRow)]
    struct HistoryRow
    {
        #[sqlx(flatten)]
        record: crate::models::Record,
        bar: f64,
        recent: bool,
    }
    let records = sqlx::query_as::<_, HistoryRow>(
        "SELECT r.*, COALESCE(pi.plan_bar_weight, e.bar_weight) AS bar,
                r.record_date >= date('now','localtime','-180 days') AS recent
         FROM records r JOIN exercises e ON r.exercise_id = e.id
         LEFT JOIN plan_items pi ON r.plan_item_id = pi.id
         WHERE r.exercise_id = ? AND e.user_id = ?
         ORDER BY r.record_date, r.id",
    )
    .bind(exercise_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    // 组装（1rm 实时算）
    let recs_out = records
        .into_iter()
        .map(
            |HistoryRow {
                 record: r,
                 bar,
                 recent,
             }| {
                let one_rm = crate::calc::epley_1rm(r.weight, r.reps);
                let two_rm = if r.reps > 2 && crate::calc::wathan_mrm(one_rm, 2) > r.weight
                {
                    crate::calc::wathan_mrm(one_rm, 2)
                }
                else
                {
                    r.weight
                };
                let three_rm = if r.reps > 3 && crate::calc::wathan_mrm(one_rm, 3) > r.weight
                {
                    crate::calc::wathan_mrm(one_rm, 3)
                }
                else
                {
                    r.weight
                };
                ExerciseRecordOut {
                    date: r.record_date,
                    recent,
                    weight: r.weight,
                    sets: r.sets,
                    reps: r.reps,
                    rest: r.rest,
                    feeling: r.feeling,
                    strategy: r.strategy,
                    mode: r.mode,
                    bar_weight: bar,
                    unit: ex.default_unit.clone(),
                    completed: r.completed,
                    one_rm,
                    two_rm,
                    three_rm,
                }
            },
        )
        .collect::<Vec<_>>();

    // best_1rm/2rm/3rm：全记录最大值
    let best_1rm = recs_out.iter().map(|r| r.one_rm).fold(0.0f64, f64::max);
    let best_2rm = recs_out.iter().map(|r| r.two_rm).fold(0.0f64, f64::max);
    let best_3rm = recs_out.iter().map(|r| r.three_rm).fold(0.0f64, f64::max);

    Ok(ExerciseStatsOut {
        exercise: ExerciseBriefOut {
            id: ex.id,
            name: ex.name.clone(),
            body_part: ex.body_part.clone(),
            default_mode: ex.default_mode.clone(),
            bar_weight: ex.bar_weight,
            default_unit: ex.default_unit.clone(),
            default_sets: ex.default_sets,
            default_reps: ex.default_reps,
            key_points: ex.key_points,
        },
        records: recs_out,
        best_1rm,
        best_2rm,
        best_3rm,
    })
}

// ============================================================
// 【教学：日期格式校验 —— YYYY-MM-DD】
// ============================================================
fn validate_date(date: &str) -> Result<(), crate::api::rest::ApiError>
{
    match date.split('-').collect::<Vec<&str>>().as_slice()
    {
        [yyyy, mm, dd] =>
        {
            yyyy.parse::<i64>().map_err(|_| {
                crate::api::rest::ApiError::Validation("年份必须是数字".to_string())
            })?;
            mm.parse::<i64>().map_err(|_| {
                crate::api::rest::ApiError::Validation("月份必须是数字".to_string())
            })?;
            dd.parse::<i64>()
                .map_err(|_| crate::api::rest::ApiError::Validation("日必须是数字".to_string()))?;
            Ok(())
        },
        _ => Err(crate::api::rest::ApiError::Validation(
            "日期格式必须是 YYYY-MM-DD".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests
{
    #[tokio::test]
    async fn day_records_joins_names_weights_and_scopes_owner_phase_and_date()
    {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO users (id, username, password_hash) VALUES (1, 'owner', ''), (2, 'other', '');
             INSERT INTO phases (id, user_id, name, archived) VALUES (1, 1, 'owner', 0), (2, 2, 'other', 0);
             INSERT INTO exercises (id, user_id, name, body_part, bar_weight, default_unit, sort_order) VALUES
                (1, 1, 'press', 'chest', 20, 'kg', 2),
                (2, 1, 'row', 'back', 15, 'lb', 1),
                (3, 2, 'other', 'legs', 25, 'kg', 1);
             INSERT INTO plans (id, phase_id, date) VALUES (1, 1, '2026-03-01');
             INSERT INTO plan_items (id, plan_id, exercise_id, plan_bar_weight) VALUES (1, 1, 1, 10), (2, 1, 2, NULL);
             INSERT INTO records (id, plan_item_id, exercise_id, record_date, weight, sets, reps, rest, feeling, strategy, key_points, mode, phase_id, completed) VALUES
                (1, 1, 1, '2026-03-01', 60, 4, 8, 90, 'good', 'up', 'chest up', 'bar', 1, 1),
                (2, 2, 2, '2026-03-01', 30, 3, 5, 75, 'draft feel', 'draft plan', 'draft point', 'std', 1, 0),
                (3, NULL, 2, '2026-03-02', 32, 3, 5, 60, '', '', '', 'std', 1, 1),
                (4, NULL, 1, '2026-03-01', 50, 3, 5, 60, '', '', '', 'bar', 2, 1),
                (5, NULL, 3, '2026-03-01', 40, 3, 5, 60, '', '', '', 'bar', 1, 1),
                (6, NULL, 3, '2026-03-01', 45, 3, 5, 60, '', '', '', 'bar', 2, 1);",
        )
        .execute(&pool)
        .await
        .unwrap();

        let rows = super::day_records(&pool, 1, "2026-03-01").await.unwrap();
        assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(rows[0].exercise_name, "row");
        assert_eq!(rows[0].body_part, "back");
        assert_eq!(rows[0].mode, "std");
        assert_eq!(rows[0].weight, 30.0);
        assert_eq!(rows[0].sets, 3);
        assert_eq!(rows[0].reps, 5);
        assert_eq!(rows[0].rest, 75);
        assert_eq!(rows[0].feeling, "draft feel");
        assert_eq!(rows[0].strategy, "draft plan");
        assert_eq!(rows[0].key_points, "draft point");
        assert_eq!(rows[0].bar_weight, 15.0);
        assert_eq!(rows[0].unit, "lb");
        assert!(!rows[0].completed);
        assert_eq!(rows[0].one_rm, crate::calc::epley_1rm(30.0, 5));
        assert_eq!(rows[1].exercise_name, "press");
        assert_eq!(rows[1].bar_weight, 10.0);
        assert_eq!(rows[1].unit, "kg");
        assert!(rows[1].completed);
        assert_eq!(rows[1].one_rm, crate::calc::epley_1rm(60.0, 8));
        let json = serde_json::to_value(&rows[1]).unwrap();
        assert_eq!(json["exercise_name"], "press");
        assert_eq!(json["bar_weight"], 10.0);
        assert_eq!(
            json["1rm"],
            serde_json::to_value(crate::calc::epley_1rm(60.0, 8)).unwrap()
        );

        let next_day = super::day_records(&pool, 1, "2026-03-02").await.unwrap();
        assert_eq!(next_day.len(), 1);
        assert_eq!(next_day[0].id, 3);

        let other = super::day_records(&pool, 2, "2026-03-01").await.unwrap();
        assert_eq!(other.iter().map(|r| r.id).collect::<Vec<_>>(), vec![6]);

        assert!(matches!(
            super::day_records(&pool, 1, "2026/03/01").await,
            Err(crate::api::rest::ApiError::Validation(_))
        ));
    }
}
