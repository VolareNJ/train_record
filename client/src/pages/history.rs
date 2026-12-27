#[derive(Debug, Clone)]
pub struct State
{
    pub year: i32,
    pub month: u32,
    pub calendar: Option<crate::model::Calendar>,
    pub loading: bool,
    pub error: Option<String>,
    pub exercise_filter: Option<String>,
}

impl State
{
    pub fn new() -> Self
    {
        let (year, month) = crate::platform::current_month();
        Self {
            year,
            month,
            calendar: None,
            loading: false,
            error: None,
            exercise_filter: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Prev,
    Next,
    Year(i32),
    Month(u32),
    Filter(String),
    Loaded(
        i32,
        u32,
        Result<crate::model::Calendar, crate::api::ApiError>,
    ),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.history.loading = true;
            app.history.error = None;
            let api = app.api.clone();
            let year = app.history.year;
            let month = app.history.month;
            iced::Task::perform(
                async move { api.calendar(year, month).await },
                move |result| crate::app::Message::History(Message::Loaded(year, month, result)),
            )
        },
        Message::Prev =>
        {
            let (year, month) =
                crate::platform::shift_month(app.history.year, app.history.month, -1);
            app.history.year = year;
            app.history.month = month;
            app.history.calendar = None;
            update(app, Message::Refresh)
        },
        Message::Next =>
        {
            let (year, month) =
                crate::platform::shift_month(app.history.year, app.history.month, 1);
            app.history.year = year;
            app.history.month = month;
            app.history.calendar = None;
            update(app, Message::Refresh)
        },
        Message::Year(year) =>
        {
            app.history.year = year;
            app.history.calendar = None;
            update(app, Message::Refresh)
        },
        Message::Month(month) =>
        {
            app.history.month = month;
            app.history.calendar = None;
            update(app, Message::Refresh)
        },
        Message::Filter(value) =>
        {
            let text = crate::copy::plan::text(app.lang);
            app.history.exercise_filter = if value == text.all_parts
            {
                None
            }
            else
            {
                Some(crate::i18n::part_code(app.lang, &value))
            };
            iced::Task::none()
        },
        Message::Loaded(year, month, _)
            if (year, month) != (app.history.year, app.history.month) =>
        {
            iced::Task::none()
        },
        Message::Loaded(_, _, result) => match result
        {
            Ok(calendar) =>
            {
                app.history.loading = false;
                app.history.error = None;
                app.history.calendar = Some(calendar);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.history.loading = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.history.error = Some(error.to_string());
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

    let current_year = app.history.year;
    if app
        .history
        .calendar
        .as_ref()
        .is_some_and(|calendar| calendar.training_years.is_empty())
    {
        return crate::ui::welcome(
            app,
            text.empty,
            "",
            crate::ui::primary_button(
                crate::copy::settings::text(app.lang).workout,
                crate::app::Message::Tab(crate::app::Tab::Today),
            ),
        );
    }
    let mut month = iced::widget::column![crate::ui::calendar::header(
        app.lang,
        current_year,
        app.history.month,
        crate::app::Message::History(Message::Prev),
        crate::app::Message::History(Message::Next),
    )]
    .spacing(8);
    if let Some(calendar) = &app.history.calendar
    {
        month = month.push(crate::ui::calendar::month(
            app.lang,
            current_year,
            app.history.month,
            |date| {
                calendar
                    .train_days
                    .contains(&date)
                    .then_some(crate::app::Message::OpenDay(date))
            },
        ));
    }
    content = content.push(crate::ui::card(
        month
            .push(crate::ui::horizontal_divider())
            .push(crate::ui::calendar::period(
                app.lang,
                current_year,
                app.history.month,
                app.history
                    .calendar
                    .iter()
                    .flat_map(|cal| cal.training_years.iter().copied()),
                |year| crate::app::Message::History(Message::Year(year)),
                |month| crate::app::Message::History(Message::Month(month)),
            )),
    ));

    if app.history.loading
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.history.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::History(Message::Refresh),
            )),
        ));
    }

    if let Some(calendar) = &app.history.calendar
    {
        if calendar.train_days.is_empty()
        {
            content = content.push(
                iced::widget::container(
                    iced::widget::text(text.no_training)
                        .size(12)
                        .color(crate::style::SUBTLE),
                )
                .width(iced::Length::Fill)
                .center_x(iced::Length::Fill),
            );
        }
        else
        {
            content = content.push(
                iced::widget::row![
                    crate::ui::section_title(text.training_days),
                    crate::ui::badge(calendar.train_days.len(), crate::style::PRIMARY_LIGHT),
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
            );
            let mut list = iced::widget::column![].spacing(8);
            for date in calendar.train_days.iter().rev()
            {
                list = list.push(
                    iced::widget::button(
                        iced::widget::row![
                            crate::icon::Icon::Calendar.draw(17, crate::style::SUCCESS),
                            iced::widget::text(date.as_str())
                                .size(15)
                                .font(crate::style::medium())
                                .color(crate::style::TEXT)
                                .width(iced::Length::Fill),
                            crate::icon::Icon::Next.draw(17, crate::style::SUBTLE),
                        ]
                        .spacing(10)
                        .align_y(iced::Alignment::Center),
                    )
                    .width(iced::Length::Fill)
                    .padding([13, 14])
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenDay(date.clone())),
                );
            }
            content = content.push(list);
        }
    }

    let calendar = content;
    let mut content = iced::widget::column![].spacing(14);
    content = content.push(crate::ui::section_title(text.by_exercise));
    content = content.push(crate::ui::exercises::filter(
        app.lang,
        &app.library.items,
        app.history.exercise_filter.as_deref(),
        |value| crate::app::Message::History(Message::Filter(value)),
    ));
    if app.library.items.is_empty()
    {
        content = content.push(crate::ui::muted(text.no_exercises));
    }
    else
    {
        let mut list = iced::widget::column![].spacing(8);
        for exercise in &app.library.items
        {
            if app
                .history
                .exercise_filter
                .as_deref()
                .is_some_and(|part| part != exercise.body_part)
            {
                continue;
            }
            list = list.push(
                iced::widget::button(
                    iced::widget::row![
                        iced::widget::column![
                            iced::widget::text(exercise.name.as_str())
                                .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                                .size(16)
                                .font(crate::style::bold())
                                .color(crate::style::TEXT),
                            iced::widget::text(crate::i18n::part_label(
                                app.lang,
                                &exercise.body_part
                            ))
                            .size(13)
                            .color(crate::style::SUBTLE),
                        ]
                        .spacing(3)
                        .width(iced::Length::Fill),
                        iced::widget::column![
                            iced::widget::text(
                                exercise
                                    .last_record_date
                                    .as_deref()
                                    .unwrap_or(common.not_set)
                            )
                            .size(13)
                            .color(crate::style::MUTED),
                            crate::icon::Icon::Next.draw(17, crate::style::SUBTLE),
                        ]
                        .spacing(2)
                        .align_x(iced::Alignment::End),
                    ]
                    .align_y(iced::Alignment::Center),
                )
                .width(iced::Length::Fill)
                .padding([13, 14])
                .style(crate::style::list_button)
                .on_press(crate::app::Message::OpenStats(
                    exercise.id,
                    exercise.name.clone(),
                )),
            );
        }
        content = content.push(list);
    }

    crate::ui::split(app, calendar, content)
}
