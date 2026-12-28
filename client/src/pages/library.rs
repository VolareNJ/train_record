#[derive(Debug, Clone, Default)]
pub struct State
{
    pub items: Vec<crate::model::Exercise>,
    pub browse: crate::ui::exercises::Browse,
    pub fetch: super::Fetch,
    pub error: Option<String>,
    pub confirm_delete: Option<i64>,
    pub deleting: bool,
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Browse(crate::ui::exercises::Change),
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
    if app.library.deleting
        && !matches!(
            message,
            Message::Deleted(_) | Message::Loaded(_) | Message::Browse(_)
        )
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Refresh =>
        {
            app.library.error = None;
            app.library.confirm_delete = None;
            let api = app.api.clone();
            let task = iced::Task::perform(async move { api.exercises(None).await }, |result| {
                crate::app::Message::Library(Message::Loaded(result))
            });
            app.library.fetch.start(task)
        },
        Message::Browse(change) =>
        {
            if !matches!(&change, crate::ui::exercises::Change::More) && !app.library.deleting
            {
                app.library.confirm_delete = None;
            }
            app.library.browse.apply(app.lang, change);
            iced::Task::none()
        },
        Message::Loaded(result) => match result
        {
            Ok(items) =>
            {
                app.library.fetch.finish();
                app.library.error = None;
                for browse in [&mut app.library.browse, &mut app.history.browse]
                {
                    browse.prune_part(&items);
                }
                app.library.items = items;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.library.fetch.finish();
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
            if app.library.fetch.pending()
            {
                return iced::Task::none();
            }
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
            if app.library.fetch.pending() || !app.library.items.iter().any(|item| item.id == id)
            {
                return iced::Task::none();
            }
            app.library.confirm_delete = Some(id);
            iced::Task::none()
        },
        Message::DeleteConfirmed(id) =>
        {
            if app.library.fetch.pending()
                || app.library.confirm_delete != Some(id)
                || !app.library.items.iter().any(|item| item.id == id)
            {
                return iced::Task::none();
            }
            app.library.deleting = true;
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
        Message::Deleted(result) =>
        {
            app.library.deleting = false;
            match result
            {
                Ok(_) =>
                {
                    app.library.confirm_delete = None;
                    app.notify(crate::app::Notice::Deleted);
                    update(app, Message::Refresh)
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
    }
}

impl State
{
    pub fn reset_filter(&mut self)
    {
        self.browse = crate::ui::exercises::Browse::default();
        self.confirm_delete = None;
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
    if app.library.items.is_empty() && !app.library.fetch.pending() && app.library.error.is_none()
    {
        return crate::ui::welcome(app, text.empty, text.tip, create);
    }
    let filter = crate::ui::exercises::filter(
        app.lang,
        &app.library.items,
        app.library.browse.part.as_deref(),
        |label| {
            crate::app::Message::Library(Message::Browse(crate::ui::exercises::Change::Part(label)))
        },
    );
    let mut tools = iced::widget::row![iced::widget::container(filter).width(iced::Length::Fill)]
        .spacing(10)
        .align_y(iced::Alignment::End);
    if app.is_wide()
    {
        tools = tools.push(
            iced::widget::container(crate::ui::exercises::search(
                app.lang,
                &app.library.browse.query,
                |query| {
                    crate::app::Message::Library(Message::Browse(
                        crate::ui::exercises::Change::Query(query),
                    ))
                },
            ))
            .width(iced::Length::FillPortion(2)),
        );
    }
    content = content.push(
        tools.push(
            iced::widget::container(create)
                .width(iced::Length::Fill)
                .max_width(205),
        ),
    );
    if !app.is_wide()
    {
        content = content.push(crate::ui::exercises::search(
            app.lang,
            &app.library.browse.query,
            |query| {
                crate::app::Message::Library(Message::Browse(crate::ui::exercises::Change::Query(
                    query,
                )))
            },
        ));
    }

    if app.library.fetch.pending()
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
    let today = crate::platform::day_number(&crate::platform::today());
    let (cards, any, has_more) = crate::ui::exercises::page(
        app.library.browse.matches(&app.library.items),
        app.library.browse.visible,
        crate::ui::cards(app),
        |cards, exercise| {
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
            cards.push(crate::ui::card(card))
        },
    );
    if !any && !has_more && !app.library.fetch.pending() && app.library.error.is_none()
    {
        content = content.push(crate::ui::muted(text.no_matches));
    }
    content = content.push(cards);
    if has_more
    {
        content = content.push(crate::ui::wide_secondary_button(
            text.show_more,
            crate::app::Message::Library(Message::Browse(crate::ui::exercises::Change::More)),
        ));
    }

    content.into()
}

#[cfg(test)]
mod tests
{
    fn exercise(id: i64) -> crate::model::Exercise
    {
        serde_json::from_value(serde_json::json!({
            "id": id,
            "name": "press",
            "body_part": "chest",
            "default_mode": "bar",
            "bar_weight": 20.0,
            "default_unit": "kg",
            "default_sets": 3,
            "default_reps": 8,
            "key_points": ""
        }))
        .unwrap()
    }

    fn app() -> crate::app::App
    {
        crate::app::App {
            lang: crate::i18n::Lang::Zh,
            reduce_motion: false,
            window_size: iced::Size::new(390.0, 844.0),
            api: crate::api::Api::new(String::new(), None),
            route: crate::app::Nav::Login,
            tab: crate::app::Tab::Library,
            notice: None,
            user: None,
            login: crate::pages::login::State::new(),
            today: crate::pages::today::State::default(),
            record: crate::pages::record::State::default(),
            history: crate::pages::history::State::new(),
            day: crate::pages::day::State::default(),
            library: crate::pages::library::State::default(),
            exercise_form: crate::pages::exercise_form::State::default(),
            stats: crate::pages::stats::State::default(),
            phases: crate::pages::phases::State::default(),
            phase_form: crate::pages::phase_form::State::default(),
            templates: crate::pages::templates::State::default(),
            template_form: crate::pages::template_form::State::default(),
            plans: crate::pages::plans::State::default(),
            plan_form: crate::pages::plan_form::State::default(),
            settings: crate::pages::settings::State::default(),
            admin: crate::pages::admin::State::default(),
            backup: crate::pages::backup::State::default(),
        }
    }

    #[test]
    fn reset_filter_clears_browse_and_confirmation()
    {
        let mut state = super::State {
            browse: crate::ui::exercises::Browse {
                part: Some("胸".into()),
                query: "卧推".into(),
                visible: 48,
            },
            confirm_delete: Some(1),
            ..Default::default()
        };
        state.reset_filter();
        assert_eq!(state.browse, crate::ui::exercises::Browse::default());
        assert_eq!(state.confirm_delete, None);
    }

    #[test]
    fn delete_gate_blocks_cancel_details_and_other_writes_but_allows_search()
    {
        let mut app = app();
        app.library.items = vec![exercise(7)];
        app.library.confirm_delete = Some(7);
        let _ = super::update(&mut app, super::Message::DeleteConfirmed(8));
        assert!(!app.library.deleting);
        let _ = super::update(&mut app, super::Message::DeleteConfirmed(7));
        assert!(app.library.deleting);
        let _ = super::update(&mut app, super::Message::DeleteCancel);
        assert_eq!(app.library.confirm_delete, Some(7));
        let _ = super::update(&mut app, super::Message::Detail(7));
        assert_eq!(app.route, crate::app::Nav::Login);
        let _ = super::update(
            &mut app,
            super::Message::Browse(crate::ui::exercises::Change::Query("row".into())),
        );
        assert_eq!(app.library.browse.query, "row");
        assert_eq!(app.library.confirm_delete, Some(7));
    }

    #[test]
    fn failed_delete_unlocks_and_keeps_confirmation_while_success_keeps_query()
    {
        let mut app = app();
        app.library.confirm_delete = Some(7);
        app.library.deleting = true;
        let _ = super::update(
            &mut app,
            super::Message::Deleted(Err(crate::api::ApiError::Network("offline".into()))),
        );
        assert!(!app.library.deleting);
        assert_eq!(app.library.confirm_delete, Some(7));
        app.library.deleting = true;
        app.library.browse.query = "row".into();
        app.library.browse.part = Some("chest".into());
        let _ = super::update(
            &mut app,
            super::Message::Deleted(Ok(serde_json::json!({ "ok": true }))),
        );
        assert!(!app.library.deleting);
        assert_eq!(app.library.confirm_delete, None);
        assert_eq!(app.library.browse.query, "row");
        assert_eq!(app.library.browse.part, Some("chest".into()));
        let _ = super::update(&mut app, super::Message::Loaded(Ok(Vec::new())));
        assert_eq!(app.library.browse.query, "row");
        assert_eq!(app.library.browse.part, None);
    }
}
