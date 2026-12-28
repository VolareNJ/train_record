pub fn fields<'a>(
    lang: crate::i18n::Lang,
    load: &'a crate::weight::Load,
    send: impl Fn(crate::weight::Change) -> crate::app::Message + Copy + 'a,
) -> super::El<'a>
{
    let text = crate::copy::record::text(lang);
    let modes = [
        ("bar", text.mode_bar),
        ("support", text.mode_support),
        ("std", text.mode_std),
    ];
    let selected = modes
        .iter()
        .find(|(mode, _)| *mode == load.mode)
        .map(|(_, label)| label.to_string());
    let mode = super::pick_field(
        text.mode,
        modes.iter().map(|(_, label)| label.to_string()).collect(),
        selected,
        move |value| {
            let code = modes
                .iter()
                .find(|(_, label)| *label == value)
                .map_or("std", |(code, _)| *code);
            send(crate::weight::Change::Mode(code.into()))
        },
    );
    let mut config =
        iced::widget::row![iced::widget::container(mode).width(iced::Length::Fill)].spacing(10);
    if load.mode == "bar"
    {
        config = config.push(
            iced::widget::container(super::pick_field(
                text.bar_weight,
                ["20", "11.3", "10", "0"].map(String::from).into(),
                Some(load.bar.to_string()),
                move |value| send(crate::weight::Change::Bar(value.parse().unwrap_or(0.0))),
            ))
            .width(iced::Length::Fill),
        );
    }
    else if load.mode == "support"
    {
        config = config.push(
            super::text_field(
                text.body_weight,
                "70",
                &load.body,
                move |value| send(crate::weight::Change::Body(value)),
                crate::keyboard::Kind::Decimal,
            )
            .width(iced::Length::Fill),
        );
    }
    let observed = super::text_field(
        match load.mode.as_str()
        {
            "bar" => text.plate,
            "support" => text.assistance,
            _ => text.raw_value,
        },
        "0",
        &load.observed,
        move |value| send(crate::weight::Change::Observed(value)),
        crate::keyboard::Kind::Decimal,
    );
    let unit = super::pick_field(
        text.unit,
        ["kg", "lb"].map(String::from).into(),
        Some(load.unit.clone()),
        move |value| send(crate::weight::Change::Unit(value)),
    );
    let valid = load.valid();
    let total = if valid
    {
        load.actual
            .map_or_else(|| iced::widget::text("—"), iced::widget::text)
            .color(crate::style::PRIMARY_LIGHT)
    }
    else
    {
        iced::widget::text(text.invalid_weight).color(crate::style::DANGER)
    };
    iced::widget::column![
        config,
        iced::widget::row![
            observed.width(iced::Length::Fill),
            iced::widget::container(unit).width(95),
        ]
        .spacing(10),
        super::inset_card(
            iced::widget::row![
                iced::widget::text(text.weight_kg)
                    .size(14)
                    .color(crate::style::MUTED)
                    .width(iced::Length::Fill),
                total
                    .size(if valid { 20 } else { 14 })
                    .font(crate::style::bold()),
            ]
            .align_y(iced::Alignment::Center)
        ),
    ]
    .spacing(10)
    .into()
}

fn adjacent(value: &str, delta: i64) -> Option<i64>
{
    let value = value.trim();
    let number = if value.is_empty()
    {
        0
    }
    else
    {
        value.parse::<i64>().ok()?
    };
    if number < 0 || (number == 0 && delta < 0)
    {
        return None;
    }
    number.checked_add(delta).map(|next| next.max(0))
}

pub fn counter<'a>(
    label: &'a str,
    hint: &'a str,
    value: &'a str,
    step: i64,
    change: impl Fn(String) -> crate::app::Message + Copy + 'a,
) -> iced::widget::Column<'a, crate::app::Message>
{
    let adjust = |delta, symbol| {
        let button = iced::widget::button(
            iced::widget::text(symbol)
                .size(if step == 1 { 20 } else { 15 })
                .font(crate::style::bold())
                .width(if step == 1 { 39 } else { 48 })
                .height(46)
                .center(),
        )
        .padding(0)
        .style(crate::style::secondary_button);
        match adjacent(value, delta)
        {
            Some(number) => button.on_press_with(move || change(number.to_string())),
            None => button,
        }
    };
    let input = iced::widget::text_input(hint, value)
        .on_input(change)
        .padding([13, 3])
        .align_x(iced::Alignment::Center)
        .size(16)
        .font(crate::style::bold())
        .style(crate::keyboard::appearance(
            crate::keyboard::Kind::Integer,
            label,
        ));
    iced::widget::column![
        iced::widget::text(label)
            .size(14)
            .color(crate::style::MUTED),
        iced::widget::row![
            adjust(-step, if step == 1 { "−" } else { "−15" }),
            input,
            adjust(step, if step == 1 { "+" } else { "+15" }),
        ]
        .spacing(4),
    ]
    .width(iced::Length::Fill)
    .spacing(6)
}

#[test]
fn counters_preserve_invalid_input_and_never_wrap()
{
    assert_eq!(adjacent(" 8 ", 1), Some(9));
    assert_eq!(adjacent("0", -1), None);
    assert_eq!(adjacent("", 1), Some(1));
    assert_eq!(adjacent("90", 15), Some(105));
    assert_eq!(adjacent("10", -15), Some(0));
    assert_eq!(adjacent("2.5", -1), None);
    assert_eq!(adjacent("-1", 1), None);
    assert_eq!(adjacent("9223372036854775807", 1), None);
}
