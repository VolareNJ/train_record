#[derive(Debug, Clone, Default)]
pub struct State
{
    pub data: Option<crate::model::Today>,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(Result<crate::model::Today, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.today.loading = true;
            app.today.error = None;
            let api = app.api.clone();
            iced::Task::perform(async move { api.today().await }, |result| {
                crate::app::Message::Today(Message::Loaded(result))
            })
        },
        Message::Loaded(result) => match result
        {
            Ok(today) =>
            {
                app.today.loading = false;
                app.today.error = None;
                app.today.data = Some(today);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.today.loading = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.today.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::today::text(app.lang);
    let common = crate::copy::common(app.lang);
    if app.today.loading && app.today.data.is_none()
    {
        return crate::ui::loading(common.loading);
    }
    if let Some(error) = &app.today.error
        && app.today.data.is_none()
    {
        return crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Today(Message::Refresh),
            )),
        );
    }
    let Some(today) = &app.today.data
    else
    {
        return crate::ui::empty_card(
            text.plan_missing,
            text.plan_missing_hint,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Today(Message::Refresh),
            )),
        );
    };

    let Some(phase) = &today.phase
    else
    {
        return crate::ui::welcome(
            app,
            text.phase_missing,
            text.phase_missing_hint,
            crate::ui::primary_button(
                text.manage_phase,
                crate::app::Message::Tab(crate::app::Tab::Training),
            ),
        );
    };

    let mut summary = iced::widget::column![
        iced::widget::row![
            crate::icon::Icon::Calendar.draw(17, crate::style::PRIMARY),
            iced::widget::text(today.date.as_str())
                .size(15)
                .color(crate::style::PRIMARY_LIGHT)
                .width(iced::Length::Fill),
            crate::ui::badge(common.days_text(phase.days), crate::style::PRIMARY_LIGHT),
        ]
        .align_y(iced::Alignment::Center)
        .spacing(8),
        crate::ui::navigation::title(&phase.name, if app.is_compact() { 22 } else { 26 }),
    ]
    .spacing(14);

    let Some(plan) = &today.plan
    else
    {
        return crate::ui::split(
            app,
            crate::ui::hero_card(summary),
            crate::ui::empty_card(
                text.plan_missing,
                text.plan_missing_hint,
                Some(crate::ui::create_button(
                    text.create_plan,
                    crate::app::Message::OpenNewPlan(phase.id, phase.name.clone()),
                )),
            ),
        );
    };

    if !plan.items.is_empty()
    {
        let completed = plan
            .items
            .iter()
            .filter(|item| {
                item.last_record
                    .as_ref()
                    .is_some_and(|record| record.completed && record.record_date == today.date)
            })
            .count();
        let total = plan.items.len();
        summary = summary.push(
            iced::widget::column![
                iced::widget::row![
                    iced::widget::text(text.progress)
                        .size(14)
                        .color(crate::style::MUTED)
                        .width(iced::Length::Fill),
                    iced::widget::text(completed)
                        .font(crate::style::bold())
                        .size(21)
                        .color(crate::style::PRIMARY),
                    iced::widget::text("/").size(16).color(crate::style::SUBTLE),
                    iced::widget::text(total)
                        .font(crate::style::bold())
                        .size(16),
                ]
                .spacing(6)
                .align_y(iced::Alignment::Center),
                iced::widget::progress_bar(0.0..=total as f32, completed as f32)
                    .girth(7)
                    .style(|_| iced::widget::progress_bar::Style {
                        background: crate::style::BORDER.into(),
                        bar: crate::style::PRIMARY.into(),
                        border: iced::border::rounded(4),
                    }),
            ]
            .spacing(8),
        );
    }
    let mut overview = iced::widget::column![crate::ui::hero_card(summary)].spacing(12);
    if !plan.note.trim().is_empty()
    {
        overview = overview.push(crate::ui::card(
            iced::widget::column![
                crate::ui::muted(text.plan_note),
                iced::widget::text(plan.note.as_str())
                    .size(15)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            ]
            .spacing(6),
        ));
    }

    let mut content = iced::widget::column![crate::ui::section_header_with_action(
        text.today_plan,
        crate::ui::secondary_button(
            text.manage_plan,
            crate::app::Message::OpenPlans(phase.id, phase.name.clone()),
        ),
    )]
    .spacing(12);

    let mut groups: Vec<(&str, Vec<&crate::model::TodayItem>)> =
        Vec::with_capacity(crate::weight::BODY_PARTS.len());
    for item in &plan.items
    {
        match groups.iter_mut().find(|(part, _)| *part == item.body_part)
        {
            Some((_, items)) => items.push(item),
            None => groups.push((&item.body_part, vec![item])),
        }
    }
    groups.sort_by_key(|(part, _)| crate::weight::part_rank(part));

    for (part, items) in groups
    {
        content = content.push(crate::ui::group_label(crate::i18n::part_label(
            app.lang, part,
        )));
        for item in items
        {
            let status = match item
                .last_record
                .as_ref()
                .filter(|record| record.record_date == today.date)
            {
                Some(record) if record.completed => iced::widget::row![
                    crate::icon::Icon::Check.draw(17, crate::style::SUCCESS),
                    iced::widget::text(text.trained)
                        .size(13)
                        .color(crate::style::SUCCESS)
                ]
                .align_y(iced::Alignment::Center)
                .spacing(3)
                .into(),
                Some(_) => crate::ui::badge(text.draft, crate::style::WARN),
                None => crate::ui::badge(text.untrained, crate::style::MUTED),
            };
            let observed = item
                .plan_weight
                .map(|weight| {
                    common.observed_label(
                        &item.default_mode,
                        weight,
                        item.bar_weight,
                        app.user.as_ref().and_then(|user| user.body_weight),
                        &item.default_unit,
                    )
                })
                .unwrap_or_else(|| common.not_set.to_string());
            let plan_line = format!(
                "{} {}  {}",
                common.plan,
                common.sets_reps(item.plan_sets, item.plan_reps),
                observed
            );
            let mut body = iced::widget::column![
                iced::widget::row![
                    iced::widget::text(item.exercise_name.as_str())
                        .size(17)
                        .font(crate::style::bold())
                        .color(crate::style::TEXT)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .width(iced::Length::Fill),
                    status,
                    crate::icon::Icon::Next.draw(16, crate::style::SUBTLE),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
                iced::widget::text(plan_line)
                    .size(14)
                    .color(crate::style::MUTED),
            ]
            .spacing(8);
            match &item.last_record
            {
                Some(record) =>
                {
                    let is_today = record.record_date == today.date;
                    let label = if is_today
                    {
                        common.today
                    }
                    else
                    {
                        text.last_record
                    };
                    let volume = common.volume(record.sets, record.reps, record.weight);
                    let feeling = record.feeling.trim();
                    let separator = if feeling.is_empty() { "" } else { " · " };
                    body = body.push(
                        iced::widget::text(format!("{label} {volume}{separator}{feeling}"))
                            .size(14)
                            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                            .color(crate::style::TEXT),
                    );
                    if !record.strategy.trim().is_empty()
                    {
                        body = body.push(
                            iced::widget::text(format!(
                                "{}: {}",
                                if is_today
                                {
                                    common.strategy
                                }
                                else
                                {
                                    text.strategy_hint
                                },
                                record.strategy
                            ))
                            .size(14)
                            .color(crate::style::WARN),
                        );
                    }
                },
                None =>
                {
                    body = body.push(
                        iced::widget::text(text.no_last)
                            .size(13)
                            .color(crate::style::SUBTLE),
                    );
                },
            }
            content = content.push(
                iced::widget::button(body)
                    .width(iced::Length::Fill)
                    .padding(15)
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenRecord(plan.id, item.id)),
            );
        }
    }

    content = content.push(crate::ui::centered(crate::ui::muted(
        if plan.items.is_empty()
        {
            crate::copy::plan::text(app.lang).no_items
        }
        else
        {
            text.tap_to_log
        },
    )));
    crate::ui::split(app, overview, content)
}
