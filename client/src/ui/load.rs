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
        text.raw_value,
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
    let total = load
        .actual
        .map(|kg| kg.to_string())
        .unwrap_or_else(|| "—".into());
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
                iced::widget::text(total)
                    .size(20)
                    .font(crate::style::bold())
                    .color(crate::style::PRIMARY_LIGHT),
            ]
            .align_y(iced::Alignment::Center)
        ),
    ]
    .spacing(10)
    .into()
}
