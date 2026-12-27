#[derive(Debug, Clone, Default)]
pub struct State
{
    pub date: String,
    pub records: Vec<crate::model::DayRecord>,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(
        String,
        Result<Vec<crate::model::DayRecord>, crate::api::ApiError>,
    ),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.day.loading = true;
            app.day.error = None;
            let api = app.api.clone();
            let date = app.day.date.clone();
            iced::Task::perform(
                async move {
                    let result = api.history_day(&date).await;
                    (date, result)
                },
                |(date, result)| crate::app::Message::Day(Message::Loaded(date, result)),
            )
        },
        Message::Loaded(date, _) if date != app.day.date => iced::Task::none(),
        Message::Loaded(_, result) => match result
        {
            Ok(records) =>
            {
                app.day.loading = false;
                app.day.error = None;
                app.day.records = records;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.day.loading = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.day.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::history::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    content = content.push(
        iced::widget::text(app.day.date.as_str())
            .size(18)
            .font(crate::style::bold())
            .color(crate::style::TEXT),
    );
    if app.day.loading
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.day.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Day(Message::Refresh),
            )),
        ));
    }
    if app.day.records.is_empty() && !app.day.loading
    {
        content = content.push(crate::ui::muted(text.no_records));
    }
    let mut groups: Vec<(&str, Vec<&crate::model::DayRecord>)> = Vec::new();
    for record in &app.day.records
    {
        match groups
            .iter_mut()
            .find(|(part, _)| *part == record.body_part)
        {
            Some((_, records)) => records.push(record),
            None => groups.push((&record.body_part, vec![record])),
        }
    }
    groups.sort_by_key(|(part, _)| crate::weight::part_rank(part));

    for (part, records) in groups
    {
        content = content.push(crate::ui::group_label(crate::i18n::part_label(
            app.lang, part,
        )));
        for record in records
        {
            let observed = common.observed_label(
                &record.mode,
                record.weight,
                record.bar_weight,
                app.user.as_ref().and_then(|user| user.body_weight),
                &record.unit,
            );
            let body = iced::widget::column![
                iced::widget::row![
                    iced::widget::text(record.exercise_name.as_str())
                        .size(17)
                        .font(crate::style::bold())
                        .color(crate::style::TEXT)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .width(iced::Length::Fill),
                    crate::ui::badge(
                        if record.completed
                        {
                            crate::copy::common(app.lang).completed
                        }
                        else
                        {
                            crate::copy::common(app.lang).logged
                        },
                        if record.completed
                        {
                            crate::style::SUCCESS
                        }
                        else
                        {
                            crate::style::WARN
                        },
                    ),
                    crate::icon::Icon::Next.draw(16, crate::style::SUBTLE),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
                iced::widget::text(observed)
                    .size(14)
                    .color(crate::style::TEXT),
                iced::widget::text(common.volume(record.sets, record.reps, record.weight))
                    .size(13)
                    .color(crate::style::MUTED),
                iced::widget::text(format!(
                    "{}  {}",
                    crate::copy::stats::rm_label(1, record.one_rm),
                    common.rest_time(Some(record.rest))
                ))
                .size(13)
                .color(crate::style::MUTED),
            ]
            .extend(crate::ui::notes(
                &common,
                &record.feeling,
                &record.strategy,
                &record.key_points,
            ))
            .spacing(8);
            content = content.push(
                iced::widget::button(body)
                    .width(iced::Length::Fill)
                    .padding(14)
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenStats(
                        record.exercise_id,
                        record.exercise_name.clone(),
                    )),
            );
        }
    }
    crate::ui::detail_page(
        app,
        text.day_title,
        crate::app::Nav::Home(crate::app::Tab::History),
        content.into(),
    )
}
