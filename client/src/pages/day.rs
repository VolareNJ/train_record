#[derive(Debug, Clone, Default)]
pub struct State
{
    pub date: String,
    pub records: Vec<crate::model::DayRecord>,
    pub fetch: super::Fetch,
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
            app.day.error = None;
            let api = app.api.clone();
            let date = app.day.date.clone();
            let task = iced::Task::perform(
                async move {
                    let result = api.history_day(&date).await;
                    (date, result)
                },
                |(date, result)| crate::app::Message::Day(Message::Loaded(date, result)),
            );
            app.day.fetch.start(task)
        },
        Message::Loaded(date, _) if date != app.day.date => iced::Task::none(),
        Message::Loaded(_, result) => match result
        {
            Ok(mut records) =>
            {
                app.day.fetch.finish();
                app.day.error = None;
                records.sort_by(|a, b| {
                    crate::weight::part_rank(&a.body_part)
                        .cmp(&crate::weight::part_rank(&b.body_part))
                        .then_with(|| a.body_part.cmp(&b.body_part))
                });
                app.day.records = records;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.day.fetch.finish();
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
    let mut date = iced::widget::row![
        iced::widget::text(app.day.date.as_str())
            .size(18)
            .font(crate::style::bold())
            .width(iced::Length::Fill)
            .color(crate::style::TEXT),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(6);
    if !app.day.records.is_empty()
    {
        let completed = app
            .day
            .records
            .iter()
            .filter(|record| record.completed)
            .count();
        let drafts = app.day.records.len() - completed;
        date = date.push(crate::ui::badge(
            format!("{} {completed}", common.completed),
            crate::style::SUCCESS,
        ));
        if drafts > 0
        {
            date = date.push(crate::ui::badge(
                format!("{} {drafts}", text.draft),
                crate::style::WARN,
            ));
        }
    }
    content = content.push(date);
    if app.day.fetch.pending()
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
    else if app.day.records.is_empty() && !app.day.fetch.pending()
    {
        content = content.push(crate::ui::muted(text.no_records));
    }
    for records in app.day.records.chunk_by(|a, b| a.body_part == b.body_part)
    {
        content = content.push(crate::ui::group_label(crate::i18n::part_label(
            app.lang,
            &records[0].body_part,
        )));
        let mut cards = crate::ui::cards(app);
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
                            common.completed
                        }
                        else
                        {
                            text.draft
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
            cards = cards.push(
                iced::widget::button(body)
                    .width(iced::Length::Fill)
                    .padding(14)
                    .style(crate::style::list_button)
                    .on_press_with(move || {
                        crate::app::Message::OpenStats(
                            record.exercise_id,
                            record.exercise_name.clone(),
                        )
                    }),
            );
        }
        content = content.push(cards);
    }
    crate::ui::detail_page(
        app,
        text.day_title,
        crate::app::Nav::Home(app.tab),
        content.into(),
    )
}
