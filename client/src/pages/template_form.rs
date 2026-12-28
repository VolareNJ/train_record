#[derive(Debug, Clone, Default)]
pub struct State
{
    pub id: Option<i64>,
    pub phase_id: i64,
    pub phase_name: String,
    pub name: String,
    pub selected: Vec<i64>,
    changed_items: bool,
    pub exercises: Vec<crate::model::Exercise>,
    pub browse: crate::ui::exercises::Browse,
    pub saving: bool,
    pub error: Option<String>,
}

impl State
{
    pub fn new(phase_id: i64, phase_name: String, exercises: &[crate::model::Exercise]) -> Self
    {
        Self {
            id: None,
            phase_id,
            phase_name,
            name: String::new(),
            selected: Vec::new(),
            changed_items: false,
            exercises: exercises.to_vec(),
            browse: crate::ui::exercises::Browse::default(),
            saving: false,
            error: None,
        }
    }

    pub fn from_template(
        phase_id: i64,
        phase_name: String,
        template: &crate::model::Template,
        exercises: &[crate::model::Exercise],
    ) -> Self
    {
        Self {
            id: Some(template.id),
            phase_id,
            phase_name,
            name: template.name.clone(),
            selected: template.items.iter().map(|item| item.exercise_id).collect(),
            changed_items: false,
            exercises: exercises.to_vec(),
            browse: crate::ui::exercises::Browse::default(),
            saving: false,
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Name(String),
    Browse(crate::ui::exercises::Change),
    Toggle(i64, bool),
    Pick(String),
    Move(usize, isize),
    Moved(i64, usize, usize, Result<(), crate::api::ApiError>),
    Remove(usize),
    Save,
    Saved(Result<crate::model::Template, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    if app.template_form.saving && !matches!(message, Message::Moved(..) | Message::Saved(_))
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Name(value) =>
        {
            app.template_form.name = value;
            iced::Task::none()
        },
        Message::Browse(change) =>
        {
            app.template_form.browse.apply(app.lang, change);
            iced::Task::none()
        },
        Message::Toggle(id, checked) =>
        {
            crate::ui::exercises::toggle(&mut app.template_form.selected, id, checked);
            iced::Task::none()
        },
        Message::Pick(label) =>
        {
            if let Some(exercise) = app
                .template_form
                .exercises
                .iter()
                .find(|exercise| exercise.name == label)
                && !app.template_form.selected.contains(&exercise.id)
            {
                app.template_form.selected.push(exercise.id);
                app.template_form.changed_items = true;
            }
            iced::Task::none()
        },
        Message::Move(index, delta) =>
        {
            let form = &mut app.template_form;
            let Some(target) = index
                .checked_add_signed(delta)
                .filter(|t| *t < form.selected.len())
            else
            {
                return iced::Task::none();
            };
            if !form.changed_items
                && let Some(id) = form.id
                && let Some(item) = app
                    .templates
                    .items
                    .iter()
                    .find(|t| t.id == id)
                    .and_then(|t| {
                        t.items
                            .iter()
                            .find(|item| item.exercise_id == form.selected[index])
                    })
            {
                let api = app.api.clone();
                let item_id = item.id;
                let dir = if delta < 0 { "up" } else { "down" };
                form.saving = true;
                return iced::Task::perform(
                    async move { api.move_item("templates", id, item_id, dir).await },
                    move |result| {
                        crate::app::Message::TemplateForm(Message::Moved(id, index, target, result))
                    },
                );
            }
            form.selected.swap(index, target);
            iced::Task::none()
        },
        Message::Moved(id, index, target, result) =>
        {
            let form = &mut app.template_form;
            if form.id == Some(id) && form.saving
            {
                form.saving = false;
                if let Err(error) = result
                {
                    return crate::app::report_error(app, error);
                }
                form.selected.swap(index, target);
            }
            iced::Task::none()
        },
        Message::Remove(index) =>
        {
            if index < app.template_form.selected.len()
            {
                app.template_form.selected.remove(index);
                app.template_form.changed_items = true;
            }
            iced::Task::none()
        },
        Message::Save =>
        {
            let text = crate::copy::template::text(app.lang);
            if app.template_form.name.trim().is_empty()
            {
                app.template_form.error = Some(crate::copy::common(app.lang).required.to_string());
                return iced::Task::none();
            }
            if app.template_form.selected.is_empty()
            {
                app.template_form.error = Some(text.no_items.to_string());
                return iced::Task::none();
            }
            let input = crate::model::TemplateInput {
                name: app.template_form.name.trim().to_string(),
                items: app
                    .template_form
                    .selected
                    .iter()
                    .map(|exercise_id| crate::model::TemplateItemInput {
                        exercise_id: *exercise_id,
                    })
                    .collect(),
            };
            let api = app.api.clone();
            let id = app.template_form.id;
            let phase_id = app.template_form.phase_id;
            app.template_form.saving = true;
            app.template_form.error = None;
            iced::Task::perform(
                async move {
                    match id
                    {
                        Some(id) => api.template_update(id, &input).await,
                        None => api.template_create(phase_id, &input).await,
                    }
                },
                |result| crate::app::Message::TemplateForm(Message::Saved(result)),
            )
        },
        Message::Saved(result) => match result
        {
            Ok(_) =>
            {
                app.template_form.saving = false;
                app.route = crate::app::Nav::Templates;
                app.notify(crate::app::Notice::Saved);
                crate::pages::templates::update(app, crate::pages::templates::Message::Refresh)
            },
            Err(error) =>
            {
                app.template_form.saving = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.template_form.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::template::text(app.lang);
    let common = crate::copy::common(app.lang);
    let state = &app.template_form;
    let mut content = iced::widget::column![
        crate::ui::muted(state.phase_name.as_str()),
        crate::ui::text_field(
            common.name,
            text.name_hint,
            &state.name,
            |value| crate::app::Message::TemplateForm(Message::Name(value)),
            crate::keyboard::Kind::Text,
        ),
    ]
    .spacing(10);
    let change = |change: crate::ui::exercises::Change| {
        crate::app::Message::TemplateForm(Message::Browse(change))
    };
    if state.id.is_none()
    {
        content = content.push(crate::ui::exercises::checklist(
            app.lang,
            &state.exercises,
            &state.selected,
            &state.browse,
            change,
            |id, checked| crate::app::Message::TemplateForm(Message::Toggle(id, checked)),
        ));
    }
    else
    {
        let browse = &state.browse;
        content = content.push(crate::ui::exercises::filter(
            app.lang,
            &state.exercises,
            browse.part.as_deref(),
            move |value| change(crate::ui::exercises::Change::Part(value)),
        ));
        if state.exercises.len() > crate::ui::exercises::PAGE
        {
            content = content.push(crate::ui::exercises::search(
                app.lang,
                &browse.query,
                move |query| change(crate::ui::exercises::Change::Query(query)),
            ));
        }
        let options: Vec<String> = browse
            .candidates(&state.exercises, |id| state.selected.contains(&id))
            .map(|exercise| exercise.name.clone())
            .collect();
        content = content
            .push(crate::ui::pick_field(
                text.pick_exercise,
                options,
                None,
                |label| crate::app::Message::TemplateForm(Message::Pick(label)),
            ))
            .push(crate::ui::section_title(text.selected));

        if state.selected.is_empty()
        {
            content = content.push(crate::ui::muted(text.no_items));
        }
        for (index, exercise_id) in state.selected.iter().enumerate()
        {
            let Some(exercise) = state
                .exercises
                .iter()
                .find(|exercise| exercise.id == *exercise_id)
            else
            {
                continue;
            };
            content = content.push(crate::ui::card(
                iced::widget::column![
                    iced::widget::row![
                        crate::ui::navigation::title(&exercise.name, 16),
                        crate::ui::badge(
                            crate::i18n::part_label(app.lang, &exercise.body_part),
                            crate::style::PRIMARY_LIGHT
                        ),
                    ]
                    .align_y(iced::Alignment::Center),
                    crate::ui::action_row([
                        crate::ui::ghost_button(
                            text.move_up,
                            crate::app::Message::TemplateForm(Message::Move(index, -1)),
                        ),
                        crate::ui::ghost_button(
                            text.move_down,
                            crate::app::Message::TemplateForm(Message::Move(index, 1)),
                        ),
                        crate::ui::ghost_button(
                            common.remove,
                            crate::app::Message::TemplateForm(Message::Remove(index)),
                        ),
                    ]),
                ]
                .spacing(6),
            ));
        }
    }
    crate::ui::form_page(
        app,
        if state.id.is_some()
        {
            text.edit_title
        }
        else
        {
            text.create_title
        },
        crate::app::Nav::Templates,
        content.into(),
        crate::ui::form_action(
            if state.saving
            {
                common.saving
            }
            else
            {
                common.save
            },
            state.saving,
            state.error.as_deref(),
            crate::app::Message::TemplateForm(Message::Save),
        ),
    )
}
