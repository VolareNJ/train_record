type LoadedData = (
    Vec<crate::model::Plan>,
    Vec<crate::model::Template>,
    Vec<crate::model::Exercise>,
);

#[derive(Debug, Clone)]
pub struct State
{
    pub phase_id: i64,
    pub phase_name: String,
    pub plans: Vec<crate::model::Plan>,
    pub templates: Vec<crate::model::Template>,
    pub exercises: Vec<crate::model::Exercise>,
    pub fetch: super::Fetch,
    pub error: Option<String>,
    pub confirm_delete: Option<i64>,
    pub deleting: bool,
    pub calendar_year: i32,
    pub calendar_month: u32,
}

impl State
{
    pub fn exercise(&self, id: i64) -> Option<&crate::model::Exercise>
    {
        self.exercises.iter().find(|exercise| exercise.id == id)
    }
}

impl Default for State
{
    fn default() -> Self
    {
        let (calendar_year, calendar_month) = crate::platform::current_month();
        Self {
            phase_id: 0,
            phase_name: String::new(),
            plans: Vec::new(),
            templates: Vec::new(),
            exercises: Vec::new(),
            fetch: super::Fetch::default(),
            error: None,
            confirm_delete: None,
            deleting: false,
            calendar_year,
            calendar_month,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(i64, Result<LoadedData, crate::api::ApiError>),
    New,
    Edit(i64),
    FromTemplate(i64),
    Delete(i64),
    DeleteConfirmed(i64),
    Deleted(Result<serde_json::Value, crate::api::ApiError>),
    DeleteCancel,
    PrevMonth,
    NextMonth,
    Period(i32, u32),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    if app.plans.deleting && !matches!(message, Message::Deleted(_))
    {
        return iced::Task::none();
    }
    if app.plans.fetch.pending()
        && matches!(
            message,
            Message::Edit(_)
                | Message::Delete(_)
                | Message::DeleteConfirmed(_)
                | Message::FromTemplate(_)
        )
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Refresh =>
        {
            app.plans.error = None;
            let api = app.api.clone();
            let phase_id = app.plans.phase_id;
            let task = iced::Task::perform(
                async move {
                    iced::futures::future::try_join3(
                        api.plans(phase_id, None),
                        api.templates(phase_id),
                        api.exercises(None),
                    )
                    .await
                },
                move |result| crate::app::Message::Plans(Message::Loaded(phase_id, result)),
            );
            app.plans.fetch.start(task)
        },
        Message::Loaded(id, _) if id != app.plans.phase_id => iced::Task::none(),
        Message::Loaded(_, result) => match result
        {
            Ok((plans, templates, exercises)) =>
            {
                app.plans.fetch.finish();
                app.plans.error = None;
                app.plans.plans = plans;
                app.plans.templates = templates;
                app.plans.exercises = exercises;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.plans.fetch.finish();
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.plans.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::New =>
        {
            crate::pages::plan_form::start(app, None);
            iced::Task::none()
        },
        Message::Edit(id) =>
        {
            if let Some(plan) = app.plans.plans.iter().find(|plan| plan.id == id)
            {
                app.plans.confirm_delete = None;
                app.plan_form = crate::pages::plan_form::State::from_plan(plan, app);
                app.route = crate::app::Nav::PlanForm;
            }
            iced::Task::none()
        },
        Message::FromTemplate(id) =>
        {
            crate::pages::plan_form::start(app, Some(id));
            iced::Task::none()
        },
        Message::Delete(id) =>
        {
            app.plans.confirm_delete = Some(id);
            iced::Task::none()
        },
        Message::DeleteConfirmed(id) =>
        {
            if app.plan_form.saving || app.plans.confirm_delete != Some(id)
            {
                return iced::Task::none();
            }
            app.plans.deleting = true;
            let api = app.api.clone();
            iced::Task::perform(async move { api.plan_delete(id).await }, |result| {
                crate::app::Message::Plans(Message::Deleted(result))
            })
        },
        Message::Deleted(result) =>
        {
            app.plans.deleting = false;
            match result
            {
                Ok(_) =>
                {
                    app.plans.confirm_delete = None;
                    app.today.data = None;
                    app.notify(crate::app::Notice::Deleted);
                    crate::app::navigate(app, crate::app::Nav::Plans)
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
        Message::DeleteCancel =>
        {
            app.plans.confirm_delete = None;
            iced::Task::none()
        },
        Message::Period(year, month) =>
        {
            app.plans.calendar_year = year;
            app.plans.calendar_month = month;
            iced::Task::none()
        },
        Message::PrevMonth =>
        {
            let (year, month) =
                crate::platform::shift_month(app.plans.calendar_year, app.plans.calendar_month, -1);
            app.plans.calendar_year = year;
            app.plans.calendar_month = month;
            iced::Task::none()
        },
        Message::NextMonth =>
        {
            let (year, month) =
                crate::platform::shift_month(app.plans.calendar_year, app.plans.calendar_month, 1);
            app.plans.calendar_year = year;
            app.plans.calendar_month = month;
            iced::Task::none()
        },
    }
}

pub fn delete_confirmation<'a>(lang: crate::i18n::Lang, id: i64) -> crate::ui::El<'a>
{
    let common = crate::copy::common(lang);
    iced::widget::column![
        iced::widget::text(crate::copy::plan::text(lang).delete_confirm)
            .size(14)
            .color(crate::style::DANGER),
        crate::ui::action_row([
            crate::ui::danger_button(
                common.yes,
                crate::app::Message::Plans(Message::DeleteConfirmed(id))
            ),
            crate::ui::secondary_button(
                common.no,
                crate::app::Message::Plans(Message::DeleteCancel)
            ),
        ]),
    ]
    .spacing(6)
    .into()
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::plan::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    content = content.push(
        iced::widget::text(app.plans.phase_name.as_str())
            .size(13)
            .font(crate::style::medium())
            .color(crate::style::PRIMARY_LIGHT),
    );
    let archived = app.phases.archived(app.plans.phase_id);
    if archived
    {
        content = content.push(crate::ui::muted(
            crate::copy::phase::text(app.lang).archived_hint,
        ));
    }
    else if !app.plans.fetch.pending() && app.plans.error.is_none()
    {
        content = content.push(crate::ui::create_button(
            text.new_plan,
            crate::app::Message::Plans(Message::New),
        ));
    }

    let year = app.plans.calendar_year;
    let month = app.plans.calendar_month;
    content = content.push(crate::ui::card(
        iced::widget::column![
            crate::ui::calendar::header(
                app.lang,
                year,
                month,
                crate::app::Message::Plans(Message::PrevMonth),
                crate::app::Message::Plans(Message::NextMonth),
            ),
            crate::ui::calendar::month(app.lang, year, month, |date| {
                app.plans
                    .plans
                    .iter()
                    .find(|plan| plan.date == date)
                    .map(|plan| crate::app::Message::Plans(Message::Edit(plan.id)))
            }),
            crate::ui::horizontal_divider(),
            crate::ui::calendar::period(
                app.lang,
                year,
                month,
                app.plans
                    .plans
                    .iter()
                    .filter_map(|p| crate::platform::parse_year_month(&p.date).map(|(y, _)| y)),
                move |y| crate::app::Message::Plans(Message::Period(y, month)),
                move |m| crate::app::Message::Plans(Message::Period(year, m)),
            ),
        ]
        .spacing(6),
    ));

    if app.plans.fetch.pending()
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.plans.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Plans(Message::Refresh),
            )),
        ));
    }
    let calendar = content;
    let mut content = iced::widget::column![].spacing(14);
    if !archived && !app.plans.templates.is_empty()
    {
        content = content.push(crate::ui::section_title(text.from_template));
        for template in &app.plans.templates
        {
            content = content.push(crate::ui::flat_card(
                iced::widget::row![
                    iced::widget::text(template.name.as_str())
                        .size(14)
                        .color(crate::style::TEXT)
                        .width(iced::Length::Fill),
                    crate::ui::secondary_button(
                        common.open,
                        crate::app::Message::Plans(Message::FromTemplate(template.id)),
                    ),
                ]
                .align_y(iced::Alignment::Center),
            ));
        }
    }
    if app.plans.plans.is_empty() && !app.plans.fetch.pending() && app.plans.error.is_none()
    {
        content = content.push(crate::ui::muted(text.empty));
        if app.plans.templates.is_empty()
        {
            content = content.push(crate::ui::muted(text.no_templates));
        }
    }
    for plan in &app.plans.plans
    {
        let names = plan
            .items
            .iter()
            .map(|item| item.exercise_name.as_str())
            .collect::<Vec<_>>()
            .join(" / ");
        let mut card = iced::widget::column![
            iced::widget::row![
                iced::widget::text(plan.date.as_str())
                    .size(16)
                    .font(crate::style::bold())
                    .color(crate::style::TEXT),
                iced::widget::space().width(iced::Length::Fill),
                crate::ui::badge(
                    format!("{} {}", plan.items.len(), text.items),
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
            .size(12)
            .color(crate::style::MUTED)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        ]
        .spacing(8);
        if !plan.note.trim().is_empty()
        {
            card = card.push(crate::ui::inset_card(
                iced::widget::text(plan.note.as_str())
                    .size(12)
                    .color(crate::style::TEXT),
            ));
        }
        if !archived
        {
            card = card.push(crate::ui::action_row([
                crate::ui::secondary_button(
                    common.edit,
                    crate::app::Message::Plans(Message::Edit(plan.id)),
                ),
                crate::ui::danger_outline_button(
                    common.delete,
                    crate::app::Message::Plans(Message::Delete(plan.id)),
                ),
            ]));
        }
        if app.plans.confirm_delete == Some(plan.id)
        {
            card = card.push(delete_confirmation(app.lang, plan.id));
        }
        content = content.push(crate::ui::card(card));
    }
    crate::ui::detail_page(
        app,
        text.title,
        crate::app::Nav::Home(app.tab),
        crate::ui::split(app, calendar, content),
    )
}
