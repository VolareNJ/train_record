// 重量展示的纯函数：实际总重（kg）→ 观测强度文本。
// 与 server/src/handlers/record.rs::mode_display 及
// server/static/weight_converter.js 的逆换算保持一致。

pub const BODY_PARTS: [&str; 6] = ["腿", "背", "胸", "核心", "手臂", "肩"];

const KG_PER_LB: f64 = 0.4536;

#[derive(Debug, Clone, Default)]
pub struct Load
{
    pub mode: String,
    pub unit: String,
    pub bar: f64,
    pub body: String,
    default_body: Option<f64>,
    pub observed: String,
    pub actual: Option<f64>,
}

#[derive(Debug, Clone)]
pub enum Change
{
    Mode(String),
    Unit(String),
    Bar(f64),
    Body(String),
    Observed(String),
}

fn half(value: f64) -> f64
{
    (value * 2.0).round() / 2.0
}

fn number(value: &str) -> Option<f64>
{
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v >= 0.0)
}

impl Load
{
    pub fn new(mode: &str, unit: &str, bar: f64, body: Option<f64>, actual: Option<f64>) -> Self
    {
        let mut load = Self {
            mode: mode.into(),
            unit: unit.into(),
            bar,
            body: body.map(|value| value.to_string()).unwrap_or_default(),
            default_body: body,
            observed: String::new(),
            actual,
        };
        if let Some(kg) = actual
        {
            let observed = match mode
            {
                "bar" => (kg - bar) / 2.0,
                "support" => load.body_kg() - kg,
                _ => kg,
            };
            load.observed = half(observed.max(0.0) / load.factor()).to_string();
        }
        load
    }

    fn factor(&self) -> f64
    {
        if self.unit == "lb" { KG_PER_LB } else { 1.0 }
    }

    fn body_kg(&self) -> f64
    {
        number(&self.body).or(self.default_body).unwrap_or(70.0)
    }

    fn converted(&self) -> Option<f64>
    {
        if self.mode == "support" && !self.body.trim().is_empty() && number(&self.body).is_none()
        {
            return None;
        }
        number(&self.observed)
            .map(|value| value * self.factor())
            .map(|kg| {
                half(match self.mode.as_str()
                {
                    "bar" => self.bar + kg * 2.0,
                    "support" => (self.body_kg() - kg).max(0.0),
                    _ => kg,
                })
            })
            .filter(|kg| kg.is_finite())
    }

    pub fn recalculate(&mut self)
    {
        if let Some(value) = self.converted()
        {
            self.actual = Some(value);
        }
    }

    pub fn valid(&self) -> bool
    {
        self.observed.trim().is_empty() || self.converted().is_some()
    }

    pub fn update(&mut self, change: Change)
    {
        match change
        {
            Change::Mode(value) => self.mode = value,
            Change::Unit(value) => self.unit = value,
            Change::Bar(value) => self.bar = value,
            Change::Body(value) => self.body = value,
            Change::Observed(value) => self.observed = value,
        }
        self.recalculate();
    }
}

pub fn unit_value(kg: f64, unit: &str) -> String
{
    if unit == "lb"
    {
        format!("{:.0}lb", (kg / KG_PER_LB).round())
    }
    else
    {
        let kg = (kg * 100.0).round() / 100.0;
        format!("{kg}kg")
    }
}

pub fn part_rank(part: &str) -> usize
{
    BODY_PARTS
        .iter()
        .position(|item| *item == part)
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests
{
    #[test]
    fn observed_label_limits_fractional_noise_without_padding()
    {
        assert_eq!(super::unit_value(60.0, "kg"), "60kg");
        assert_eq!(super::unit_value(21.25, "kg"), "21.25kg");
        assert_eq!(super::unit_value(50.78213964070149, "kg"), "50.78kg");
    }

    #[test]
    fn observed_load_tracks_mode_unit_bar_and_body()
    {
        let mut load = super::Load::new("bar", "kg", 20.0, Some(90.0), Some(80.0));
        assert_eq!(load.observed, "30");
        load.update(super::Change::Observed("45".into()));
        assert_eq!(load.actual, Some(110.0));
        load.update(super::Change::Unit("lb".into()));
        assert_eq!(load.actual, Some(61.0));
        load.update(super::Change::Bar(11.3));
        assert_eq!(load.actual, Some(52.0));
        load.update(super::Change::Bar(0.0));
        assert_eq!(load.actual, Some(41.0));
        load.update(super::Change::Mode("std".into()));
        assert_eq!(load.actual, Some(20.5));
        load.update(super::Change::Mode("support".into()));
        assert_eq!(load.actual, Some(69.5));
        load.update(super::Change::Body("15".into()));
        assert_eq!(load.actual, Some(0.0));
        load.update(super::Change::Body(String::new()));
        assert_eq!(load.actual, Some(69.5));
    }

    #[test]
    fn empty_observation_is_not_zero_and_opening_a_plan_preserves_precision()
    {
        let mut load = super::Load::new("bar", "kg", 11.3, None, Some(62.26));
        assert_eq!(load.observed, "25.5");
        assert_eq!(load.actual, Some(62.26));
        load.update(super::Change::Observed("x".into()));
        assert!(!load.valid());
        load.update(super::Change::Observed(String::new()));
        assert!(load.valid());
        assert_eq!(load.actual, Some(62.26));
        load.update(super::Change::Observed("0".into()));
        assert_eq!(load.actual, Some(11.5));
        for value in ["-1", "bad", "NaN", "inf"]
        {
            load.update(super::Change::Observed(value.into()));
            assert!(!load.valid());
        }
        let mut assisted = super::Load::new("support", "kg", 0.0, None, None);
        assert_eq!(assisted.actual, None);
        assisted.update(super::Change::Observed("15".into()));
        assert_eq!(assisted.actual, Some(55.0));
        assisted.update(super::Change::Body("80".into()));
        assert_eq!(assisted.actual, Some(65.0));
    }
}
