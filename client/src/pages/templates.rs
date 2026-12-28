#[derive(Debug, Clone, Default)]
pub struct State
{
    pub phase_id: i64,
    pub phase_name: String,
    pub items: Vec<crate::model::Template>,
    pub exercises: Vec<crate::model::Exercise>,
    pub fetch: super::Fetch,
    pub error: Option<String>,
    pub confirm_delete: Option<i64>,
    pub saving: bool,
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(
        i64,
        Result<(Vec<crate::model::Template>, Vec<crate::model::Exercise>), crate::api::ApiError>,
    ),
    New,
    Edit(i64),
    Delete(i64),
    DeleteConfirmed(i64),
    Deleted(Result<serde_json::Value, crate::api::ApiError>),
    DeleteCancel,
    UseTemplate(i64),
    MoveUp(i64),
    MoveDown(i64),
    Sorted(Result<Vec<crate::model::Template>, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    if app.templates.saving
        && !matches!(
            message,
            Message::Loaded(..) | Message::Deleted(_) | Message::Sorted(_)
        )
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Refresh =>
        {
            app.templates.error = None;
            app.templates.confirm_delete = None;
            let api = app.api.clone();
            let phase_id = app.templates.phase_id;
            let task = iced::Task::perform(
                async move {
                    iced::futures::future::try_join(api.templates(phase_id), api.exercises(None))
                        .await
                },
                move |result| crate::app::Message::Templates(Message::Loaded(phase_id, result)),
            );
            app.templates.fetch.start(task)
        },
        Message::Loaded(id, _) if id != app.templates.phase_id => iced::Task::none(),
        Message::Loaded(_, result) => match result
        {
            Ok((templates, exercises)) =>
            {
                app.templates.fetch.finish();
                app.templates.error = None;
                app.templates.items = templates;
                app.templates.exercises = exercises;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.templates.fetch.finish();
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.templates.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::New =>
        {
            app.template_form = crate::pages::template_form::State::new(
                app.templates.phase_id,
                app.templates.phase_name.clone(),
                &app.templates.exercises,
            );
            app.route = crate::app::Nav::TemplateForm;
            iced::Task::none()
        },
        Message::Edit(id) =>
        {
            if app.templates.fetch.pending()
            {
                return iced::Task::none();
            }
            if let Some(template) = app.templates.items.iter().find(|item| item.id == id)
            {
                app.template_form = crate::pages::template_form::State::from_template(
                    app.templates.phase_id,
                    app.templates.phase_name.clone(),
                    template,
                    &app.templates.exercises,
                );
                app.route = crate::app::Nav::TemplateForm;
            }
            iced::Task::none()
        },
        Message::Delete(id) =>
        {
            if app.templates.fetch.pending()
                || !app.templates.items.iter().any(|item| item.id == id)
            {
                return iced::Task::none();
            }
            app.templates.confirm_delete = Some(id);
            iced::Task::none()
        },
        Message::DeleteConfirmed(id) =>
        {
            if app.templates.fetch.pending()
                || app.templates.confirm_delete != Some(id)
                || !app.templates.items.iter().any(|item| item.id == id)
            {
                return iced::Task::none();
            }
            app.templates.saving = true;
            let api = app.api.clone();
            iced::Task::perform(async move { api.template_delete(id).await }, |result| {
                crate::app::Message::Templates(Message::Deleted(result))
            })
        },
        Message::Deleted(result) =>
        {
            app.templates.saving = false;
            match result
            {
                Ok(_) =>
                {
                    app.templates.confirm_delete = None;
                    app.notify(crate::app::Notice::Deleted);
                    update(app, Message::Refresh)
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
        Message::DeleteCancel =>
        {
            app.templates.confirm_delete = None;
            iced::Task::none()
        },
        Message::MoveUp(id) | Message::MoveDown(id) =>
        {
            if app.templates.fetch.pending()
                || !app.templates.items.iter().any(|item| item.id == id)
            {
                return iced::Task::none();
            }
            let direction = if matches!(message, Message::MoveUp(_))
            {
                "up"
            }
            else
            {
                "down"
            };
            app.templates.saving = true;
            let api = app.api.clone();
            iced::Task::perform(
                async move { api.template_sort(id, direction).await },
                |result| crate::app::Message::Templates(Message::Sorted(result)),
            )
        },
        Message::Sorted(result) =>
        {
            app.templates.saving = false;
            match result
            {
                Ok(items) =>
                {
                    app.templates.items = items;
                    iced::Task::none()
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
        Message::UseTemplate(id) =>
        {
            app.plans = crate::pages::plans::State {
                phase_id: app.templates.phase_id,
                phase_name: app.templates.phase_name.clone(),
                ..Default::default()
            };
            crate::pages::plan_form::start(app, Some(id));
            crate::pages::plans::update(app, crate::pages::plans::Message::Refresh)
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::template::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    content = content.push(
        iced::widget::text(app.templates.phase_name.as_str())
            .size(14)
            .font(crate::style::medium())
            .color(crate::style::PRIMARY_LIGHT),
    );
    let archived = app.phases.archived(app.templates.phase_id);
    if archived
    {
        content = content.push(crate::ui::muted(
            crate::copy::phase::text(app.lang).archived_hint,
        ));
    }
    else if !app.templates.fetch.pending() && app.templates.error.is_none()
    {
        content = content.push(crate::ui::create_button(
            text.new_template,
            crate::app::Message::Templates(Message::New),
        ));
    }
    if app.templates.fetch.pending()
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.templates.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Templates(Message::Refresh),
            )),
        ));
    }
    if app.templates.items.is_empty()
        && !app.templates.fetch.pending()
        && app.templates.error.is_none()
    {
        content = content.push(crate::ui::empty_card(text.empty, text.add_hint, None));
    }
    for template in &app.templates.items
    {
        let names = template
            .items
            .iter()
            .map(|item| item.exercise_name.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        let mut card = iced::widget::column![
            iced::widget::row![
                iced::widget::text(template.name.as_str())
                    .size(17)
                    .font(crate::style::bold())
                    .color(crate::style::TEXT)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                    .width(iced::Length::Fill),
                crate::ui::badge(
                    format!("{} {}", template.items.len(), text.items),
                    crate::style::PRIMARY_LIGHT,
                ),
            ]
            .align_y(iced::Alignment::Center),
            iced::widget::text(
                if names.is_empty()
                {
                    text.no_items.to_string()
                }
                else
                {
                    names
                }
            )
            .size(14)
            .color(crate::style::MUTED)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        ]
        .spacing(10);
        if !archived
        {
            card = card
                .push(crate::ui::action_row([
                    crate::ui::ghost_button(
                        text.move_up,
                        crate::app::Message::Templates(Message::MoveUp(template.id)),
                    ),
                    crate::ui::ghost_button(
                        text.move_down,
                        crate::app::Message::Templates(Message::MoveDown(template.id)),
                    ),
                ]))
                .push(crate::ui::action_row([
                    crate::ui::secondary_button(
                        text.use_template,
                        crate::app::Message::Templates(Message::UseTemplate(template.id)),
                    ),
                    crate::ui::secondary_button(
                        common.edit,
                        crate::app::Message::Templates(Message::Edit(template.id)),
                    ),
                    crate::ui::danger_outline_button(
                        common.delete,
                        crate::app::Message::Templates(Message::Delete(template.id)),
                    ),
                ]));
        }
        if app.templates.confirm_delete == Some(template.id)
        {
            card = card.push(
                iced::widget::column![
                    iced::widget::text(text.delete_confirm)
                        .size(14)
                        .color(crate::style::DANGER),
                    crate::ui::action_row([
                        crate::ui::danger_button(
                            common.yes,
                            crate::app::Message::Templates(Message::DeleteConfirmed(template.id)),
                        ),
                        crate::ui::secondary_button(
                            common.no,
                            crate::app::Message::Templates(Message::DeleteCancel),
                        ),
                    ]),
                ]
                .spacing(6),
            );
        }
        content = content.push(crate::ui::card(card));
    }
    crate::ui::detail_page(
        app,
        text.title,
        crate::app::Nav::Home(app.tab),
        content.into(),
    )
}
