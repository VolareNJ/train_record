#[derive(Debug, Clone, Default)]
pub struct State
{
    pub body_weight: String,
    pub saving: bool,
    pub error: Option<String>,
    pub confirm_logout: bool,
    pub loading: bool,
    pub dashboard: Option<crate::model::Dashboard>,
}

impl State
{
    pub fn sync(&mut self, user: &Option<crate::model::User>)
    {
        if let Some(user) = user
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
            iced::Task::none()
        },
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
            app.settings.error = None;
            iced::Task::perform(async move { api.update_me(weight).await }, |result| {
                crate::app::Message::Settings(Message::Saved(result))
            })
        },
        Message::Saved(result) => match result
        {
            Ok(user) =>
            {
                app.user = Some(user);
                app.settings.saving = false;
                app.settings.sync(&app.user);
                app.toast = Some(text.saved.to_string());
                iced::Task::none()
            },
            Err(error) =>
            {
                app.settings.saving = false;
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
            app.settings.loading = true;
            app.settings.dashboard = None;
            let api = app.api.clone();
            iced::Task::perform(async move { api.dashboard().await }, |result| {
                crate::app::Message::Settings(Message::DashboardLoaded(result))
            })
        },
        Message::DashboardLoaded(result) =>
        {
            app.settings.loading = false;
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

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::settings::text(app.lang);
    let common = crate::copy::common(app.lang);
    let user = app.user.as_ref();

    let mut profile = iced::widget::column![].spacing(14);
    if let Some(dashboard) = &app.settings.dashboard
    {
        let mut hero = iced::widget::column![].spacing(12);
        if let Some(phase) = &dashboard.current_phase
        {
            hero = hero.push(
                iced::widget::row![
                    crate::ui::navigation::title(&phase.name, 23),
                    crate::ui::badge(common.days_text(phase.days), crate::style::PRIMARY_LIGHT),
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
            );
        }
        hero = hero.push(crate::ui::primary_button(
            text.workout,
            crate::app::Message::Tab(crate::app::Tab::Today),
        ));
        hero = hero.push(match &dashboard.current_phase
        {
            Some(phase) => crate::ui::action_row([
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
            ]),
            None => crate::ui::wide_secondary_button(
                crate::copy::phase::text(app.lang).new_phase,
                crate::app::Message::Phases(crate::pages::phases::Message::New),
            ),
        });
        profile = profile.push(crate::ui::hero_card(hero));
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
        ]
        .spacing(8);
        profile = profile.push(crate::ui::card(overview));
    }
    else if app.settings.loading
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
    let training = iced::widget::column![
        crate::ui::section_title(text.training),
        crate::ui::wide_secondary_button(
            text.phases_plans,
            crate::app::Message::Tab(crate::app::Tab::Training),
        ),
        crate::ui::action_row([
            crate::ui::wide_secondary_button(
                text.library,
                crate::app::Message::Tab(crate::app::Tab::Library)
            ),
            crate::ui::wide_secondary_button(
                text.history,
                crate::app::Message::Tab(crate::app::Tab::History)
            ),
        ]),
    ]
    .spacing(10);
    profile = profile.push(crate::ui::card(training));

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
        crate::ui::primary_button_enabled(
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

    let language = iced::widget::column![
        crate::ui::section_title(common.language),
        iced::widget::pick_list(
            [crate::i18n::Lang::Zh.label(), crate::i18n::Lang::En.label()],
            Some(app.lang.label()),
            |label| crate::app::Message::Settings(Message::Language(label)),
        )
        .width(iced::Length::Fill)
        .padding([13, 14])
        .text_size(16)
        .font(crate::style::regular())
        .style(crate::style::pick_list)
        .menu_style(crate::style::pick_menu),
    ]
    .spacing(10);
    content = content.push(crate::ui::card(language));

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
