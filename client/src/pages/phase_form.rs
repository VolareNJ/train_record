#[derive(Debug, Clone, Default)]
pub struct State
{
    pub id: Option<i64>,
    pub name: String,
    pub note: String,
    pub start_date: String,
    pub saving: bool,
    pub error: Option<String>,
    picker: crate::ui::calendar::Picker,
}

impl State
{
    pub fn from_phase(phase: &crate::model::Phase) -> Self
    {
        Self {
            id: Some(phase.id),
            name: phase.name.clone(),
            note: phase.note.clone(),
            start_date: phase.start_date.clone().unwrap_or_default(),
            saving: false,
            error: None,
            picker: crate::ui::calendar::Picker::default(),
        }
    }

    fn set_date(&mut self, value: String)
    {
        self.start_date = value;
        self.error = None;
        self.picker.close();
    }

    fn change_calendar(&mut self, change: crate::ui::calendar::Change)
    {
        if let Some(date) = self.picker.change(change, &self.start_date)
        {
            self.set_date(date);
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Name(String),
    Note(String),
    StartDate(String),
    Calendar(crate::ui::calendar::Change),
    Save,
    Saved(Result<crate::model::Phase, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    let text = crate::copy::phase::text(app.lang);
    if app.phase_form.saving && !matches!(message, Message::Saved(_))
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Name(value) =>
        {
            app.phase_form.name = value;
            iced::Task::none()
        },
        Message::Note(value) =>
        {
            app.phase_form.note = value;
            iced::Task::none()
        },
        Message::StartDate(value) =>
        {
            app.phase_form.set_date(value);
            iced::Task::none()
        },
        Message::Calendar(change) =>
        {
            app.phase_form.change_calendar(change);
            iced::Task::none()
        },
        Message::Save =>
        {
            if app.phase_form.name.trim().is_empty()
            {
                app.phase_form.error = Some(crate::copy::common(app.lang).required.to_string());
                return iced::Task::none();
            }
            let start_date = app.phase_form.start_date.trim().to_string();
            if !start_date.is_empty() && !crate::platform::valid_date(&start_date)
            {
                app.phase_form.error = Some(text.start_hint.to_string());
                return iced::Task::none();
            }
            let input = crate::model::PhaseInput {
                name: app.phase_form.name.trim().to_string(),
                note: app.phase_form.note.clone(),
                start_date,
            };
            let api = app.api.clone();
            let id = app.phase_form.id;
            app.phase_form.saving = true;
            app.phase_form.error = None;
            iced::Task::perform(
                async move {
                    match id
                    {
                        Some(id) => api.phase_update(id, &input).await,
                        None => api.phase_create(&input).await,
                    }
                },
                |result| crate::app::Message::PhaseForm(Message::Saved(result)),
            )
        },
        Message::Saved(result) => match result
        {
            Ok(_) =>
            {
                app.phase_form.saving = false;
                app.today.data = None;
                app.route = crate::app::Nav::Home(crate::app::Tab::Training);
                app.tab = crate::app::Tab::Training;
                app.notify(crate::app::Notice::Saved);
                crate::pages::phases::update(app, crate::pages::phases::Message::Refresh)
            },
            Err(error) =>
            {
                app.phase_form.saving = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.phase_form.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::phase::text(app.lang);
    let common = crate::copy::common(app.lang);
    let state = &app.phase_form;
    let content = iced::widget::column![
        crate::ui::text_field(
            common.name,
            text.name_hint,
            &state.name,
            |value| crate::app::Message::PhaseForm(Message::Name(value)),
            crate::keyboard::Kind::Text,
        ),
        crate::ui::text_field(
            common.note,
            "",
            &state.note,
            |value| crate::app::Message::PhaseForm(Message::Note(value)),
            crate::keyboard::Kind::Text,
        ),
        state.picker.view(
            app.lang,
            text.start_date,
            text.start_hint,
            &state.start_date,
            |value| crate::app::Message::PhaseForm(Message::StartDate(value)),
            |change| crate::app::Message::PhaseForm(Message::Calendar(change)),
        ),
    ]
    .spacing(14);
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
        crate::app::Nav::Home(crate::app::Tab::Training),
        crate::ui::card(content),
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
            crate::app::Message::PhaseForm(Message::Save),
        ),
    )
}

#[cfg(test)]
#[test]
fn date_picker_keeps_empty_and_closes_on_input_or_pick()
{
    let mut state = State::default();
    state.change_calendar(crate::ui::calendar::Change::Toggle);
    assert!(state.start_date.is_empty());
    assert!(state.picker.month().is_some());
    assert!(!state.saving);
    state.error = Some(
        crate::copy::phase::text(crate::i18n::Lang::Zh)
            .start_hint
            .into(),
    );
    state.change_calendar(crate::ui::calendar::Change::Pick("2024-02-29".into()));
    assert_eq!(state.start_date, "2024-02-29");
    assert!(state.error.is_none());
    assert_eq!(state.picker.month(), None);
    state.change_calendar(crate::ui::calendar::Change::Toggle);
    assert_eq!(state.picker.month(), Some((2024, 2)));
    state.set_date("2025-12-31".into());
    assert_eq!(state.start_date, "2025-12-31");
    assert_eq!(state.picker.month(), None);
    state.set_date(String::new());
    assert!(state.start_date.is_empty());
}
