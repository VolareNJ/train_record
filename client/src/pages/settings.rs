#[derive(Debug, Clone, Default)]
pub struct State
{
    pub body_weight: String,
    pub saving: bool,
    dirty: bool,
    pub error: Option<String>,
    pub confirm_logout: bool,
    pub fetch: super::Fetch,
    pub dashboard: Option<crate::model::Dashboard>,
}

impl State
{
    pub fn sync(&mut self, user: &Option<crate::model::User>)
    {
        if !self.dirty
            && !self.saving
            && let Some(user) = user
        {
            self.body_weight = user
                .body_weight
                .map(|value| format!("{value:.1}"))
                .unwrap_or_default();
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    BodyWeight(String),
    Save,
    Saved(Result<crate::model::User, crate::api::ApiError>),
    Language(&'static str),
    ReduceMotion(bool),
    LogoutConfirm,
    LogoutCancel,
    Logout,
    Users,
    Backup,
    Dashboard,
    DashboardLoaded(Result<crate::model::Dashboard, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    let text = crate::copy::settings::text(app.lang);
    match message
    {
        Message::BodyWeight(value) =>
        {
            app.settings.body_weight = value;
            app.settings.dirty = true;
            app.settings.error = None;
            iced::Task::none()
        },
        Message::Save if app.settings.saving => iced::Task::none(),
        Message::Save =>
        {
            let value = app.settings.body_weight.trim();
            let weight = if value.is_empty()
            {
                None
            }
            else
            {
                match value.parse::<f64>()
                {
                    Ok(weight) if (0.0..=500.0).contains(&weight) => Some(weight),
                    _ =>
                    {
                        app.settings.error = Some(text.invalid_weight.to_string());
                        return iced::Task::none();
                    },
                }
            };
            let api = app.api.clone();
            app.settings.saving = true;
            app.settings.dirty = false;
            app.settings.error = None;
            iced::Task::perform(async move { api.update_me(weight).await }, |result| {
                crate::app::Message::Settings(Message::Saved(result))
            })
        },
        Message::Saved(_) if !app.settings.saving => iced::Task::none(),
        Message::Saved(result) => match result
        {
            Ok(user) =>
            {
                app.user = Some(user);
                app.settings.saving = false;
                app.settings.sync(&app.user);
                if !app.settings.dirty
                {
                    app.notify(crate::app::Notice::Saved);
                }
                iced::Task::none()
            },
            Err(error) =>
            {
                app.settings.saving = false;
                app.settings.dirty = true;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.settings.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
        Message::ReduceMotion(reduce) =>
        {
            app.reduce_motion = reduce;
            crate::platform::save_reduce_motion(reduce);
            iced::Task::none()
        },
        Message::Language(label) =>
        {
            let lang = if label == crate::i18n::Lang::En.label()
            {
                crate::i18n::Lang::En
            }
            else
            {
                crate::i18n::Lang::Zh
            };
            iced::Task::done(crate::app::Message::SetLang(lang))
        },
        Message::LogoutConfirm =>
        {
            app.settings.confirm_logout = true;
            iced::Task::none()
        },
        Message::LogoutCancel =>
        {
            app.settings.confirm_logout = false;
            iced::Task::none()
        },
        Message::Logout => iced::Task::done(crate::app::Message::Logout),
        Message::Users => crate::app::navigate(app, crate::app::Nav::AdminUsers),
        Message::Backup => crate::app::navigate(app, crate::app::Nav::Backup),
        Message::Dashboard =>
        {
            app.settings.dashboard = None;
            let api = app.api.clone();
            let task = iced::Task::perform(async move { api.dashboard().await }, |result| {
                crate::app::Message::Settings(Message::DashboardLoaded(result))
            });
            app.settings.fetch.start(task)
        },
        Message::DashboardLoaded(result) =>
        {
            app.settings.fetch.finish();
            match result
            {
                Ok(dashboard) =>
                {
                    app.settings.dashboard = Some(dashboard);
                    iced::Task::none()
                },
                Err(error) => crate::app::report_error(app, error),
            }
        },
    }
}

fn workout<'a>(
    app: &'a crate::app::App,
    phase: Option<&'a crate::model::DashboardPhase>,
) -> crate::ui::El<'a>
{
    let text = crate::copy::settings::text(app.lang);
    let common = crate::copy::common(app.lang);
    let narrow = app.window_size.width < 360.0;
    let (title, caption) = match phase
    {
        Some(phase) => (
            phase.name.as_str(),
            crate::ui::badge(common.days_text(phase.days), crate::style::PRIMARY_LIGHT),
        ),
        None => (
            crate::copy::today::text(app.lang).phase_missing,
            crate::ui::muted(crate::copy::today::text(app.lang).phase_missing_hint),
        ),
    };
    let roomy = app.is_wide() && app.window_size.width >= 1024.0;
    let compact = narrow || (app.is_wide() && !roomy);
    let headline = iced::widget::row![
        iced::widget::column![
            crate::ui::navigation::title(title, if compact { 20 } else { 24 }),
            caption,
        ]
        .spacing(10)
        .width(iced::Length::Fill),
        iced::widget::container(crate::ui::backdrop::equipment(
            if roomy { 119.0 } else { 92.0 },
            app.reduce_motion,
        ))
        .width(
            if compact
            {
                96
            }
            else if roomy
            {
                162
            }
            else
            {
                121
            }
        ),
    ]
    .spacing(6)
    .align_y(iced::Alignment::Center);
    let Some(phase) = phase
    else
    {
        return crate::ui::hero_card(
            iced::widget::column![
                headline,
                crate::ui::create_button(
                    crate::copy::phase::text(app.lang).new_phase,
                    crate::app::Message::Phases(crate::pages::phases::Message::New),
                ),
            ]
            .spacing(12),
        );
    };
    let start = iced::widget::button(
        iced::widget::row![
            crate::icon::Icon::Train.draw(21, crate::style::INK),
            iced::widget::text(text.workout)
                .size(17)
                .font(crate::style::bold())
                .width(iced::Length::Fill),
            crate::icon::Icon::Go.draw(21, crate::style::INK),
        ]
        .height(52)
        .align_y(iced::Alignment::Center)
        .spacing(10),
    )
    .padding([0, 16])
    .style(crate::style::primary_button)
    .on_press(crate::app::Message::Tab(crate::app::Tab::Today));
    let actions = crate::ui::action_row([
        crate::ui::wide_secondary_button(
            text.plans,
            crate::app::Message::OpenPlans(phase.id, phase.name.clone()),
        ),
        crate::ui::wide_secondary_button(
            text.templates,
            crate::app::Message::Phases(crate::pages::phases::Message::Templates(
                phase.id,
                phase.name.clone(),
            )),
        ),
    ]);
    crate::ui::hero_card(iced::widget::column![headline, start, actions].spacing(12))
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::settings::text(app.lang);
    let common = crate::copy::common(app.lang);
    let user = app.user.as_ref();

    let mut profile = iced::widget::column![].spacing(14);
    if let Some(dashboard) = &app.settings.dashboard
    {
        profile = profile.push(workout(app, dashboard.current_phase.as_ref()));
        let week = &dashboard.week;
        let has_activity =
            week.len() == 7 && week.iter().any(crate::model::ActivityDay::has_records);
        if has_activity
        {
            profile = profile.push(crate::ui::activity::view(app, week));
        }
        let overview = iced::widget::column![
            crate::ui::section_title(text.overview),
            crate::ui::action_row([
                crate::ui::metric_tile(
                    text.phases,
                    dashboard.active_phase_count,
                    crate::style::PRIMARY_LIGHT
                ),
                crate::ui::metric_tile(
                    text.exercises,
                    dashboard.exercise_count,
                    crate::style::SUCCESS
                ),
            ]),
            crate::ui::action_row([
                crate::ui::metric_tile(
                    text.templates,
                    dashboard.template_count,
                    crate::style::WARN
                ),
                crate::ui::metric_tile(text.plans, dashboard.plan_count, crate::style::TEXT),
            ]),
            crate::ui::action_row([
                crate::ui::wide_secondary_button(
                    text.phases_plans,
                    crate::app::Message::Tab(crate::app::Tab::Training),
                ),
                crate::ui::wide_secondary_button(
                    text.library,
                    crate::app::Message::Tab(crate::app::Tab::Library),
                ),
            ]),
        ]
        .extend((!has_activity).then(|| {
            crate::ui::wide_secondary_button(
                text.history,
                crate::app::Message::Tab(crate::app::Tab::History),
            )
        }))
        .spacing(8);
        profile = profile.push(crate::ui::card(overview));
    }
    else if app.settings.fetch.pending()
    {
        profile = profile.push(crate::ui::loading(common.loading));
    }
    else
    {
        profile = profile.push(crate::ui::wide_secondary_button(
            common.retry,
            crate::app::Message::Settings(Message::Dashboard),
        ));
    }
    let mut content = iced::widget::column![].spacing(14);
    let account = iced::widget::column![
        iced::widget::row![
            crate::ui::section_title(common.account),
            iced::widget::space().width(iced::Length::Fill),
            crate::ui::badge(
                if user.is_some_and(|user| user.is_admin)
                {
                    common.admin
                }
                else
                {
                    common.account
                },
                if user.is_some_and(|user| user.is_admin)
                {
                    crate::style::WARN
                }
                else
                {
                    crate::style::MUTED
                },
            ),
        ]
        .align_y(iced::Alignment::Center),
        iced::widget::row![
            iced::widget::text(
                user.map(|user| user.username.as_str())
                    .unwrap_or(common.unknown)
            )
            .size(22)
            .width(iced::Length::Fill)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .font(crate::style::bold())
            .color(crate::style::TEXT),
            iced::widget::text(format!("ID {}", user.map(|user| user.id).unwrap_or(0)))
                .size(13)
                .color(crate::style::SUBTLE),
        ]
        .spacing(8)
        .align_y(iced::Alignment::End),
        crate::ui::text_field(
            text.body_weight,
            text.body_weight_hint,
            &app.settings.body_weight,
            |value| crate::app::Message::Settings(Message::BodyWeight(value)),
            crate::keyboard::Kind::Decimal,
        ),
        crate::ui::wide_secondary_button_enabled(
            if app.settings.saving
            {
                common.saving
            }
            else
            {
                common.save
            },
            if app.settings.saving
            {
                None
            }
            else
            {
                Some(crate::app::Message::Settings(Message::Save))
            },
        ),
    ]
    .spacing(10);
    content = content.push(crate::ui::card(account));

    if let Some(error) = &app.settings.error
    {
        content = content.push(crate::ui::error_card(app.lang, error, None));
    }

    let preferences = iced::widget::column![
        crate::ui::section_title(text.preferences),
        iced::widget::row![
            iced::widget::text(common.language)
                .size(15)
                .width(iced::Length::Fill),
            iced::widget::pick_list(
                [crate::i18n::Lang::Zh.label(), crate::i18n::Lang::En.label()],
                Some(app.lang.label()),
                |label| crate::app::Message::Settings(Message::Language(label)),
            )
            .width(142)
            .padding([13, 14])
            .text_size(16)
            .font(crate::style::regular())
            .style(crate::style::pick_list)
            .menu_style(crate::style::pick_menu),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
        crate::ui::checkbox_field(text.reduce_motion, app.reduce_motion, |reduce| {
            crate::app::Message::Settings(Message::ReduceMotion(reduce))
        }),
    ]
    .spacing(10);
    content = content.push(crate::ui::card(preferences));

    let info = iced::widget::column![
        crate::ui::section_title(text.about),
        crate::ui::stat_line(common.server, app.api.base_url()),
        crate::ui::stat_line(text.version, env!("CARGO_PKG_VERSION")),
        crate::ui::muted(text.about_text),
    ]
    .spacing(8);
    content = content.push(crate::ui::card(info));

    if app.user.as_ref().is_some_and(|user| user.is_admin)
    {
        content = content.push(crate::ui::card(
            iced::widget::column![
                crate::ui::section_title(text.admin_tools),
                crate::ui::action_row([
                    crate::ui::secondary_button(
                        text.users,
                        crate::app::Message::Settings(Message::Users),
                    ),
                    crate::ui::secondary_button(
                        text.backup,
                        crate::app::Message::Settings(Message::Backup),
                    ),
                ]),
            ]
            .spacing(10),
        ));
    }

    if app.settings.confirm_logout
    {
        content = content.push(crate::ui::card(
            iced::widget::column![
                iced::widget::text(text.sign_out_confirm)
                    .size(14)
                    .color(crate::style::TEXT),
                crate::ui::action_row([
                    crate::ui::danger_button(
                        common.yes,
                        crate::app::Message::Settings(Message::Logout),
                    ),
                    crate::ui::secondary_button(
                        common.no,
                        crate::app::Message::Settings(Message::LogoutCancel),
                    ),
                ]),
            ]
            .spacing(10),
        ));
    }
    else
    {
        content = content.push(crate::ui::centered(crate::ui::danger_outline_button(
            common.logout,
            crate::app::Message::Settings(Message::LogoutConfirm),
        )));
    }

    crate::ui::split(app, profile, content)
}

#[cfg(test)]
#[test]
fn weight_draft_survives_tab_changes_and_slow_save()
{
    let mut state = State::default();
    let user = Some(crate::model::User {
        id: 1,
        username: String::new(),
        is_admin: false,
        body_weight: Some(80.0),
    });
    state.sync(&user);
    assert_eq!(state.body_weight, "80.0");
    state.saving = true;
    state.body_weight = "82".into();
    state.sync(&user);
    assert_eq!(state.body_weight, "82");
    state.body_weight = "83".into();
    state.dirty = true;
    state.saving = false;
    state.sync(&user);
    assert_eq!(state.body_weight, "83");
}
