#[derive(Debug, Clone, serde::Deserialize)]
pub struct AdminUser
{
    pub id: i64,
    pub username: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct User
{
    pub id: i64,
    pub username: String,
    pub is_admin: bool,
    pub body_weight: Option<f64>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct LoginResponse
{
    pub user: User,
    #[serde(default)]
    pub token: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Phase
{
    pub id: i64,
    pub name: String,
    pub note: String,
    pub start_date: Option<String>,
    pub archived: bool,
    pub days: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Exercise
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
    pub last_record_date: Option<String>,
    pub last_record: Option<LastRecord>,
    pub best_1rm: Option<f64>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TemplateItem
{
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub plan_sets: Option<i64>,
    pub plan_reps: Option<i64>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Template
{
    pub id: i64,
    pub name: String,
    pub items: Vec<TemplateItem>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PlanItem
{
    pub id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub plan_sets: Option<i64>,
    pub plan_reps: Option<i64>,
    pub plan_weight: Option<f64>,
    pub plan_rest: Option<i64>,
    pub plan_key_points: Option<String>,
    pub plan_note: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Plan
{
    pub id: i64,
    pub date: String,
    pub note: String,
    pub items: Vec<PlanItem>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct LastRecord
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

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TodayItem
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
    pub default_mode: String,
    pub bar_weight: f64,
    pub default_unit: String,
    pub default_key_points: String,
    pub last_record: Option<LastRecord>,
    pub previous_completed: Option<LastRecord>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TodayPlan
{
    pub id: i64,
    pub note: String,
    pub items: Vec<TodayItem>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TodayPhase
{
    pub id: i64,
    pub name: String,
    pub days: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Today
{
    pub phase: Option<TodayPhase>,
    pub date: String,
    pub plan: Option<TodayPlan>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct DashboardPhase
{
    pub id: i64,
    pub name: String,
    pub days: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Dashboard
{
    pub active_phase_count: i64,
    pub exercise_count: i64,
    pub template_count: i64,
    pub plan_count: i64,
    pub current_phase: Option<DashboardPhase>,
    #[serde(default)]
    pub week: Vec<ActivityDay>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ActivityDay
{
    pub date: String,
    pub completed: u32,
    #[serde(default)]
    pub drafts: u32,
}

impl ActivityDay
{
    pub fn has_records(&self) -> bool
    {
        self.completed > 0 || self.drafts > 0
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Calendar
{
    pub train_days: Vec<String>,
    pub training_years: Vec<i32>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct DayRecord
{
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
    #[serde(rename = "1rm")]
    pub one_rm: f64,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ExerciseBrief
{
    pub name: String,
    pub body_part: String,
    pub default_mode: String,
    pub bar_weight: f64,
    pub default_unit: String,
    pub default_sets: i64,
    pub default_reps: i64,
    pub key_points: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ExerciseRecord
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

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ExerciseStats
{
    pub exercise: ExerciseBrief,
    pub records: Vec<ExerciseRecord>,
    pub best_1rm: f64,
    pub best_2rm: f64,
    pub best_3rm: f64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PhaseInput
{
    pub name: String,
    pub note: String,
    pub start_date: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExerciseInput
{
    pub name: String,
    pub body_part: String,
    pub default_mode: String,
    pub bar_weight: f64,
    pub default_unit: String,
    pub default_sets: i64,
    pub default_reps: i64,
    pub key_points: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TemplateItemInput
{
    pub exercise_id: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TemplateInput
{
    pub name: String,
    pub items: Vec<TemplateItemInput>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PlanItemInput
{
    pub exercise_id: i64,
    pub plan_sets: Option<i64>,
    pub plan_reps: Option<i64>,
    pub plan_weight: Option<f64>,
    pub plan_rest: Option<i64>,
    pub plan_key_points: Option<String>,
    pub plan_note: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PlanInput
{
    pub date: String,
    pub note: String,
    pub items: Vec<PlanItemInput>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RecordInput
{
    pub weight: f64,
    pub sets: i64,
    pub reps: i64,
    pub rest: i64,
    pub feeling: String,
    pub strategy: String,
    pub key_points: String,
    pub completed: bool,
    pub mode: String,
    pub bar_weight: f64,
    pub unit: String,
    pub sync_defaults: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MeInput
{
    pub body_weight: Option<f64>,
}
