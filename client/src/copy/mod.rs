pub mod admin;
pub mod history;
pub mod library;
pub mod login;
pub mod phase;
pub mod plan;
pub mod record;
pub mod settings;
pub mod stats;
pub mod template;
pub mod today;

pub struct Common
{
    pub lang: crate::i18n::Lang,
    pub loading: &'static str,
    pub retry: &'static str,
    pub save: &'static str,
    pub saving: &'static str,
    pub delete: &'static str,
    pub edit: &'static str,
    pub remove: &'static str,
    pub yes: &'static str,
    pub no: &'static str,
    pub error: &'static str,
    pub date: &'static str,
    pub note: &'static str,
    pub name: &'static str,
    pub account: &'static str,
    pub logout: &'static str,
    pub language: &'static str,
    pub kg: &'static str,
    pub sets: &'static str,
    pub reps: &'static str,
    pub rest: &'static str,
    pub feeling: &'static str,
    pub strategy: &'static str,
    pub key_points: &'static str,
    pub completed: &'static str,
    pub logged: &'static str,
    pub plan: &'static str,
    pub today: &'static str,
    pub training: &'static str,
    pub history: &'static str,
    pub library: &'static str,
    pub home: &'static str,
    pub brand: &'static str,
    pub lang_switch: &'static str,
    pub server: &'static str,
    pub admin: &'static str,
    pub open: &'static str,
    pub saved: &'static str,
    pub deleted: &'static str,
    pub required: &'static str,
    pub not_set: &'static str,
    pub unknown: &'static str,
}

pub fn common(lang: crate::i18n::Lang) -> Common
{
    match lang
    {
        crate::i18n::Lang::Zh => Common {
            lang,
            loading: "加载中",
            retry: "重试",
            save: "保存",
            saving: "保存中",
            delete: "删除",
            edit: "编辑",
            remove: "移除",
            yes: "是",
            no: "否",
            error: "出错了",
            date: "日期",
            note: "备注",
            name: "名称",
            account: "账号",
            logout: "退出登录",
            language: "语言",
            kg: "公斤",
            sets: "组数",
            reps: "次数",
            rest: "休息",
            feeling: "感受",
            strategy: "策略",
            key_points: "要领",
            completed: "已完成",
            logged: "已记录",
            plan: "计划",
            today: "今日",
            training: "训练",
            history: "历史",
            library: "动作",
            home: "首页",
            brand: "TRAIN RECORD",
            lang_switch: "EN",
            server: "服务器",
            admin: "管理员",
            open: "打开",
            saved: "已保存",
            deleted: "已删除",
            required: "必填",
            not_set: "未设置",
            unknown: "未知",
        },
        crate::i18n::Lang::En => Common {
            lang,
            loading: "Loading",
            retry: "Retry",
            save: "Save",
            saving: "Saving",
            delete: "Delete",
            edit: "Edit",
            remove: "Remove",
            yes: "Yes",
            no: "No",
            error: "Something went wrong",
            date: "Date",
            note: "Note",
            name: "Name",
            account: "Account",
            logout: "Sign out",
            language: "Language",
            kg: "kg",
            sets: "Sets",
            reps: "Reps",
            rest: "Rest",
            feeling: "Feeling",
            strategy: "Strategy",
            key_points: "Key points",
            completed: "Completed",
            logged: "Logged",
            plan: "Plan",
            today: "Today",
            training: "Train",
            history: "History",
            library: "Exercises",
            home: "Home",
            brand: "TRAIN RECORD",
            lang_switch: "中文",
            server: "Server",
            admin: "Admin",
            open: "Open",
            saved: "Saved",
            deleted: "Deleted",
            required: "Required",
            not_set: "Not set",
            unknown: "Unknown",
        },
    }
}

impl Common
{
    pub fn days_text(&self, count: i64) -> String
    {
        match self.lang
        {
            crate::i18n::Lang::Zh => format!("已坚持 {count} 天"),
            crate::i18n::Lang::En => format!("{count} days in"),
        }
    }

    pub fn sets_reps(&self, sets: Option<i64>, reps: Option<i64>) -> String
    {
        match (sets, reps)
        {
            (Some(sets), Some(reps)) => format!("{sets}*{reps}"),
            (Some(sets), None) => format!("{sets}*{}", self.not_set),
            (None, Some(reps)) => format!("{}*{reps}", self.not_set),
            (None, None) => self.not_set.to_string(),
        }
    }

    pub fn rest_time(&self, value: Option<i64>) -> String
    {
        match (self.lang, value)
        {
            (crate::i18n::Lang::Zh, Some(seconds)) => format!("休息 {seconds} 秒"),
            (crate::i18n::Lang::En, Some(seconds)) => format!("Rest {seconds}s"),
            (_, None) => format!("{} {}", self.rest, self.not_set),
        }
    }

    pub fn observed_label(
        &self,
        mode: &str,
        weight: f64,
        bar_weight: f64,
        body_weight: Option<f64>,
        unit: &str,
    ) -> String
    {
        match (mode, body_weight)
        {
            ("bar", _) =>
            {
                let plate = crate::weight::unit_value(((weight - bar_weight) / 2.0).max(0.0), unit);
                match self.lang
                {
                    crate::i18n::Lang::Zh => format!("杆 {bar_weight}kg · 单侧 {plate}"),
                    crate::i18n::Lang::En => format!("{bar_weight}kg bar · {plate} per side"),
                }
            },
            ("support", Some(body)) =>
            {
                let support = crate::weight::unit_value((body - weight).max(0.0), unit);
                match self.lang
                {
                    crate::i18n::Lang::Zh => format!("体重 {body}kg · 支撑 {support}"),
                    crate::i18n::Lang::En => format!("{body}kg body · {support} assisted"),
                }
            },
            _ => crate::weight::unit_value(weight, unit),
        }
    }

    pub fn plan_line(&self, item: &crate::model::TodayItem, body: Option<f64>) -> String
    {
        let weight = item.plan_weight.unwrap_or_else(|| {
            if item.default_mode == "support"
            {
                body.unwrap_or_default()
            }
            else
            {
                0.0
            }
        });
        let observed = self.observed_label(
            &item.default_mode,
            weight,
            item.bar_weight,
            body,
            &item.default_unit,
        );
        let field = |value: Option<i64>| value.map_or_else(|| "-".into(), |n| n.to_string());
        format!(
            "{}*{} · {observed}",
            field(item.plan_sets),
            field(item.plan_reps)
        )
    }

    pub fn volume(&self, sets: i64, reps: i64, weight: f64) -> String
    {
        if weight > 0.0
        {
            format!("{sets}*{reps} @ {weight:.1} {}", self.kg)
        }
        else
        {
            format!("{sets}*{reps}")
        }
    }

    pub fn days_ago(&self, days: i64) -> String
    {
        match (self.lang, days)
        {
            (_, 0) => self.today.to_string(),
            (crate::i18n::Lang::Zh, _) => format!("{days} 天前"),
            (crate::i18n::Lang::En, 1) => "Yesterday".into(),
            (crate::i18n::Lang::En, _) => format!("{days} days ago"),
        }
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn localized_load_and_rest_labels()
    {
        let zh = super::common(crate::i18n::Lang::Zh);
        let en = super::common(crate::i18n::Lang::En);
        assert_eq!(
            zh.observed_label("bar", 85.0, 20.0, None, "kg"),
            "杆 20kg · 单侧 32.5kg"
        );
        assert_eq!(
            en.observed_label("bar", 65.36, 20.0, None, "lb"),
            "20kg bar · 50lb per side"
        );
        assert_eq!(
            zh.observed_label("support", 58.0, 0.0, Some(70.0), "kg"),
            "体重 70kg · 支撑 12kg"
        );
        assert_eq!(en.observed_label("support", 58.0, 0.0, None, "kg"), "58kg");
        assert_eq!(zh.rest_time(Some(90)), "休息 90 秒");
        assert_eq!(en.rest_time(Some(90)), "Rest 90s");
    }
}
