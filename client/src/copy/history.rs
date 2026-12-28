#[derive(Clone, Copy)]
pub struct Text
{
    pub prev: &'static str,
    pub next: &'static str,
    pub weekdays: [&'static str; 7],
    pub training_days: &'static str,
    pub no_training: &'static str,
    pub expand_days: &'static str,
    pub collapse_days: &'static str,
    pub day_title: &'static str,
    pub draft: &'static str,
    pub no_records: &'static str,
    pub period: &'static str,
    pub current_month: &'static str,
    pub empty: &'static str,
    pub by_exercise: &'static str,
    pub no_exercises: &'static str,
}

pub fn text(lang: crate::i18n::Lang) -> Text
{
    match lang
    {
        crate::i18n::Lang::Zh => Text {
            prev: "上月",
            next: "下月",
            weekdays: ["一", "二", "三", "四", "五", "六", "日"],
            training_days: "训练日",
            no_training: "本月还没有训练记录",
            expand_days: "展开全部",
            collapse_days: "收起",
            day_title: "当天记录",
            draft: "草稿",
            no_records: "这天没有记录",
            period: "年月",
            current_month: "本月",
            empty: "尚无训练记录",
            by_exercise: "按动作查看",
            no_exercises: "还没有动作",
        },
        crate::i18n::Lang::En => Text {
            prev: "Prev",
            next: "Next",
            weekdays: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            training_days: "Training days",
            no_training: "No training this month",
            expand_days: "Show all",
            collapse_days: "Show less",
            day_title: "Day records",
            draft: "Draft",
            no_records: "No records on this day",
            period: "Date",
            current_month: "This month",
            empty: "No workouts yet",
            by_exercise: "By exercise",
            no_exercises: "No exercises yet",
        },
    }
}
