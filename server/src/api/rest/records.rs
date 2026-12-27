// ============================================================
// api/records.rs —— 训练记录 API（M8 第 6 步）
// ============================================================
// 【教学说明】
// 训练记录是"计划项 → 记录"的关系（一个计划项当天一条记录）：
//
//   GET   /api/v1/today                    今日训练卡片（阶段/计划/动作项/最近记录）
//   POST  /api/v1/plans/{plan_id}/items/{item_id}/records   记录 upsert（当天有→更新，无→插入）
//   GET   /api/v1/records?date=YYYY-MM-DD  按日期查记录（全部动作）
//   PATCH /api/v1/records/{id}             更新某条记录
//   DELETE /api/v1/records/{id}            删除某条记录
//
// 【教学：upsert —— 一天一条】
// 一个计划项一天最多一条记录：先查该计划项最近一条记录，
// 有 → UPDATE（改同一行），无 → INSERT 新行。
// （页面 record_save 同款逻辑，但 API 简化：不做要领回写动作库）
//
//  阶段要求：M8 你来实现本文件所有函数。
//   完整实现已备份在 docs/learning_path/M8_ref/，实现完成后对照检查。
// ============================================================

// ============================================================
// 【教学：DTO —— 今日卡片】
// ============================================================
// 按 M8.md §2.3 定的 JSON 结构：
// {
//   "phase": {"id": 1, "name": "增肌", "days": 5},
//   "date": "2026-03-15",
//   "plan": {"id": 3, "note": "推日", "items": [...]}
// }
// 无进行中阶段 / 无今日计划 → phase / plan 为 null（iced 友好空态）
#[derive(serde::Serialize)]
pub struct TodayItemOut
{
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub body_part: String,
    pub plan_sets: Option<i64>,
    pub plan_reps: Option<i64>,
    pub plan_weight: Option<f64>,
    pub plan_rest: Option<i64>,
    pub plan_key_points: Option<String>,
    pub plan_note: Option<String>,
    /// 动作库默认计重设置（客户端换算观察强度用）
    pub default_mode: String,
    pub bar_weight: f64,
    pub default_unit: String,
    pub default_sets: i64,
    pub default_reps: i64,
    pub default_key_points: String,
    /// 该计划项最近一条记录（无 → None）
    pub last_record: Option<LastRecordOut>,
    pub previous_completed: Option<LastRecordOut>,
}

#[derive(serde::Serialize)]
pub struct LastRecordOut
{
    pub id: i64,
    pub record_date: String,
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    pub rest: i64,
    pub feeling: String,
    pub strategy: String,
    pub completed: bool,
    pub mode: String,
    pub key_points: String,
}

impl From<crate::models::Record> for LastRecordOut
{
    fn from(record: crate::models::Record) -> Self
    {
        Self {
            id: record.id,
            record_date: record.record_date,
            weight: record.weight,
            sets: record.sets,
            reps: record.reps,
            rest: record.rest,
            feeling: record.feeling,
            strategy: record.strategy,
            completed: record.completed,
            mode: record.mode,
            key_points: record.key_points,
        }
    }
}

struct ExerciseMeta
{
    name: String,
    body_part: String,
    default_mode: String,
    bar_weight: f64,
    default_unit: String,
    default_sets: i64,
    default_reps: i64,
    default_key_points: String,
}

#[derive(serde::Serialize)]
pub struct TodayPlanOut
{
    pub id: i64,
    pub note: String,
    pub items: Vec<TodayItemOut>,
}

#[derive(serde::Serialize)]
pub struct TodayPhaseOut
{
    pub id: i64,
    pub name: String,
    pub days: i64,
}

#[derive(serde::Serialize)]
pub struct TodayOut
{
    pub phase: Option<TodayPhaseOut>,
    pub date: String,
    pub plan: Option<TodayPlanOut>,
}

// ============================================================
// 今日训练卡片（GET /api/v1/today）
// ============================================================
/// 今日训练卡片
///
/// 【教学：与页面 today 的差异】
/// 页面层空态返回"提示 HTML 页"；API 层空态返回
/// phase: null / plan: null（客户端自己决定 UI）。
/// 坚持天数（days）：start_date 为空 → 0。
///
/// 【实现步骤】
/// 1. 查进行中阶段：SELECT * FROM phases WHERE user_id = ? AND archived = 0
///    ORDER BY created_at DESC LIMIT 1 → 无 → phase: null
/// 2. 查今天：SELECT date('now', 'localtime')
/// 3. 查今日计划：SELECT * FROM plans WHERE phase_id = ? AND date = ?
///    → 无 → plan: null
/// 4. 查计划项 + 动作索引（HashMap id → (name, body_part)）
/// 5. 每个计划项查最近记录（ORDER BY record_date DESC, id DESC LIMIT 1）
/// 6. 组装 TodayOut
pub async fn today(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
) -> Result<axum::Json<TodayOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 today_view（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(today_view(&pool, user.id).await?))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn today_view(
    pool: &sqlx::SqlitePool,
    user_id: i64,
) -> Result<TodayOut, crate::api::rest::ApiError>
{
    // 1. 进行中阶段
    let current_phase = sqlx::query_as::<_, crate::models::Phase>(
        "SELECT * FROM phases WHERE user_id = ? AND archived = 0 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    // 2. 今天
    let today_dt = sqlx::query_scalar::<_, String>("SELECT date('now', 'localtime')")
        .fetch_one(pool)
        .await
        .map_err(crate::api::rest::ApiError::Database)?;

    // 3. 今日计划
    let today_plan = match &current_phase
    {
        Some(phase) => sqlx::query_as::<_, crate::models::Plan>(
            "SELECT * FROM plans WHERE phase_id = ? AND date = ?",
        )
        .bind(phase.id)
        .bind(&today_dt)
        .fetch_optional(pool)
        .await
        .map_err(crate::api::rest::ApiError::Database)?,
        None => None,
    };

    // 4-6. 组装（有阶段且有计划才查 items）
    let phase_out = match &current_phase
    {
        None => None,
        Some(phase) =>
        {
            // 坚持天数（start_date 为空 → 0）
            let days = match &phase.start_date
            {
                Some(start_date) => sqlx::query_scalar::<_, i64>(
                    "SELECT CAST(julianday('now','localtime') - julianday(?) AS INTEGER)",
                )
                .bind(start_date)
                .fetch_one(pool)
                .await
                .map_err(crate::api::rest::ApiError::Database)?,
                None => 0,
            };
            Some(TodayPhaseOut {
                id: phase.id,
                name: phase.name.clone(),
                days,
            })
        },
    };

    let plan_out = match &today_plan
    {
        None => None,
        Some(plan) =>
        {
            // 计划项
            let plan_items = sqlx::query_as::<_, crate::models::PlanItem>(
                "SELECT * FROM plan_items WHERE plan_id = ? ORDER BY sort_order ASC",
            )
            .bind(plan.id)
            .fetch_all(pool)
            .await
            .map_err(crate::api::rest::ApiError::Database)?;

            // 动作索引（id → 名称/部位/默认计重设置）
            let ex_index: std::collections::HashMap<i64, ExerciseMeta> =
                sqlx::query_as::<_, crate::models::Exercise>(
                    "SELECT * FROM exercises WHERE user_id = ?",
                )
                .bind(user_id)
                .fetch_all(pool)
                .await
                .map_err(crate::api::rest::ApiError::Database)?
                .into_iter()
                .map(|e| {
                    (
                        e.id,
                        ExerciseMeta {
                            name: e.name,
                            body_part: e.body_part,
                            default_mode: e.default_mode,
                            bar_weight: e.bar_weight,
                            default_unit: e.default_unit,
                            default_sets: e.default_sets,
                            default_reps: e.default_reps,
                            default_key_points: e.key_points,
                        },
                    )
                })
                .collect();

            // 每个计划项的最近记录
            let mut items = Vec::with_capacity(plan_items.len());
            for item in &plan_items
            {
                let last = sqlx::query_as::<_, crate::models::Record>(
                    "SELECT * FROM records WHERE plan_item_id = ?
                 ORDER BY record_date DESC, id DESC LIMIT 1",
                )
                .bind(item.id)
                .fetch_optional(pool)
                .await
                .map_err(crate::api::rest::ApiError::Database)?;

                let meta = ex_index.get(&item.exercise_id);
                let previous = crate::db::previous_completed(pool, user_id, item.exercise_id)
                    .await
                    .map_err(crate::api::rest::ApiError::Database)?;

                items.push(TodayItemOut {
                    id: item.id,
                    exercise_id: item.exercise_id,
                    exercise_name: meta
                        .map(|m| m.name.clone())
                        .unwrap_or_else(|| "未知动作".to_string()),
                    body_part: meta
                        .map(|m| m.body_part.clone())
                        .unwrap_or_else(|| "未分组".to_string()),
                    plan_sets: item.plan_sets,
                    plan_reps: item.plan_reps,
                    plan_weight: item.plan_weight,
                    plan_rest: item.plan_rest,
                    plan_key_points: item.plan_key_points.clone(),
                    plan_note: item.plan_note.clone(),
                    default_mode: meta
                        .map(|m| m.default_mode.clone())
                        .unwrap_or_else(|| "bar".to_string()),
                    bar_weight: meta.map(|m| m.bar_weight).unwrap_or(20.0),
                    default_unit: meta
                        .map(|m| m.default_unit.clone())
                        .unwrap_or_else(|| "kg".to_string()),
                    default_sets: meta.map(|m| m.default_sets).unwrap_or(3),
                    default_reps: meta.map(|m| m.default_reps).unwrap_or(8),
                    default_key_points: meta
                        .map(|m| m.default_key_points.clone())
                        .unwrap_or_default(),
                    last_record: last.map(LastRecordOut::from),
                    previous_completed: previous.map(LastRecordOut::from),
                });
            }

            Some(TodayPlanOut {
                id: plan.id,
                note: plan.note.clone(),
                items,
            })
        },
    };

    Ok(TodayOut {
        phase: phase_out,
        date: today_dt,
        plan: plan_out,
    })
}

// ============================================================
// 【教学：RecordCreateReq —— 记录请求体】
// ============================================================
// 数字字段直接 f64/i64（JSON 类型安全，无页面层 String parse 的坑）。
// completed 默认 false（不传就是未完成）。
#[derive(serde::Deserialize)]
pub struct RecordCreateReq
{
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    #[serde(default)]
    pub rest: i64,
    #[serde(default)]
    pub feeling: String,
    #[serde(default)]
    pub strategy: String,
    #[serde(default)]
    pub key_points: String,
    #[serde(default)]
    pub completed: bool,
    /// 计重方式：bar/std/support；空/缺省 → 动作库默认值
    #[serde(default)]
    pub mode: Option<String>,
    /// 杆重；缺省 → 动作库默认值
    #[serde(default)]
    pub bar_weight: Option<f64>,
    /// 记录时展示单位 kg/lb；缺省 → 动作库默认值
    #[serde(default)]
    pub unit: Option<String>,
    /// 是否同步组数/次数到动作库默认值
    #[serde(default)]
    pub sync_defaults: bool,
}

// ============================================================
// 【教学：RecordOut —— 记录 DTO】
// ============================================================
// 附动作名（JOIN exercises 或查动作索引）
#[derive(serde::Serialize)]
pub struct RecordOut
{
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub record_date: String,
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    pub rest: i64,
    pub feeling: String,
    pub strategy: String,
    pub key_points: String,
    pub mode: String,
    pub completed: bool,
}

// ============================================================
// 记录 upsert（POST /api/v1/plans/{plan_id}/items/{item_id}/records）
// ============================================================
/// 记录 upsert：当天有 → 更新，无 → 插入
///
/// 【教学：验证链路（数据隔离）】
/// 1. 验证计划归属：SELECT p.* FROM plans p INNER JOIN phases ph
///    ON p.phase_id = ph.id WHERE p.id = ? AND ph.user_id = ?
/// 2. 验证阶段未归档（归档阶段不可编辑）
/// 3. 验证计划项属于该计划：WHERE id = ? AND plan_id = ?（双条件防越权）
/// 4. 负数校验（训练数据不可能是负数）
/// 5. 查该计划项最近记录：有 → UPDATE，无 → INSERT
///
/// 【实现步骤】
/// 1. 签名：State + ApiAuthUser + Path((plan_id, item_id)) + Json(req)
/// 2. 三步验证（如上）
/// 3. 校验负数
/// 4. 查最近记录 → match：Some → UPDATE；None → INSERT（record_date = 今天）
/// 5. 返回保存后的记录 JSON（RecordOut）
pub async fn upsert_record(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Path((plan_id, item_id)): axum::extract::Path<(i64, i64)>,
    axum::Json(req): axum::Json<RecordCreateReq>,
) -> Result<axum::Json<RecordOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 record_upsert（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(
        record_upsert(&pool, user.id, plan_id, item_id, &req).await?,
    ))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn record_upsert(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    plan_id: i64,
    item_id: i64,
    req: &RecordCreateReq,
) -> Result<RecordOut, crate::api::rest::ApiError>
{
    // 1. 计划归属：plans 无 user_id → JOIN phases 拿 user_id
    let plan = sqlx::query_as::<_, crate::models::Plan>(
        "SELECT p.* FROM plans p
        INNER JOIN phases ph ON p.phase_id = ph.id
        WHERE p.id = ? AND ph.user_id = ?",
    )
    .bind(plan_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("计划不存在".to_string()))?;

    // 2. 阶段未归档（归档阶段不可编辑）
    let phase = sqlx::query_as::<_, crate::models::Phase>(
        "SELECT * FROM phases WHERE id = ? AND user_id = ?",
    )
    .bind(plan.phase_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("阶段不存在".to_string()))?;
    if phase.archived
    {
        return Err(crate::api::rest::ApiError::Forbidden(
            "归档阶段不可编辑".to_string(),
        ));
    }

    // 3. 计划项属于该计划（双条件防越权）+ 拿 exercise_id
    let plan_item = sqlx::query_as::<_, crate::models::PlanItem>(
        "SELECT * FROM plan_items WHERE id = ? AND plan_id = ?",
    )
    .bind(item_id)
    .bind(plan_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("计划项不存在".to_string()))?;

    // 4. 负数校验（训练数据不可能是负数）
    if req.weight < 0.0 || req.sets < 0 || req.reps < 0 || req.rest < 0
    {
        return Err(crate::api::rest::ApiError::Validation(
            "重量/组数/次数/休息不能为负数".to_string(),
        ));
    }

    // 5. 动作默认计重设置（记录缺省时兜底，同时用于回写）
    let exercise = sqlx::query_as::<_, crate::models::Exercise>(
        "SELECT * FROM exercises WHERE id = ? AND user_id = ?",
    )
    .bind(plan_item.exercise_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("动作不存在".to_string()))?;

    let requested_mode = req.mode.as_deref().unwrap_or("").trim();
    let mode = match requested_mode
    {
        "bar" | "support" | "std" => requested_mode.to_string(),
        _ => exercise.default_mode.clone(),
    };
    let bar_weight = req
        .bar_weight
        .filter(|value| *value >= 0.0)
        .unwrap_or(exercise.bar_weight);
    let unit = req
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|value| *value == "kg" || *value == "lb")
        .unwrap_or(exercise.default_unit.as_str())
        .to_string();

    // 6. 事务：记录 + 动作库默认设置（多表写入，必须原子）
    let mut tx = pool
        .begin()
        .await
        .map_err(crate::api::rest::ApiError::Database)?;

    let most_recent = sqlx::query_as::<_, crate::models::Record>(
        "SELECT * FROM records WHERE plan_item_id = ?
         ORDER BY record_date DESC, id DESC LIMIT 1",
    )
    .bind(item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    let saved: crate::models::Record = match most_recent
    {
        Some(record) => sqlx::query_as::<_, crate::models::Record>(
            "UPDATE records SET completed = ?, weight = ?, sets = ?, reps = ?, rest = ?,
                feeling = ?, strategy = ?, key_points = ?, mode = ?
                WHERE id = ?
                RETURNING *",
        )
        .bind(req.completed)
        .bind(req.weight)
        .bind(req.sets)
        .bind(req.reps)
        .bind(req.rest)
        .bind(&req.feeling)
        .bind(&req.strategy)
        .bind(&req.key_points)
        .bind(&mode)
        .bind(record.id)
        .fetch_one(&mut *tx)
        .await
        .map_err(crate::api::rest::ApiError::Database)?,
        None =>
        {
            let today_dt = sqlx::query_scalar::<_, String>("SELECT date('now', 'localtime')")
                .fetch_one(&mut *tx)
                .await
                .map_err(crate::api::rest::ApiError::Database)?;
            sqlx::query_as::<_, crate::models::Record>(
                "INSERT INTO records
                (plan_item_id, phase_id, exercise_id, record_date, completed,
                weight, sets, reps, rest, feeling, strategy, key_points, mode)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                RETURNING *",
            )
            .bind(plan_item.id)
            .bind(phase.id)
            .bind(plan_item.exercise_id)
            .bind(&today_dt)
            .bind(req.completed)
            .bind(req.weight)
            .bind(req.sets)
            .bind(req.reps)
            .bind(req.rest)
            .bind(&req.feeling)
            .bind(&req.strategy)
            .bind(&req.key_points)
            .bind(&mode)
            .fetch_one(&mut *tx)
            .await
            .map_err(crate::api::rest::ApiError::Database)?
        },
    };

    // 7. 回写动作库（与 HTML record_save 对齐）
    if !req.key_points.trim().is_empty()
    {
        sqlx::query("UPDATE exercises SET key_points = ? WHERE id = ? AND user_id = ?")
            .bind(&req.key_points)
            .bind(plan_item.exercise_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(crate::api::rest::ApiError::Database)?;
    }
    sqlx::query(
        "UPDATE exercises
         SET default_mode = ?, bar_weight = ?, default_unit = ?,
             default_sets = CASE WHEN ? THEN ? ELSE default_sets END,
             default_reps = CASE WHEN ? THEN ? ELSE default_reps END
         WHERE id = ? AND user_id = ?",
    )
    .bind(&mode)
    .bind(bar_weight)
    .bind(&unit)
    .bind(req.sync_defaults)
    .bind(req.sets)
    .bind(req.sync_defaults)
    .bind(req.reps)
    .bind(plan_item.exercise_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    tx.commit()
        .await
        .map_err(crate::api::rest::ApiError::Database)?;

    // 8. 返回保存后的记录 JSON（补动作名）
    record_out(pool, &saved, user_id).await
}

// ============================================================
// 【教学：Record → RecordOut（补动作名）】
// ============================================================
async fn record_out(
    pool: &sqlx::SqlitePool,
    r: &crate::models::Record,
    user_id: i64,
) -> Result<RecordOut, crate::api::rest::ApiError>
{
    let ex_name =
        sqlx::query_scalar::<_, String>("SELECT name FROM exercises WHERE id = ? AND user_id = ?")
            .bind(r.exercise_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await
            .map_err(crate::api::rest::ApiError::Database)?
            .unwrap_or_else(|| "未知动作".to_string());

    Ok(RecordOut {
        id: r.id,
        exercise_id: r.exercise_id,
        exercise_name: ex_name,
        record_date: r.record_date.clone(),
        weight: r.weight,
        sets: r.sets,
        reps: r.reps,
        rest: r.rest,
        feeling: r.feeling.clone(),
        strategy: r.strategy.clone(),
        key_points: r.key_points.clone(),
        mode: r.mode.clone(),
        completed: r.completed,
    })
}

// ============================================================
// 按日期查记录（GET /api/v1/records?date=YYYY-MM-DD）
// ============================================================
/// 按日期查记录（该用户当天所有动作记录，按动作名排序）
///
/// 【教学：日期格式校验】
/// date 必填，必须 YYYY-MM-DD（校验同 stats::history_day）。
#[derive(serde::Deserialize)]
pub struct RecordListQuery
{
    pub date: String,
}

pub async fn list_by_date(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Query(query): axum::extract::Query<RecordListQuery>,
) -> Result<axum::Json<Vec<RecordOut>>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();

    validate_date(&query.date)?;

    //  records 表没有 user_id 列！数据隔离走 JOIN exercises（M5 纪律）：
    //   SELECT r.* FROM records r
    //   INNER JOIN exercises e ON r.exercise_id = e.id
    //   WHERE e.user_id = ? AND r.record_date = ?
    let records = sqlx::query_as::<_, crate::models::Record>(
        "SELECT r.* FROM records r
        INNER JOIN exercises e ON r.exercise_id = e.id
        WHERE e.user_id = ? AND r.record_date = ?
        ORDER BY r.exercise_id",
    )
    .bind(user.id)
    .bind(&query.date)
    .fetch_all(&pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    let mut out = Vec::with_capacity(records.len());
    for r in &records
    {
        out.push(record_out(&pool, r, user.id).await?);
    }

    Ok(axum::Json(out))
}

// ============================================================
// 更新记录（PATCH /api/v1/records/{id}）
// ============================================================
/// 更新某条记录（部分更新，先查旧值合并）
///
/// 【实现步骤】
/// 1. 验证记录归属：WHERE id = ? AND user_id = ?
/// 2. 合并新旧值（Option unwrap_or 旧值）
/// 3. 负数校验
/// 4. UPDATE ... RETURNING * → record_out
#[derive(serde::Deserialize)]
pub struct RecordUpdateReq
{
    #[serde(default)]
    pub weight: Option<f64>,
    #[serde(default)]
    pub sets: Option<i64>,
    #[serde(default)]
    pub reps: Option<i64>,
    #[serde(default)]
    pub rest: Option<i64>,
    #[serde(default)]
    pub feeling: Option<String>,
    #[serde(default)]
    pub strategy: Option<String>,
    #[serde(default)]
    pub key_points: Option<String>,
    #[serde(default)]
    pub completed: Option<bool>,
}

pub async fn update_record(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Path(id): axum::extract::Path<i64>,
    axum::Json(req): axum::Json<RecordUpdateReq>,
) -> Result<axum::Json<RecordOut>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 record_update（gRPC 服务复用同一份 SQL）
    Ok(axum::Json(record_update(&pool, user.id, id, &req).await?))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn record_update(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    record_id: i64,
    req: &RecordUpdateReq,
) -> Result<RecordOut, crate::api::rest::ApiError>
{
    // 归属 + 取旧值（records 无 user_id 列 → JOIN exercises 验证归属）
    let old = sqlx::query_as::<_, crate::models::Record>(
        "SELECT r.* FROM records r\n        INNER JOIN exercises e ON r.exercise_id = e.id\n        WHERE r.id = ? AND e.user_id = ?",
    )
    .bind(record_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?
    .ok_or_else(|| crate::api::rest::ApiError::NotFound("记录不存在".to_string()))?;

    let weight = req.weight.unwrap_or(old.weight);
    let sets = req.sets.unwrap_or(old.sets);
    let reps = req.reps.unwrap_or(old.reps);
    let rest = req.rest.unwrap_or(old.rest);
    let feeling = req.feeling.clone().unwrap_or(old.feeling);
    let strategy = req.strategy.clone().unwrap_or(old.strategy);
    let key_points = req.key_points.clone().unwrap_or(old.key_points);
    let completed = req.completed.unwrap_or(old.completed);

    if weight < 0.0 || sets < 0 || reps < 0 || rest < 0
    {
        return Err(crate::api::rest::ApiError::Validation(
            "重量/组数/次数/休息不能为负数".to_string(),
        ));
    }

    let saved = sqlx::query_as::<_, crate::models::Record>(
        "UPDATE records SET weight = ?, sets = ?, reps = ?, rest = ?,
        feeling = ?, strategy = ?, key_points = ?, completed = ?
                WHERE id = ?
                RETURNING *",
    )
    .bind(weight)
    .bind(sets)
    .bind(reps)
    .bind(rest)
    .bind(&feeling)
    .bind(&strategy)
    .bind(&key_points)
    .bind(completed)
    .bind(record_id)
    .fetch_one(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    record_out(pool, &saved, user_id).await
}

// ============================================================
// 删除记录（DELETE /api/v1/records/{id}）
// ============================================================
/// 删除某条记录
///
/// 【实现步骤】
/// 1. DELETE FROM records WHERE id = ? AND user_id = ?
/// 2. rows_affected() == 0 → NotFound
/// 3. 返回 {"ok": true}
pub async fn delete_record(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    crate::api::rest::auth::ApiAuthUser(user): crate::api::rest::auth::ApiAuthUser,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> Result<axum::Json<serde_json::Value>, crate::api::rest::ApiError>
{
    let pool = state.pool.read().await.clone();
    // 【M9】协议无关逻辑抽到下方 record_delete（gRPC 服务复用同一份 SQL）
    record_delete(&pool, user.id, id).await?;
    Ok(axum::Json(serde_json::json!({ "ok": true })))
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn record_delete(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    record_id: i64,
) -> Result<(), crate::api::rest::ApiError>
{
    // 数据隔离：先 JOIN exercises 验证归属，再删（records 无 user_id 列）
    let owned = sqlx::query_scalar::<_, i64>(
        "SELECT r.id FROM records r\n        INNER JOIN exercises e ON r.exercise_id = e.id\n        WHERE r.id = ? AND e.user_id = ?",
    )
    .bind(record_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    if owned.is_none()
    {
        return Err(crate::api::rest::ApiError::NotFound(
            "记录不存在".to_string(),
        ));
    }

    let ret = sqlx::query("DELETE FROM records WHERE id = ?")
        .bind(record_id)
        .execute(pool)
        .await
        .map_err(crate::api::rest::ApiError::Database)?;

    if ret.rows_affected() == 0
    {
        return Err(crate::api::rest::ApiError::NotFound(
            "记录不存在".to_string(),
        ));
    }

    Ok(())
}

// ============================================================
// 【教学：日期格式校验 —— YYYY-MM-DD】
// ============================================================
// 同 plans.rs 的 validate_date：拆三段，每段 parse 数字。
// 失败 → Validation（400）。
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

// ============================================================
// 【M9】记录区间查询（区间/动作筛选导出，REST 层没有对应端点）
// ============================================================
/// 记录 + 动作名/部位（协议无关的行结构，gRPC 导出用）
#[derive(sqlx::FromRow)]
pub struct RecordRow
{
    /// records 表的整行（flatten：按列名解码到 Record）
    #[sqlx(flatten)]
    pub record: crate::models::Record,
    pub exercise_name: String,
    pub body_part: String,
}

/// 协议无关实现（REST handler 与 M9 gRPC 服务共用）
pub(crate) async fn records_range(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    from: Option<&str>,
    to: Option<&str>,
    exercise_id: Option<i64>,
) -> Result<Vec<RecordRow>, crate::api::rest::ApiError>
{
    // from/to 传了就必须是 YYYY-MM-DD（不传 = 该端不限）
    if let Some(d) = from
    {
        validate_date(d)?;
    }
    if let Some(d) = to
    {
        validate_date(d)?;
    }

    //  records 表没有 user_id 列！数据隔离走 JOIN exercises（M5 纪律）。
    // 三个筛选条件都可选：用 "(? IS NULL OR 条件)" 一条静态 SQL 覆盖全部组合。
    let rows = sqlx::query_as::<_, RecordRow>(
        "SELECT r.*, e.name AS exercise_name, e.body_part AS body_part
        FROM records r
        INNER JOIN exercises e ON r.exercise_id = e.id
        WHERE e.user_id = ?
          AND (? IS NULL OR r.record_date >= ?)
          AND (? IS NULL OR r.record_date <= ?)
          AND (? IS NULL OR r.exercise_id = ?)
        ORDER BY r.record_date ASC, r.id ASC",
    )
    .bind(user_id)
    .bind(from)
    .bind(from)
    .bind(to)
    .bind(to)
    .bind(exercise_id)
    .bind(exercise_id)
    .fetch_all(pool)
    .await
    .map_err(crate::api::rest::ApiError::Database)?;

    Ok(rows)
}
