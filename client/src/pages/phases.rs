#[derive(Debug, Clone, Default)]
pub struct State
{
    pub items: Vec<crate::model::Phase>,
    pub fetch: super::Fetch,
    pub error: Option<String>,
    pub confirm_archive: Option<i64>,
    pub archiving: bool,
}

impl State
{
    pub fn archived(&self, id: i64) -> bool
    {
        self.items
            .iter()
            .any(|phase| phase.id == id && phase.archived)
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(Result<Vec<crate::model::Phase>, crate::api::ApiError>),
    New,
    Edit(i64),
    Archive(i64, bool),
    ArchiveConfirmed(i64),
    Archived(Result<crate::model::Phase, crate::api::ApiError>),
    CancelArchive,
    Templates(i64, String),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    if app.phases.archiving && !matches!(message, Message::Loaded(_) | Message::Archived(_))
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Refresh =>
        {
            app.phases.error = None;
            app.phases.confirm_archive = None;
            let api = app.api.clone();
            let task = iced::Task::perform(async move { api.phases().await }, |result| {
                crate::app::Message::Phases(Message::Loaded(result))
            });
            app.phases.fetch.start(task)
        },
        Message::Loaded(result) => match result
        {
            Ok(items) =>
            {
                app.phases.fetch.finish();
                app.phases.error = None;
                app.phases.items = items;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.phases.fetch.finish();
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.phases.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::New =>
        {
            app.phase_form = crate::pages::phase_form::State::default();
            app.route = crate::app::Nav::PhaseForm;
            iced::Task::none()
        },
        Message::Edit(id) =>
        {
            if app.phases.fetch.pending()
            {
                return iced::Task::none();
            }
            if let Some(phase) = app
                .phases
                .items
                .iter()
                .find(|phase| phase.id == id && !phase.archived)
            {
                app.phase_form = crate::pages::phase_form::State::from_phase(phase);
                app.route = crate::app::Nav::PhaseForm;
            }
            iced::Task::none()
        },
        Message::Archive(id, archived) =>
        {
            if archived
            {
                if app.phases.fetch.pending()
                    || !app.phases.items.iter().any(|phase| phase.id == id)
                {
                    return iced::Task::none();
                }
                app.phases.confirm_archive = Some(id);
                iced::Task::none()
            }
            else
            {
                archive(app, id, false)
            }
        },
        Message::ArchiveConfirmed(id) => archive(app, id, true),
        Message::Archived(result) =>
        {
            app.phases.archiving = false;
            match result
            {
                Ok(_) =>
                {
                    app.phases.confirm_archive = None;
                    app.today.data = None;
                    app.notify(crate::app::Notice::Saved);
                    update(app, Message::Refresh)
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
        Message::CancelArchive =>
        {
            app.phases.confirm_archive = None;
            iced::Task::none()
        },
        Message::Templates(id, name) =>
        {
            app.templates = crate::pages::templates::State {
                phase_id: id,
                phase_name: name,
                ..Default::default()
            };
            app.route = crate::app::Nav::Templates;
            crate::pages::templates::update(app, crate::pages::templates::Message::Refresh)
        },
    }
}

fn archive(app: &mut crate::app::App, id: i64, archived: bool) -> iced::Task<crate::app::Message>
{
    if app.phases.fetch.pending()
        || (archived && app.phases.confirm_archive != Some(id))
        || !app.phases.items.iter().any(|phase| phase.id == id)
    {
        return iced::Task::none();
    }
    app.phases.archiving = true;
    let api = app.api.clone();
    iced::Task::perform(
        async move { api.phase_archive(id, archived).await },
        |result| crate::app::Message::Phases(Message::Archived(result)),
    )
}

pub fn content(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::phase::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    let create =
        crate::ui::create_button(text.new_phase, crate::app::Message::Phases(Message::New));
    if app.phases.items.is_empty() && !app.phases.fetch.pending() && app.phases.error.is_none()
    {
        return crate::ui::welcome(app, text.empty, text.start_training, create);
    }
    if app.is_wide()
    {
        content = content.push(
            iced::widget::container(iced::widget::container(create).max_width(205))
                .align_right(iced::Length::Fill),
        );
    }
    else
    {
        content = content.push(create);
    }
    if app.phases.fetch.pending()
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.phases.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Phases(Message::Refresh),
            )),
        ));
    }
    for (title, archived) in [(text.active, false), (text.archived, true)]
    {
        let mut phases = app
            .phases
            .items
            .iter()
            .filter(|phase| phase.archived == archived)
            .peekable();
        if phases.peek().is_none()
        {
            continue;
        }
        content = content.push(crate::ui::section_title(title));
        if archived
        {
            content = content.push(crate::ui::muted(text.archived_hint));
        }
        let mut cards = crate::ui::cards(app);
        for phase in phases
        {
            let mut actions = vec![
                crate::ui::secondary_button(
                    text.templates,
                    crate::app::Message::Phases(Message::Templates(phase.id, phase.name.clone())),
                ),
                crate::ui::secondary_button(
                    text.plans,
                    crate::app::Message::OpenPlans(phase.id, phase.name.clone()),
                ),
            ];
            if !phase.archived
            {
                actions.push(crate::ui::secondary_button(
                    common.edit,
                    crate::app::Message::Phases(Message::Edit(phase.id)),
                ));
            }

            let mut card = iced::widget::column![
                iced::widget::row![
                    iced::widget::text(phase.name.as_str())
                        .size(17)
                        .font(crate::style::bold())
                        .color(crate::style::TEXT)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .width(iced::Length::Fill),
                    crate::ui::badge(
                        if phase.archived
                        {
                            text.archived
                        }
                        else
                        {
                            text.active
                        },
                        if phase.archived
                        {
                            crate::style::MUTED
                        }
                        else
                        {
                            crate::style::SUCCESS
                        },
                    ),
                ]
                .align_y(iced::Alignment::Center),
                iced::widget::text(common.days_text(phase.days))
                    .size(14)
                    .color(crate::style::MUTED),
            ]
            .spacing(6);
            if !phase.note.trim().is_empty()
            {
                card = card.push(crate::ui::inset_card(
                    iced::widget::text(phase.note.as_str())
                        .size(14)
                        .color(crate::style::TEXT),
                ));
            }
            card = card.push(crate::ui::action_row(actions)).spacing(10);

            if app.phases.confirm_archive == Some(phase.id)
            {
                card = card.push(
                    iced::widget::column![
                        iced::widget::text(text.archive_confirm)
                            .size(14)
                            .color(crate::style::DANGER),
                        crate::ui::action_row([
                            crate::ui::danger_button(
                                common.yes,
                                crate::app::Message::Phases(Message::ArchiveConfirmed(phase.id)),
                            ),
                            crate::ui::secondary_button(
                                common.no,
                                crate::app::Message::Phases(Message::CancelArchive),
                            ),
                        ]),
                    ]
                    .spacing(6),
                );
            }
            else
            {
                card = card.push(crate::ui::centered(crate::ui::ghost_button(
                    if phase.archived
                    {
                        text.unarchive
                    }
                    else
                    {
                        text.archive
                    },
                    crate::app::Message::Phases(Message::Archive(phase.id, !phase.archived)),
                )));
            }
            cards = cards.push(crate::ui::card(card));
        }
        content = content.push(cards);
    }

    content.into()
}
