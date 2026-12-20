// 重量展示的纯函数：实际总重（kg）→ 观测强度文本。
// 与 server/src/handlers/record.rs::mode_display 及
// server/static/weight_converter.js 的逆换算保持一致。

pub const BODY_PARTS: [&str; 6] = ["腿", "背", "胸", "核心", "手臂", "肩"];

pub fn unit_value(kg: f64, unit: &str) -> String
{
    if unit == "lb"
    {
        format!("{:.0}lb", (kg / 0.4536).round())
    }
    else
    {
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
