#[derive(Debug, Clone, Default)]
pub struct State
{
    pub plan_id: i64,
    pub item_id: i64,
    pub exercise_id: i64,
    pub exercise_name: String,
    pub body_part: String,
    pub last: Option<crate::model::LastRecord>,
    pub record_id: Option<i64>,
    pub load: crate::weight::Load,
    pub sets: String,
    pub reps: String,
    pub rest: String,
    pub feeling: String,
    pub strategy: String,
    pub key_points: String,
    pub completed: bool,
    pub sync_defaults: bool,
    pub config_saving: bool,
    config_changed: bool,
    pub saving: bool,
    stale_plan: bool,
    pub error: Option<String>,
    pub confirm_delete: bool,
}

impl State
{
    pub fn from_item(
        today: &str,
        plan_id: i64,
        item: &crate::model::TodayItem,
        body: Option<f64>,
    ) -> Self
    {
        let today_record = item
            .last_record
            .as_ref()
            .filter(|record| record.record_date == today);
        let previous = item.previous_completed.as_ref();
        let last = today_record.filter(|record| record.completed).or(previous);
        let weight = today_record
            .map(|record| record.weight)
            .or(item.plan_weight)
            .or_else(|| previous.map(|record| record.weight));
        let sets = today_record
            .map(|record| record.sets)
            .or(item.plan_sets)
            .or_else(|| previous.map(|record| record.sets));
        let reps = today_record
            .map(|record| record.reps)
            .or(item.plan_reps)
            .or_else(|| previous.map(|record| record.reps));
        let rest = today_record
            .map(|record| record.rest)
            .or(item.plan_rest)
            .or_else(|| previous.map(|record| record.rest));
        let mode = today_record
            .or(previous)
            .map_or(item.default_mode.as_str(), |record| &record.mode);
        let key_points = today_record
            .map(|record| &record.key_points)
            .or(item.plan_key_points.as_ref())
            .or_else(|| previous.map(|record| &record.key_points))
            .unwrap_or(&item.default_key_points);
        let mut load =
            crate::weight::Load::new(mode, &item.default_unit, item.bar_weight, body, weight);
        if today_record.is_none()
        {
            load.recalculate();
        }
        let field = |value: Option<i64>| value.map(|v| v.to_string()).unwrap_or_default();

        Self {
            plan_id,
            item_id: item.id,
            exercise_id: item.exercise_id,
            exercise_name: item.exercise_name.clone(),
            body_part: item.body_part.clone(),
            last: last.cloned(),
            record_id: today_record.map(|record| record.id),
            load,
            sets: field(sets),
            reps: field(reps),
            rest: field(rest),
            feeling: today_record
                .map(|record| record.feeling.clone())
                .unwrap_or_default(),
            strategy: today_record
                .map(|record| record.strategy.clone())
                .unwrap_or_default(),
            key_points: key_points.clone(),
            completed: today_record.is_some_and(|record| record.completed),
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Load(crate::weight::Change),
    Sets(String),
    Reps(String),
    Rest(String),
    Feeling(String),
    Strategy(String),
    KeyPoints(String),
    Completed(bool),
    SyncDefaults(bool),
    Save,
    Saved(Result<serde_json::Value, crate::api::ApiError>),
    Delete,
    DeleteConfirm,
    DeleteCancel,
    Deleted(Result<serde_json::Value, crate::api::ApiError>),
    ConfigSaved(i64, Result<serde_json::Value, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    let text = crate::copy::record::text(app.lang);
    if app.record.stale_plan
        || app.record.saving && !matches!(message, Message::Saved(_) | Message::Deleted(_))
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Load(change) =>
        {
            let config_changed = matches!(
                change,
                crate::weight::Change::Mode(_)
                    | crate::weight::Change::Unit(_)
                    | crate::weight::Change::Bar(_)
            );
            app.record.load.update(change);
            if config_changed && app.record.config_saving
            {
                app.record.config_changed = true;
                iced::Task::none()
            }
            else if config_changed
            {
                save_config(app)
            }
            else
            {
                iced::Task::none()
            }
        },
        Message::Sets(value) =>
        {
            app.record.sets = value;
            iced::Task::none()
        },
        Message::Reps(value) =>
        {
            app.record.reps = value;
            iced::Task::none()
        },
        Message::Rest(value) =>
        {
            app.record.rest = value;
            iced::Task::none()
        },
        Message::Feeling(value) =>
        {
            app.record.feeling = value;
            iced::Task::none()
        },
        Message::Strategy(value) =>
        {
            app.record.strategy = value;
            iced::Task::none()
        },
        Message::KeyPoints(value) =>
        {
            app.record.key_points = value;
            iced::Task::none()
        },
        Message::Completed(value) =>
        {
            app.record.completed = value;
            iced::Task::none()
        },
        Message::SyncDefaults(value) =>
        {
            app.record.sync_defaults = value;
            iced::Task::none()
        },
        Message::Save | Message::Delete if app.record.config_saving => iced::Task::none(),
        Message::Save =>
        {
            let load = &app.record.load;
            let Some(weight) = load.actual.filter(|_| load.valid())
            else
            {
                app.record.error = Some(text.invalid_weight.into());
                return iced::Task::none();
            };
            let sets = app.record.sets.trim().parse::<i64>();
            let reps = app.record.reps.trim().parse::<i64>();
            let rest = app.record.rest.trim().parse::<i64>();
            let (Ok(sets), Ok(reps), Ok(rest)) = (sets, reps, rest)
            else
            {
                app.record.error = Some(text.invalid_sets.into());
                return iced::Task::none();
            };
            if weight < 0.0 || sets < 0 || reps < 0 || rest < 0
            {
                app.record.error = Some(text.invalid_sets.to_string());
                return iced::Task::none();
            }
            let input = crate::model::RecordInput {
                weight,
                sets,
                reps,
                rest,
                feeling: app.record.feeling.clone(),
                strategy: app.record.strategy.clone(),
                key_points: app.record.key_points.clone(),
                completed: app.record.completed,
                mode: load.mode.clone(),
                bar_weight: load.bar,
                unit: load.unit.clone(),
                sync_defaults: app.record.sync_defaults,
            };
            let api = app.api.clone();
            let plan_id = app.record.plan_id;
            let item_id = app.record.item_id;
            app.record.saving = true;
            app.record.error = None;
            iced::Task::perform(
                async move { api.record_upsert(plan_id, item_id, &input).await },
                |result| crate::app::Message::Record(Message::Saved(result)),
            )
        },
        Message::Saved(result) => match result
        {
            Ok(_) =>
            {
                app.record.saving = false;
                app.notify(
                    if app.record.completed
                    {
                        crate::app::Notice::Completed
                    }
                    else
                    {
                        crate::app::Notice::Saved
                    },
                );
                refresh_training(app)
            },
            Err(crate::api::ApiError::Api(403 | 404 | 409, _)) =>
            {
                app.record.saving = false;
                app.record.stale_plan = true;
                iced::Task::none()
            },
            Err(error) =>
            {
                app.record.saving = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.record.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::Delete =>
        {
            if !app.record.confirm_delete
            {
                return iced::Task::none();
            }
            let Some(id) = app.record.record_id
            else
            {
                return iced::Task::none();
            };
            app.record.saving = true;
            let api = app.api.clone();
            iced::Task::perform(async move { api.record_delete(id).await }, |result| {
                crate::app::Message::Record(Message::Deleted(result))
            })
        },
        Message::DeleteConfirm =>
        {
            app.record.confirm_delete = true;
            iced::Task::none()
        },
        Message::DeleteCancel =>
        {
            app.record.confirm_delete = false;
            iced::Task::none()
        },
        Message::ConfigSaved(id, _) if app.record.item_id != id => iced::Task::none(),
        Message::ConfigSaved(_, result) =>
        {
            app.record.config_saving = false;
            if result.is_ok()
            {
                app.stats.stale = true;
            }
            if std::mem::take(&mut app.record.config_changed)
            {
                return save_config(app);
            }
            match result
            {
                Ok(_) => iced::Task::none(),
                Err(error @ crate::api::ApiError::Unauthorized) =>
                {
                    crate::app::report_error(app, error)
                },
                Err(other) =>
                {
                    app.record.error = Some(other.to_string());
                    iced::Task::none()
                },
            }
        },
        Message::Deleted(result) =>
        {
            app.record.saving = false;
            match result
            {
                Ok(_) =>
                {
                    app.record.confirm_delete = false;
                    app.notify(crate::app::Notice::Deleted);
                    refresh_training(app)
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
    }
}

#[cfg(test)]
#[test]
fn draft_overrides_plan_but_is_not_the_reference()
{
    let mut item: crate::model::TodayItem = serde_json::from_value(serde_json::json!({
        "id": 2, "exercise_id": 11, "exercise_name": "press", "body_part": "chest",
        "plan_sets": 5, "plan_weight": 75.0, "default_mode": "bar", "bar_weight": 20.0,
        "default_unit": "kg", "default_key_points": "default",
        "previous_completed": {
            "id": 91, "record_date": "2026-06-01", "weight": 70.0,
            "sets": 3, "reps": 8, "rest": 90, "completed": true, "mode": "bar",
            "feeling": "past", "strategy": "past", "key_points": "previous"
        },
        "last_record": {
            "id": 94, "record_date": "2026-06-03", "weight": 72.25,
            "sets": 2, "reps": 6, "rest": 60, "completed": false, "mode": "bar",
            "feeling": "today", "strategy": "new", "key_points": "current"
        }
    }))
    .unwrap();
    let draft = State::from_item("2026-06-03", 5, &item, None);
    assert_eq!(draft.last.unwrap().id, 91);
    assert_eq!(draft.record_id, Some(94));
    assert_eq!(draft.load.actual, Some(72.25));
    assert_eq!(
        (
            draft.sets.as_str(),
            draft.reps.as_str(),
            draft.rest.as_str()
        ),
        ("2", "6", "60")
    );
    assert_eq!(draft.key_points, "current");
    assert_eq!(draft.strategy, "new");
    item.last_record = None;
    let new = State::from_item("2026-06-03", 5, &item, None);
    assert_eq!(new.record_id, None);
    assert_eq!(new.load.observed, "27.5");
    assert_eq!(
        (new.sets.as_str(), new.reps.as_str(), new.rest.as_str()),
        ("5", "8", "90")
    );
    assert!(new.feeling.is_empty() && new.strategy.is_empty() && !new.completed);
    assert_eq!(new.key_points, "previous");
    item.previous_completed = None;
    let first = State::from_item("2026-06-03", 5, &item, None);
    assert!(first.last.is_none() && first.rest.is_empty());
    assert_eq!(first.key_points, "default");
}

fn refresh_training(app: &mut crate::app::App) -> iced::Task<crate::app::Message>
{
    app.history.fetch.finish();
    app.history.calendar = None;
    app.today.data = None;
    crate::app::navigate(app, crate::app::Nav::Home(crate::app::Tab::Today))
}

fn save_config(app: &mut crate::app::App) -> iced::Task<crate::app::Message>
{
    app.record.config_saving = true;
    let item_id = app.record.item_id;
    let api = app.api.clone();
    let id = app.record.exercise_id;
    let mode = app.record.load.mode.clone();
    let bar_weight = app.record.load.bar;
    let unit = app.record.load.unit.clone();
    iced::Task::perform(
        async move { api.exercise_config(id, &mode, bar_weight, &unit).await },
        move |result| crate::app::Message::Record(Message::ConfigSaved(item_id, result)),
    )
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::record::text(app.lang);
    let common = crate::copy::common(app.lang);
    let state = &app.record;
    let mut content = iced::widget::column![].spacing(14);

    let Some((plan, item)) = app.today.item(state.plan_id, state.item_id)
    else
    {
        return crate::ui::detail_page(
            app,
            &state.exercise_name,
            crate::app::Nav::Home(crate::app::Tab::Today),
            crate::ui::empty_card(crate::copy::today::text(app.lang).plan_missing, "", None),
        );
    };
    let body_weight = app.user.as_ref().and_then(|user| user.body_weight);
    let mut target = iced::widget::column![
        iced::widget::row![
            iced::widget::text(text.plan_values)
                .size(13)
                .color(crate::style::SUBTLE)
                .width(iced::Length::Fill),
        ]
        .extend(
            item.plan_rest
                .map(|seconds| crate::ui::muted(common.rest_time(Some(seconds))))
        )
        .push(crate::ui::badge(
            crate::i18n::part_label(app.lang, &state.body_part),
            crate::style::PRIMARY_LIGHT
        ))
        .spacing(10)
        .align_y(iced::Alignment::Center),
        iced::widget::text(common.plan_line(item, body_weight))
            .size(16)
            .font(crate::style::bold())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .color(crate::style::TEXT),
    ]
    .spacing(8);
    if let Some(points) = item
        .plan_key_points
        .as_deref()
        .filter(|points| !points.trim().is_empty())
    {
        target = target.push(crate::ui::muted(points));
    }
    content = content.push(crate::ui::hero_card(target));

    if !plan.note.trim().is_empty()
        || item
            .plan_note
            .as_deref()
            .is_some_and(|note| !note.trim().is_empty())
    {
        let mut notes = iced::widget::column![].spacing(6);
        if !plan.note.trim().is_empty()
        {
            notes = notes
                .push(
                    iced::widget::text(text.plan_note)
                        .size(13)
                        .color(crate::style::SUBTLE),
                )
                .push(
                    iced::widget::text(plan.note.as_str())
                        .size(14)
                        .color(crate::style::TEXT),
                );
        }
        if let Some(note) = item
            .plan_note
            .as_deref()
            .filter(|note| !note.trim().is_empty())
        {
            notes = notes
                .push(
                    iced::widget::text(text.item_note)
                        .size(13)
                        .color(crate::style::SUBTLE),
                )
                .push(iced::widget::text(note).size(14).color(crate::style::TEXT));
        }
        content = content.push(crate::ui::flat_card(notes));
    }

    if let Some(last) = &state.last
    {
        content = content.push(crate::ui::flat_card(
            iced::widget::column![
                crate::ui::muted(format!("{} · {}", text.last_values, last.record_date)),
                crate::ui::section_title(common.volume(last.sets, last.reps, last.weight)),
                crate::ui::muted(common.observed_label(
                    &last.mode,
                    last.weight,
                    item.bar_weight,
                    body_weight,
                    &item.default_unit
                )),
            ]
            .extend(crate::ui::notes(
                &common,
                &last.feeling,
                &last.strategy,
                &last.key_points,
            ))
            .spacing(5),
        ));
    }

    let form = iced::widget::column![
        crate::ui::section_header_with_action(
            text.actual_values,
            crate::ui::checkbox_field(common.completed, state.completed, |value| {
                crate::app::Message::Record(Message::Completed(value))
            }),
        ),
        crate::ui::load::fields(app.lang, &state.load, |change| crate::app::Message::Record(
            Message::Load(change)
        )),
        iced::widget::row![
            crate::ui::load::counter(common.sets, "3", &state.sets, 1, |value| {
                crate::app::Message::Record(Message::Sets(value))
            },),
            crate::ui::load::counter(common.reps, "8", &state.reps, 1, |value| {
                crate::app::Message::Record(Message::Reps(value))
            },),
        ]
        .spacing(10),
        crate::ui::checkbox_field(text.sync_defaults, state.sync_defaults, |value| {
            crate::app::Message::Record(Message::SyncDefaults(value))
        }),
        crate::ui::load::counter(text.rest_seconds, "90", &state.rest, 15, |value| {
            crate::app::Message::Record(Message::Rest(value))
        },),
        crate::ui::text_field(
            common.feeling,
            text.feeling_hint,
            &state.feeling,
            |value| crate::app::Message::Record(Message::Feeling(value)),
            crate::keyboard::Kind::Text,
        ),
        crate::ui::text_field(
            common.strategy,
            text.strategy_hint,
            &state.strategy,
            |value| crate::app::Message::Record(Message::Strategy(value)),
            crate::keyboard::Kind::Text,
        ),
        crate::ui::text_field(
            common.key_points,
            text.key_points_hint,
            &state.key_points,
            |value| crate::app::Message::Record(Message::KeyPoints(value)),
            crate::keyboard::Kind::Text,
        ),
    ]
    .spacing(12);
    let mut details = iced::widget::column![crate::ui::card(form)].spacing(14);

    if let Some(chart) = crate::pages::stats::inline_chart(app)
    {
        if app.is_wide()
        {
            content = content.push(chart);
        }
        else
        {
            details = details.push(chart);
        }
    }

    details = details.push(crate::ui::wide_secondary_button(
        text.trend,
        crate::app::Message::OpenStats(state.exercise_id, state.exercise_name.clone()),
    ));

    if state.record_id.is_some() && !state.stale_plan
    {
        if state.confirm_delete
        {
            details = details.push(crate::ui::flat_card(
                iced::widget::column![
                    iced::widget::text(text.confirm_delete)
                        .size(14)
                        .color(crate::style::TEXT),
                    crate::ui::action_row([
                        crate::ui::danger_button(
                            common.yes,
                            crate::app::Message::Record(Message::Delete),
                        ),
                        crate::ui::secondary_button(
                            common.no,
                            crate::app::Message::Record(Message::DeleteCancel),
                        ),
                    ]),
                ]
                .spacing(10),
            ));
        }
        else
        {
            details = details.push(crate::ui::centered(crate::ui::danger_outline_button(
                text.delete_record,
                crate::app::Message::Record(Message::DeleteConfirm),
            )));
        }
    }

    let back = crate::app::Nav::Home(crate::app::Tab::Today);
    let action = if state.stale_plan
    {
        crate::ui::form_action(
            text.reopen_today,
            false,
            Some(text.stale_plan),
            crate::app::Message::Nav(back),
        )
    }
    else
    {
        crate::ui::form_action(
            if state.saving || state.config_saving
            {
                common.saving
            }
            else
            {
                text.save_record
            },
            state.saving || state.config_saving,
            state.error.as_deref(),
            crate::app::Message::Record(Message::Save),
        )
    };
    crate::ui::form_page(
        app,
        state.exercise_name.as_str(),
        back,
        crate::ui::split(app, content, details),
        action,
    )
}
