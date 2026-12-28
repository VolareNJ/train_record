#[derive(Debug, Clone)]
struct Item
{
    saved_id: Option<i64>,
    exercise_id: i64,
    name: String,
    sets: String,
    reps: String,
    load: crate::weight::Load,
    rest: String,
    key_points: String,
    note: String,
}

impl Item
{
    fn new(
        exercise: &crate::model::Exercise,
        saved: Option<&crate::model::PlanItem>,
        body: Option<f64>,
    ) -> Self
    {
        Self {
            saved_id: saved.map(|item| item.id),
            exercise_id: exercise.id,
            name: exercise.name.clone(),
            sets: saved
                .and_then(|i| i.plan_sets)
                .unwrap_or(exercise.default_sets)
                .to_string(),
            reps: saved
                .and_then(|i| i.plan_reps)
                .unwrap_or(exercise.default_reps)
                .to_string(),
            load: crate::weight::Load::new(
                &exercise.default_mode,
                &exercise.default_unit,
                exercise.bar_weight,
                body,
                saved.and_then(|i| i.plan_weight),
            ),
            rest: saved
                .and_then(|i| i.plan_rest)
                .map(|v| v.to_string())
                .unwrap_or_default(),
            key_points: saved
                .and_then(|i| i.plan_key_points.as_ref())
                .unwrap_or(&exercise.key_points)
                .clone(),
            note: saved.and_then(|i| i.plan_note.clone()).unwrap_or_default(),
        }
    }

    fn input(&self) -> Option<crate::model::PlanItemInput>
    {
        fn number(value: &str) -> Option<Option<i64>>
        {
            if value.trim().is_empty()
            {
                Some(None)
            }
            else
            {
                value.trim().parse().ok().filter(|n| *n >= 0).map(Some)
            }
        }
        let optional = |value: &str| (!value.trim().is_empty()).then(|| value.trim().to_string());
        if !self.load.valid() || self.load.actual.is_some_and(|v| v < 0.0)
        {
            return None;
        }
        Some(crate::model::PlanItemInput {
            exercise_id: self.exercise_id,
            plan_sets: number(&self.sets)?,
            plan_reps: number(&self.reps)?,
            plan_weight: self.load.actual,
            plan_rest: number(&self.rest)?,
            plan_key_points: optional(&self.key_points),
            plan_note: optional(&self.note),
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct State
{
    id: Option<i64>,
    template_id: Option<i64>,
    date: String,
    note: String,
    picker: crate::ui::calendar::Picker,
    selected: Vec<i64>,
    items: Vec<Item>,
    changed_items: bool,
    browse: crate::ui::exercises::Browse,
    pub saving: bool,
    error: Option<String>,
}

pub fn start(app: &mut crate::app::App, template_id: Option<i64>)
{
    app.plan_form = State {
        date: crate::platform::today(),
        template_id,
        ..Default::default()
    };
    app.plans.confirm_delete = None;
    app.route = crate::app::Nav::NewPlan;
}

impl State
{
    pub fn from_plan(plan: &crate::model::Plan, app: &crate::app::App) -> Self
    {
        let body = app.user.as_ref().and_then(|u| u.body_weight);
        let items = plan
            .items
            .iter()
            .map(|item| {
                let exercise = app.plans.exercise(item.exercise_id)?;
                Some(Item::new(exercise, Some(item), body))
            })
            .collect::<Option<Vec<_>>>();
        let error = items
            .is_none()
            .then(|| crate::copy::plan::text(app.lang).missing_exercise.into());
        Self {
            id: Some(plan.id),
            date: plan.date.clone(),
            note: plan.note.clone(),
            items: items.unwrap_or_default(),
            error,
            ..Default::default()
        }
    }

    fn inputs(
        &self,
        plans: &super::plans::State,
        text: crate::copy::plan::Text,
    ) -> Result<Vec<crate::model::PlanItemInput>, &'static str>
    {
        let initial = |id, sets: Option<i64>, reps: Option<i64>| -> Result<_, &'static str> {
            let exercise = plans.exercise(id).ok_or(text.missing_exercise)?;
            Ok(crate::model::PlanItemInput {
                exercise_id: id,
                plan_sets: sets.or(Some(exercise.default_sets)),
                plan_reps: reps.or(Some(exercise.default_reps)),
                plan_weight: None,
                plan_rest: None,
                plan_key_points: Some(exercise.key_points.clone()),
                plan_note: None,
            })
        };
        let items = if self.id.is_some()
        {
            self.items
                .iter()
                .map(|item| item.input().ok_or(text.invalid_number))
                .collect::<Result<Vec<_>, _>>()?
        }
        else if let Some(id) = self.template_id
        {
            let template = plans
                .templates
                .iter()
                .find(|template| template.id == id)
                .ok_or(text.missing_exercise)?;
            template
                .items
                .iter()
                .map(|item| initial(item.exercise_id, item.plan_sets, item.plan_reps))
                .collect::<Result<Vec<_>, _>>()?
        }
        else
        {
            self.selected
                .iter()
                .map(|id| initial(*id, None, None))
                .collect::<Result<Vec<_>, _>>()?
        };
        if items.is_empty()
        {
            Err(text.no_items)
        }
        else
        {
            Ok(items)
        }
    }

    fn set_date(&mut self, value: String)
    {
        self.date = value;
        self.picker.close();
    }

    fn change_calendar(&mut self, change: crate::ui::calendar::Change)
    {
        if let Some(date) = self.picker.change(change, &self.date)
        {
            self.date = date;
        }
    }

    fn shortcut(&mut self, delta: i64)
    {
        let date = crate::platform::add_days(&crate::platform::today(), delta);
        self.picker.close();
        if let Some(date) = date
        {
            self.date = date;
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Date(String),
    Calendar(crate::ui::calendar::Change),
    DateShortcut(i64),
    Note(String),
    Template(Option<i64>),
    Browse(crate::ui::exercises::Change),
    Toggle(i64, bool),
    Pick(String),
    ItemSets(usize, String),
    ItemReps(usize, String),
    Load(usize, crate::weight::Change),
    ItemRest(usize, String),
    ItemKeyPoints(usize, String),
    ItemNote(usize, String),
    Move(usize, isize),
    Moved(i64, usize, usize, Result<(), crate::api::ApiError>),
    RemoveItem(usize),
    Save,
    Saved(Result<crate::model::Plan, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    let text = crate::copy::plan::text(app.lang);
    let state = &mut app.plan_form;
    if app.plans.deleting
        || state.saving && !matches!(message, Message::Moved(..) | Message::Saved(_))
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Date(value) => state.set_date(value),
        Message::Calendar(change) => state.change_calendar(change),
        Message::DateShortcut(delta) => state.shortcut(delta),
        Message::Note(value) => state.note = value,
        Message::Template(id) => state.template_id = id,
        Message::Browse(change) => state.browse.apply(app.lang, change),
        Message::Toggle(id, selected) =>
        {
            crate::ui::exercises::toggle(&mut state.selected, id, selected)
        },
        Message::Pick(label) =>
        {
            if let Some(exercise) = app
                .plans
                .exercises
                .iter()
                .find(|exercise| exercise.name == label)
                && !state
                    .items
                    .iter()
                    .any(|item| item.exercise_id == exercise.id)
            {
                let body = app.user.as_ref().and_then(|u| u.body_weight);
                state.items.push(Item::new(exercise, None, body));
                state.changed_items = true;
            }
        },
        Message::ItemSets(index, value) => state.items[index].sets = value,
        Message::ItemReps(index, value) => state.items[index].reps = value,
        Message::ItemRest(index, value) => state.items[index].rest = value,
        Message::ItemKeyPoints(index, value) => state.items[index].key_points = value,
        Message::ItemNote(index, value) => state.items[index].note = value,
        Message::Load(index, change) => state.items[index].load.update(change),
        Message::Move(index, delta) =>
        {
            let Some(target) = index
                .checked_add_signed(delta)
                .filter(|t| *t < state.items.len())
            else
            {
                return iced::Task::none();
            };
            if let (Some(id), Some(item_id)) = (state.id, state.items[index].saved_id)
                && !state.changed_items
            {
                let api = app.api.clone();
                let dir = if delta < 0 { "up" } else { "down" };
                state.saving = true;
                return iced::Task::perform(
                    async move { api.move_item("plans", id, item_id, dir).await },
                    move |result| {
                        crate::app::Message::PlanForm(Message::Moved(id, index, target, result))
                    },
                );
            }
            state.items.swap(index, target);
        },
        Message::Moved(id, index, target, result) =>
        {
            if state.id == Some(id) && state.saving
            {
                state.saving = false;
                if let Err(error) = result
                {
                    return crate::app::report_error(app, error);
                }
                state.items.swap(index, target);
                app.today.data = None;
            }
        },
        Message::RemoveItem(index) =>
        {
            if index < state.items.len()
            {
                state.items.remove(index);
                state.changed_items = true;
            }
        },
        Message::Save =>
        {
            if app.plans.fetch.pending()
                || app.plans.error.is_some()
                || app.phases.archived(app.plans.phase_id)
            {
                return iced::Task::none();
            }
            if !crate::platform::valid_date(state.date.trim())
            {
                state.error = Some(text.invalid_date.into());
                return iced::Task::none();
            }
            let items = match state.inputs(&app.plans, text)
            {
                Ok(items) => items,
                Err(message) =>
                {
                    state.error = Some(message.into());
                    return iced::Task::none();
                },
            };
            if app
                .plans
                .plans
                .iter()
                .any(|p| Some(p.id) != state.id && p.date == state.date.trim())
            {
                state.error = Some(text.date_exists_hint.into());
                return iced::Task::none();
            }
            let input = crate::model::PlanInput {
                date: state.date.trim().into(),
                note: state.note.clone(),
                items,
            };
            let api = app.api.clone();
            let id = state.id;
            let phase_id = app.plans.phase_id;
            state.saving = true;
            state.error = None;
            return iced::Task::perform(
                async move {
                    match id
                    {
                        Some(id) => api.plan_update(id, &input).await,
                        None => api.plan_create(phase_id, &input).await,
                    }
                },
                |result| crate::app::Message::PlanForm(Message::Saved(result)),
            );
        },
        Message::Saved(result) =>
        {
            state.saving = false;
            match result
            {
                Ok(plan) =>
                {
                    app.today.data = None;
                    let editing = state.id.is_some();
                    app.notify(crate::app::Notice::Saved);
                    if editing
                    {
                        return crate::app::navigate(app, crate::app::Nav::Plans);
                    }
                    app.plan_form = State::from_plan(&plan, app);
                    app.route = crate::app::Nav::PlanForm;
                },
                Err(error @ crate::api::ApiError::Unauthorized) =>
                {
                    return crate::app::report_error(app, error);
                },
                Err(error) => state.error = Some(error.to_string()),
            }
        },
    }
    iced::Task::none()
}

#[cfg(test)]
fn sample_plans() -> super::plans::State
{
    super::plans::State {
        exercises: serde_json::from_value(serde_json::json!([
            {"id": 4, "name": "row", "body_part": "back", "default_mode": "bar", "bar_weight": 20,
             "default_unit": "kg", "default_sets": 3, "default_reps": 8, "key_points": "A"},
            {"id": 5, "name": "press", "body_part": "chest", "default_mode": "std", "bar_weight": 0,
             "default_unit": "kg", "default_sets": 2, "default_reps": 10, "key_points": "B"}
        ]))
        .unwrap(),
        templates: serde_json::from_value(serde_json::json!([
            {"id": 1, "name": "T", "items": [
                {"id": 2, "exercise_id": 5, "exercise_name": "press", "plan_sets": 6},
                {"id": 3, "exercise_id": 4, "exercise_name": "row", "plan_reps": 12}
            ]}
        ]))
        .unwrap(),
        ..Default::default()
    }
}

#[cfg(test)]
#[test]
fn template_selection_overrides_manual_selection_without_losing_it()
{
    let plans = sample_plans();
    let text = crate::copy::plan::text(crate::i18n::Lang::Zh);
    let mut form = State::default();
    assert!(form.inputs(&plans, text).is_err());
    crate::ui::exercises::toggle(&mut form.selected, 4, true);
    crate::ui::exercises::toggle(&mut form.selected, 4, true);
    form.template_id = Some(1);
    let template = form.inputs(&plans, text).unwrap();
    assert_eq!(template.len(), 2);
    assert_eq!(template[0].exercise_id, 5);
    assert_eq!(
        (template[0].plan_sets, template[0].plan_reps),
        (Some(6), Some(10))
    );
    assert_eq!(
        (template[1].plan_sets, template[1].plan_reps),
        (Some(3), Some(12))
    );
    form.template_id = None;
    let manual = form.inputs(&plans, text).unwrap();
    assert_eq!(manual.len(), 1);
    assert_eq!(manual[0].exercise_id, 4);
    assert_eq!(manual[0].plan_key_points.as_deref(), Some("A"));
    assert_eq!(manual[0].plan_reps, Some(8));
    form.template_id = Some(99);
    assert!(form.inputs(&plans, text).is_err());
}

#[cfg(test)]
#[test]
fn browse_changes_keep_manual_selection_order()
{
    let plans = sample_plans();
    let mut form = State::default();
    for id in [5, 4]
    {
        crate::ui::exercises::toggle(&mut form.selected, id, true);
    }
    for change in [
        crate::ui::exercises::Change::Part("Chest".into()),
        crate::ui::exercises::Change::Query("row".into()),
        crate::ui::exercises::Change::More,
    ]
    {
        form.browse.apply(crate::i18n::Lang::En, change);
    }
    assert_eq!(form.selected, [5, 4]);
    let items = form
        .inputs(&plans, crate::copy::plan::text(crate::i18n::Lang::En))
        .unwrap();
    assert_eq!(
        items
            .iter()
            .map(|item| item.exercise_id)
            .collect::<Vec<_>>(),
        [5, 4]
    );
}

fn selection(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::plan::text(app.lang);
    let state = &app.plan_form;
    let mut content = iced::widget::column![].spacing(8);
    if !app.plans.templates.is_empty()
    {
        let selected = state.template_id.unwrap_or_default();
        content = content
            .push(crate::ui::section_title(text.from_template))
            .push(
                iced::widget::radio(text.manual, 0_i64, Some(selected), |_| {
                    crate::app::Message::PlanForm(Message::Template(None))
                })
                .style(crate::style::radio)
                .size(22)
                .spacing(10)
                .text_size(15),
            );
        for template in &app.plans.templates
        {
            content = content.push(
                iced::widget::radio(&template.name, template.id, Some(selected), |id| {
                    crate::app::Message::PlanForm(Message::Template(Some(id)))
                })
                .style(crate::style::radio)
                .size(22)
                .spacing(10)
                .text_size(15),
            );
            if selected == template.id
            {
                content = content.push(crate::ui::muted(
                    template
                        .items
                        .iter()
                        .map(|item| item.exercise_name.as_str())
                        .collect::<Vec<_>>()
                        .join(" / "),
                ));
            }
        }
    }
    if state.template_id.is_none()
    {
        content = content.push(crate::ui::exercises::checklist(
            app.lang,
            &app.plans.exercises,
            &state.selected,
            &state.browse,
            |change| crate::app::Message::PlanForm(Message::Browse(change)),
            |id, checked| crate::app::Message::PlanForm(Message::Toggle(id, checked)),
        ));
    }
    content.into()
}

fn editor(app: &crate::app::App, id: i64) -> crate::ui::El<'_>
{
    let text = crate::copy::plan::text(app.lang);
    let common = crate::copy::common(app.lang);
    let state = &app.plan_form;
    let browse = &state.browse;
    let change = |change: crate::ui::exercises::Change| {
        crate::app::Message::PlanForm(Message::Browse(change))
    };
    let mut content = iced::widget::column![crate::ui::exercises::filter(
        app.lang,
        &app.plans.exercises,
        browse.part.as_deref(),
        move |value| change(crate::ui::exercises::Change::Part(value)),
    )]
    .spacing(12);
    if app.plans.exercises.len() > crate::ui::exercises::PAGE
    {
        content = content.push(crate::ui::exercises::search(
            app.lang,
            &browse.query,
            move |query| change(crate::ui::exercises::Change::Query(query)),
        ));
    }
    let options = browse
        .candidates(&app.plans.exercises, |id| {
            state.items.iter().any(|item| item.exercise_id == id)
        })
        .map(|exercise| exercise.name.clone())
        .collect();
    content = content.push(crate::ui::pick_field(
        text.add_exercise,
        options,
        None,
        |label| crate::app::Message::PlanForm(Message::Pick(label)),
    ));
    for (index, item) in state.items.iter().enumerate()
    {
        let send = crate::app::Message::PlanForm;
        let mut card = iced::widget::column![
            crate::ui::navigation::title(&item.name, 17),
            crate::ui::action_row([
                crate::ui::ghost_button(text.move_up, send(Message::Move(index, -1))),
                crate::ui::ghost_button(text.move_down, send(Message::Move(index, 1))),
                crate::ui::ghost_button(common.remove, send(Message::RemoveItem(index))),
            ]),
        ]
        .spacing(8);
        if let Some(exercise) = app.plans.exercise(item.exercise_id)
            && let Some(last) = &exercise.last_record
        {
            let observed = common.observed_label(
                &last.mode,
                last.weight,
                exercise.bar_weight,
                app.user.as_ref().and_then(|u| u.body_weight),
                &exercise.default_unit,
            );
            card = card.push(crate::ui::muted(format!(
                "{} · {} kg · {observed}",
                last.record_date, last.weight
            )));
            if !last.strategy.is_empty()
            {
                card = card.push(crate::ui::stat_line(
                    crate::copy::today::text(app.lang).strategy_hint,
                    last.strategy.as_str(),
                ));
            }
        }
        let counts = iced::widget::row![
            crate::ui::load::counter(common.sets, "", &item.sets, 1, move |value| send(
                Message::ItemSets(index, value)
            ),),
            crate::ui::load::counter(common.reps, "", &item.reps, 1, move |value| send(
                Message::ItemReps(index, value)
            ),),
        ]
        .spacing(10);
        let rest = crate::ui::load::counter(
            crate::copy::record::text(app.lang).rest_seconds,
            "",
            &item.rest,
            15,
            move |value| send(Message::ItemRest(index, value)),
        );
        card = card
            .push(crate::ui::text_field(
                text.item_note,
                "",
                &item.note,
                move |value| send(Message::ItemNote(index, value)),
                crate::keyboard::Kind::Text,
            ))
            .push(crate::ui::load::fields(
                app.lang,
                &item.load,
                move |change| send(Message::Load(index, change)),
            ));
        card = if app.window_size.width < 580.0
        {
            card.push(counts).push(rest)
        }
        else
        {
            card.push(counts.push(rest))
        };
        card = card.push(crate::ui::text_field(
            common.key_points,
            "",
            &item.key_points,
            move |value| send(Message::ItemKeyPoints(index, value)),
            crate::keyboard::Kind::Text,
        ));
        content = content.push(crate::ui::flat_card(card));
    }
    if app.plans.confirm_delete == Some(id)
    {
        content = content.push(super::plans::delete_confirmation(app.lang, id));
    }
    else
    {
        content = content.push(crate::ui::centered(crate::ui::danger_outline_button(
            text.delete_plan,
            crate::app::Message::Plans(super::plans::Message::Delete(id)),
        )));
    }
    content.into()
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::plan::text(app.lang);
    let common = crate::copy::common(app.lang);
    let state = &app.plan_form;
    let title = if state.id.is_some()
    {
        text.edit_title
    }
    else
    {
        text.create_title
    };
    if app.phases.archived(app.plans.phase_id)
    {
        let list = iced::widget::column![
            crate::ui::section_title(&state.date),
            crate::ui::muted(crate::copy::phase::text(app.lang).archived_hint),
            crate::ui::muted(&state.note),
        ]
        .spacing(12)
        .extend(state.items.iter().map(|item| {
            crate::ui::card(
                iced::widget::column![
                    crate::ui::section_title(&item.name),
                    crate::ui::muted(format!(
                        "{}*{} · {}",
                        item.sets,
                        item.reps,
                        item.load
                            .actual
                            .map_or_else(|| common.not_set.into(), |kg| format!("{kg} kg"))
                    )),
                    crate::ui::muted(&item.note),
                    crate::ui::muted(&item.key_points),
                ]
                .spacing(6),
            )
        }));
        return crate::ui::detail_page(app, text.title, crate::app::Nav::Plans, list.into());
    }
    if app.plans.fetch.pending()
    {
        return crate::ui::detail_page(
            app,
            title,
            crate::app::Nav::Plans,
            crate::ui::loading(common.loading),
        );
    }
    if let Some(error) = &app.plans.error
    {
        let retry = crate::ui::secondary_button(
            common.retry,
            crate::app::Message::Plans(super::plans::Message::Refresh),
        );
        return crate::ui::detail_page(
            app,
            title,
            crate::app::Nav::Plans,
            crate::ui::error_card(app.lang, error, Some(retry)),
        );
    }
    let content = iced::widget::column![
        crate::ui::muted(app.plans.phase_name.as_str()),
        state.picker.view(
            app.lang,
            common.date,
            "YYYY-MM-DD",
            &state.date,
            |value| crate::app::Message::PlanForm(Message::Date(value)),
            |change| crate::app::Message::PlanForm(Message::Calendar(change)),
        ),
        crate::ui::action_row([
            crate::ui::ghost_button(
                text.today_date,
                crate::app::Message::PlanForm(Message::DateShortcut(0))
            ),
            crate::ui::ghost_button(
                text.tomorrow_date,
                crate::app::Message::PlanForm(Message::DateShortcut(1))
            ),
            crate::ui::ghost_button(
                text.yesterday_date,
                crate::app::Message::PlanForm(Message::DateShortcut(-1))
            ),
        ]),
        crate::ui::text_field(
            text.plan_note,
            "",
            &state.note,
            |value| crate::app::Message::PlanForm(Message::Note(value)),
            crate::keyboard::Kind::Text
        ),
        match state.id
        {
            Some(id) => editor(app, id),
            None => selection(app),
        },
    ]
    .spacing(10);
    let submit = if state.saving || app.plans.deleting
    {
        common.saving
    }
    else if state.id.is_some()
    {
        common.save
    }
    else
    {
        text.create
    };
    crate::ui::form_page(
        app,
        title,
        crate::app::Nav::Plans,
        content.into(),
        crate::ui::form_action(
            submit,
            state.saving || app.plans.deleting,
            state.error.as_deref(),
            crate::app::Message::PlanForm(Message::Save),
        ),
    )
}

#[cfg(test)]
#[test]
fn date_picker_closes_on_input_shortcut_and_pick()
{
    let mut state = State {
        date: "2024-02-29".to_string(),
        ..Default::default()
    };
    state.change_calendar(crate::ui::calendar::Change::Toggle);
    assert_eq!(state.picker.month(), Some((2024, 2)));
    state.change_calendar(crate::ui::calendar::Change::Next);
    assert_eq!(state.picker.month(), Some((2024, 3)));
    state.change_calendar(crate::ui::calendar::Change::Previous);
    state.change_calendar(crate::ui::calendar::Change::Previous);
    assert_eq!(state.picker.month(), Some((2024, 1)));
    state.change_calendar(crate::ui::calendar::Change::Previous);
    assert_eq!(state.picker.month(), Some((2023, 12)));
    state.set_date("2025-12-31".into());
    assert_eq!(state.date, "2025-12-31");
    assert_eq!(state.picker.month(), None);
    state.change_calendar(crate::ui::calendar::Change::Toggle);
    state.change_calendar(crate::ui::calendar::Change::Next);
    assert_eq!(state.picker.month(), Some((2026, 1)));
    state.shortcut(0);
    assert_eq!(state.date, crate::platform::today());
    assert_eq!(state.picker.month(), None);
    state.change_calendar(crate::ui::calendar::Change::Toggle);
    state.change_calendar(crate::ui::calendar::Change::Pick("2024-02-29".into()));
    assert_eq!(state.date, "2024-02-29");
    assert_eq!(state.picker.month(), None);
}
