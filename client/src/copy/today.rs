#[derive(Clone, Copy)]
pub struct Text
{
    pub phase_missing: &'static str,
    pub phase_missing_hint: &'static str,
    pub plan_missing: &'static str,
    pub plan_missing_hint: &'static str,
    pub create_plan: &'static str,
    pub manage_phase: &'static str,
    pub trained: &'static str,
    pub draft: &'static str,
    pub untrained: &'static str,
    pub last_record: &'static str,
    pub no_last: &'static str,
    pub strategy_hint: &'static str,
    pub plan_note: &'static str,
    pub tap_to_log: &'static str,
    pub progress: &'static str,
    pub today_plan: &'static str,
    pub manage_plan: &'static str,
}

pub fn text(lang: crate::i18n::Lang) -> Text
{
    match lang
    {
        crate::i18n::Lang::Zh => Text {
            phase_missing: "尚无训练阶段",
            phase_missing_hint: "先新建或启用训练阶段，再安排每日计划。",
            plan_missing: "今日尚无计划",
            plan_missing_hint: "可从模板选取动作，亦可自行安排。",
            create_plan: "新建今日计划",
            manage_phase: "阶段管理",
            trained: "已完成",
            draft: "已记录",
            untrained: "待训练",
            last_record: "上次",
            no_last: "尚无记录",
            strategy_hint: "上次策略",
            plan_note: "今日备注",
            tap_to_log: "点选动作即可记录",
            progress: "已完成动作",
            today_plan: "今日计划",
            manage_plan: "管理计划",
        },
        crate::i18n::Lang::En => Text {
            phase_missing: "No active phase",
            phase_missing_hint: "Create or activate a phase to plan your daily workouts.",
            plan_missing: "No plan for today",
            plan_missing_hint: "Pick a template or arrange today's exercises",
            create_plan: "Plan today’s workout",
            manage_phase: "Phases",
            trained: "Completed",
            draft: "Logged",
            untrained: "Not trained",
            last_record: "Last",
            no_last: "No record yet",
            strategy_hint: "Last strategy",
            plan_note: "Today's note",
            tap_to_log: "Tap a card to log",
            progress: "Exercises completed",
            today_plan: "Today's plan",
            manage_plan: "Manage plan",
        },
    }
}
