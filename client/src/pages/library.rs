#[derive(Debug, Clone, Default)]
pub struct State
{
    pub items: Vec<crate::model::Exercise>,
    pub filter: Option<String>,
    pub loading: bool,
    pub error: Option<String>,
    pub confirm_delete: Option<i64>,
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Filter(String),
    Loaded(Result<Vec<crate::model::Exercise>, crate::api::ApiError>),
    New,
    Edit(i64),
    Detail(i64),
    Delete(i64),
    DeleteConfirmed(i64),
    DeleteCancel,
    Deleted(Result<serde_json::Value, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.library.loading = true;
            app.library.error = None;
            let api = app.api.clone();
            iced::Task::perform(async move { api.exercises(None).await }, |result| {
                crate::app::Message::Library(Message::Loaded(result))
            })
        },
        Message::Filter(label) =>
        {
            app.library.filter = (label != crate::copy::plan::text(app.lang).all_parts)
                .then(|| crate::i18n::part_code(app.lang, &label));
            app.library.confirm_delete = None;
            iced::Task::none()
        },
        Message::Loaded(result) => match result
        {
            Ok(items) =>
            {
                app.library.loading = false;
                app.library.error = None;
                for filter in [&mut app.library.filter, &mut app.history.exercise_filter]
                {
                    if let Some(part) = filter
                        && !items.iter().any(|item| item.body_part == *part)
                    {
                        *filter = None;
                    }
                }
                app.library.items = items;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.library.loading = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.library.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::New =>
        {
            app.exercise_form = crate::pages::exercise_form::State::new();
            app.route = crate::app::Nav::ExerciseForm;
            iced::Task::none()
        },
        Message::Edit(id) =>
        {
            if let Some(exercise) = app.library.items.iter().find(|item| item.id == id)
            {
                app.exercise_form = crate::pages::exercise_form::State::from_exercise(exercise);
                app.route = crate::app::Nav::ExerciseForm;
                return super::stats::load(app, id);
            }
            iced::Task::none()
        },
        Message::Detail(id) =>
        {
            app.route = crate::app::Nav::ExerciseDetail;
            super::stats::load(app, id)
        },
        Message::Delete(id) =>
        {
            app.library.confirm_delete = Some(id);
            iced::Task::none()
        },
        Message::DeleteConfirmed(id) =>
        {
            let api = app.api.clone();
            iced::Task::perform(async move { api.exercise_delete(id).await }, |result| {
                crate::app::Message::Library(Message::Deleted(result))
            })
        },
        Message::DeleteCancel =>
        {
            app.library.confirm_delete = None;
            iced::Task::none()
        },
        Message::Deleted(result) => match result
        {
            Ok(_) =>
            {
                app.library.confirm_delete = None;
                app.library.filter = None;
                app.toast = Some(crate::copy::common(app.lang).saved.to_string());
                update(app, Message::Refresh)
            },
            Err(error) => crate::app::report_error(app, error),
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::library::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    let create = crate::ui::create_button(
        text.new_exercise,
        crate::app::Message::Library(Message::New),
    );
    if app.library.items.is_empty() && !app.library.loading && app.library.error.is_none()
    {
        return crate::ui::welcome(app, text.empty, text.tip, create);
    }
    let filter = crate::ui::exercises::filter(
        app.lang,
        &app.library.items,
        app.library.filter.as_deref(),
        |label| crate::app::Message::Library(Message::Filter(label)),
    );
    content = content.push(
        iced::widget::row![
            iced::widget::container(filter).width(iced::Length::Fill),
            iced::widget::container(create)
                .width(iced::Length::Fill)
                .max_width(205),
        ]
        .spacing(10)
        .align_y(iced::Alignment::End),
    );

    if app.library.loading
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.library.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Library(Message::Refresh),
            )),
        ));
    }
    let mut exercises = app
        .library
        .items
        .iter()
        .filter(|exercise| {
            app.library
                .filter
                .as_deref()
                .is_none_or(|part| exercise.body_part == part)
        })
        .peekable();
    if exercises.peek().is_none() && !app.library.loading && app.library.error.is_none()
    {
        content = content.push(crate::ui::muted(text.no_matches));
    }
    let mut cards = crate::ui::cards(app);
    let today = crate::platform::day_number(&crate::platform::today());
    for exercise in exercises
    {
        let best = match exercise.best_1rm
        {
            Some(value) => iced::widget::text(format!("{value:.1} {}", common.kg))
                .size(20)
                .color(crate::style::PRIMARY),
            None => iced::widget::text(common.not_set)
                .size(15)
                .color(crate::style::MUTED),
        };
        let last = exercise
            .last_record_date
            .as_deref()
            .unwrap_or(text.untrained);
        let part = crate::i18n::part_label(app.lang, &exercise.body_part);
        let days_text = exercise
            .last_record_date
            .as_deref()
            .and_then(crate::platform::day_number)
            .zip(today)
            .map(|(day, now)| common.days_ago(now - day))
            .unwrap_or_default();
        let mode = crate::i18n::mode_label(app.lang, &exercise.default_mode);
        let mode_text = if exercise.default_mode == "bar"
        {
            format!("{mode} {}kg", exercise.bar_weight)
        }
        else
        {
            mode
        };
        let defaults_text = format!("{}*{}", exercise.default_sets, exercise.default_reps);
        let mut card = iced::widget::column![
            iced::widget::row![
                iced::widget::button(
                    iced::widget::text(exercise.name.as_str())
                        .size(18)
                        .font(crate::style::bold())
                        .color(crate::style::TEXT)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                )
                .style(crate::style::ghost_button)
                .padding(0)
                .on_press(crate::app::Message::Library(Message::Detail(exercise.id)))
                .width(iced::Length::Fill),
                crate::ui::badge(part, crate::style::PRIMARY_LIGHT),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            iced::widget::row![
                iced::widget::column![
                    iced::widget::text(text.best)
                        .size(13)
                        .color(crate::style::SUBTLE),
                    best.font(crate::style::bold()),
                ]
                .spacing(4),
                iced::widget::space().width(iced::Length::Fill),
                iced::widget::column![
                    iced::widget::text(text.last)
                        .size(13)
                        .color(crate::style::SUBTLE),
                    iced::widget::text(last).size(15).color(crate::style::TEXT),
                ]
                .extend((!days_text.is_empty()).then(|| crate::ui::muted(days_text)))
                .spacing(4)
                .align_x(iced::Alignment::End),
            ]
            .align_y(iced::Alignment::End),
            iced::widget::row![
                crate::ui::badge(defaults_text, crate::style::PRIMARY_LIGHT),
                crate::ui::muted(mode_text),
            ]
            .align_y(iced::Alignment::Center)
            .spacing(8),
            crate::ui::action_row([
                iced::widget::button(crate::ui::centered(
                    iced::widget::row![
                        crate::icon::Icon::Chart.draw(17, crate::style::PRIMARY),
                        iced::widget::text(text.detail)
                            .size(14)
                            .color(crate::style::PRIMARY_LIGHT),
                    ]
                    .align_y(iced::Alignment::Center)
                    .spacing(6)
                    .height(44),
                ))
                .padding([0, 8])
                .style(crate::style::secondary_button)
                .on_press(crate::app::Message::Library(Message::Detail(exercise.id)))
                .into(),
                crate::ui::secondary_button(
                    common.edit,
                    crate::app::Message::Library(Message::Edit(exercise.id)),
                ),
                crate::ui::danger_outline_button(
                    common.delete,
                    crate::app::Message::Library(Message::Delete(exercise.id)),
                ),
            ]),
        ]
        .spacing(10);
        if app.library.confirm_delete == Some(exercise.id)
        {
            card = card.push(
                iced::widget::column![
                    iced::widget::text(text.delete_confirm)
                        .size(12)
                        .color(crate::style::DANGER),
                    crate::ui::action_row([
                        crate::ui::danger_button(
                            common.yes,
                            crate::app::Message::Library(Message::DeleteConfirmed(exercise.id)),
                        ),
                        crate::ui::secondary_button(
                            common.no,
                            crate::app::Message::Library(Message::DeleteCancel),
                        ),
                    ]),
                ]
                .spacing(6),
            );
        }
        cards = cards.push(crate::ui::card(card));
    }

    content.push(cards).into()
}
