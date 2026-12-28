#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab
{
    Today,
    Training,
    History,
    Library,
    Dashboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav
{
    Login,
    Home(Tab),
    Record,
    ExerciseDetail,
    ExerciseForm,
    ExerciseStats,
    PhaseForm,
    Templates,
    TemplateForm,
    Plans,
    NewPlan,
    PlanForm,
    Day,
    AdminUsers,
    Backup,
}

impl Nav
{
    fn shows_trend(self) -> bool
    {
        matches!(
            self,
            Self::Record | Self::ExerciseDetail | Self::ExerciseForm | Self::ExerciseStats
        )
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    WindowResized(iced::Size),
    TabFocus(bool),
    Dismiss(iced::time::Instant),
    BootChecked(Result<crate::model::User, crate::api::ApiError>),
    ToggleLang,
    SetLang(crate::i18n::Lang),
    Tab(Tab),
    Nav(Nav),
    OpenRecord(i64, i64),
    OpenPlans(i64, String),
    OpenNewPlan(i64, String),
    OpenDay(String),
    OpenStats(i64, String),
    Logout,
    LoggedOut(Result<(), crate::api::ApiError>),
    Login(crate::pages::login::Message),
    Today(crate::pages::today::Message),
    Record(crate::pages::record::Message),
    History(crate::pages::history::Message),
    Day(crate::pages::day::Message),
    Library(crate::pages::library::Message),
    ExerciseForm(crate::pages::exercise_form::Message),
    Stats(crate::pages::stats::Message),
    Phases(crate::pages::phases::Message),
    PhaseForm(crate::pages::phase_form::Message),
    Templates(crate::pages::templates::Message),
    TemplateForm(crate::pages::template_form::Message),
    Plans(crate::pages::plans::Message),
    PlanForm(crate::pages::plan_form::Message),
    Settings(crate::pages::settings::Message),
    Admin(crate::pages::admin::Message),
    Backup(crate::pages::backup::Message),
    OpenUrl(String),
}

pub enum Notice
{
    Saved,
    Completed,
    Deleted,
    Error(String),
}

impl Notice
{
    pub fn label(&self, lang: crate::i18n::Lang) -> &str
    {
        let common = crate::copy::common(lang);
        match self
        {
            Self::Saved => common.saved,
            Self::Completed => common.completed,
            Self::Deleted => common.deleted,
            Self::Error(message) => message,
        }
    }
}

pub struct App
{
    pub lang: crate::i18n::Lang,
    pub reduce_motion: bool,
    pub window_size: iced::Size,
    pub api: crate::api::Api,
    pub route: Nav,
    pub tab: Tab,
    pub notice: Option<(Notice, iced::time::Instant)>,
    pub user: Option<crate::model::User>,
    pub login: crate::pages::login::State,
    pub today: crate::pages::today::State,
    pub record: crate::pages::record::State,
    pub history: crate::pages::history::State,
    pub day: crate::pages::day::State,
    pub library: crate::pages::library::State,
    pub exercise_form: crate::pages::exercise_form::State,
    pub stats: crate::pages::stats::State,
    pub phases: crate::pages::phases::State,
    pub phase_form: crate::pages::phase_form::State,
    pub templates: crate::pages::templates::State,
    pub template_form: crate::pages::template_form::State,
    pub plans: crate::pages::plans::State,
    pub plan_form: crate::pages::plan_form::State,
    pub settings: crate::pages::settings::State,
    pub admin: crate::pages::admin::State,
    pub backup: crate::pages::backup::State,
}

impl App
{
    pub fn notify(&mut self, notice: Notice)
    {
        #[cfg(target_arch = "wasm32")]
        crate::platform::announce(notice.label(self.lang));
        self.notice = Some((notice, iced::time::Instant::now()));
    }

    fn submitting(&self) -> bool
    {
        match self.route
        {
            Nav::Record => self.record.saving || self.record.config_saving,
            Nav::ExerciseForm => self.exercise_form.saving,
            Nav::NewPlan | Nav::PlanForm => self.plan_form.saving || self.plans.deleting,
            Nav::Plans => self.plans.deleting,
            Nav::TemplateForm => self.template_form.saving,
            Nav::PhaseForm => self.phase_form.saving,
            Nav::Home(Tab::Library) => self.library.deleting,
            Nav::Home(Tab::Training) => self.phases.archiving,
            Nav::Templates => self.templates.saving,
            Nav::AdminUsers => self.admin.saving,
            _ => false,
        }
    }

    pub fn is_compact(&self) -> bool
    {
        self.window_size.width < 540.0
    }

    pub fn is_wide(&self) -> bool
    {
        self.window_size.width >= 840.0
    }

    pub fn gutter(&self) -> u16
    {
        if self.window_size.width < 360.0
        {
            12
        }
        else if self.is_compact()
        {
            16
        }
        else
        {
            28
        }
    }
}

pub fn subscription(_app: &App) -> iced::Subscription<Message>
{
    iced::event::listen_with(|event, _, _| match event
    {
        iced::Event::Window(
            iced::window::Event::Opened { size, .. } | iced::window::Event::Resized(size),
        ) => Some(Message::WindowResized(size)),
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            modifiers,
            ..
        }) => Some(Message::TabFocus(modifiers.shift())),
        _ => None,
    })
}

pub fn boot() -> (App, iced::Task<Message>)
{
    let lang = crate::platform::load_lang();
    let token = crate::platform::load_token();
    let api = crate::api::Api::new(crate::platform::base_url(), token);
    let api_for_task = api.clone();
    let app = App {
        lang,
        reduce_motion: crate::platform::load_reduce_motion(),
        window_size: iced::Size::new(390.0, 844.0),
        api,
        route: Nav::Login,
        tab: Tab::Dashboard,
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
    };
    let task = iced::Task::perform(async move { api_for_task.me().await }, Message::BootChecked);
    (app, task)
}

pub fn update(app: &mut App, message: Message) -> iced::Task<Message>
{
    let previous = app.route;
    let current_notice = app.notice.as_ref().map(|(_, at)| *at);
    let task = dispatch(app, message);
    if previous == app.route
    {
        task
    }
    else
    {
        if let Some(created) = current_notice
        {
            dismiss(app, created);
        }
        app.library.confirm_delete = None;
        app.record.confirm_delete = false;
        app.exercise_form.confirm_delete = false;
        app.plans.confirm_delete = None;
        app.templates.confirm_delete = None;
        app.phases.confirm_archive = None;
        if matches!(app.backup, crate::pages::backup::State::Confirm)
        {
            app.backup = crate::pages::backup::State::Idle;
        }
        if previous.shows_trend() && !app.route.shows_trend()
        {
            app.stats = crate::pages::stats::State::default();
        }
        #[cfg(target_arch = "wasm32")]
        crate::keyboard::clear_input();
        iced::Task::batch([
            task,
            iced::widget::operation::snap_to(
                crate::ui::PAGE_SCROLL,
                iced::widget::operation::RelativeOffset::START,
            ),
        ])
    }
}

fn dismiss(app: &mut App, created: iced::time::Instant)
{
    if app.notice.take_if(|(_, at)| *at == created).is_some()
    {
        #[cfg(target_arch = "wasm32")]
        crate::platform::announce("");
    }
}

fn dispatch(app: &mut App, message: Message) -> iced::Task<Message>
{
    if app.route == Nav::Login
        && !matches!(
            message,
            Message::BootChecked(_)
                | Message::LoggedOut(_)
                | Message::Login(_)
                | Message::WindowResized(_)
                | Message::TabFocus(_)
                | Message::ToggleLang
                | Message::SetLang(_)
                | Message::Dismiss(_)
        )
    {
        return iced::Task::none();
    }
    if app.submitting()
        && matches!(
            message,
            Message::Tab(_)
                | Message::Nav(_)
                | Message::OpenStats(..)
                | Message::OpenPlans(..)
                | Message::OpenNewPlan(..)
        )
    {
        return iced::Task::none();
    }
    match message
    {
        Message::Dismiss(created) =>
        {
            dismiss(app, created);
            iced::Task::none()
        },
        Message::WindowResized(size) =>
        {
            let previous = std::mem::replace(&mut app.window_size, size);
            #[cfg(target_arch = "wasm32")]
            {
                crate::keyboard::adjust(previous, size)
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = previous;
                iced::Task::none()
            }
        },
        Message::TabFocus(true) => iced::widget::operation::focus_previous(),
        Message::TabFocus(false) => iced::widget::operation::focus_next(),
        Message::BootChecked(result) => on_boot_checked(app, result),
        Message::ToggleLang =>
        {
            app.lang = app.lang.toggle();
            crate::platform::save_lang(app.lang);
            iced::Task::none()
        },
        Message::SetLang(lang) =>
        {
            app.lang = lang;
            crate::platform::save_lang(lang);
            iced::Task::none()
        },
        Message::Tab(tab) => navigate(app, Nav::Home(tab)),
        Message::Nav(nav) => navigate(app, nav),
        Message::OpenRecord(plan_id, item_id) => open_record(app, plan_id, item_id),
        Message::OpenPlans(phase_id, phase_name) =>
        {
            app.plans = crate::pages::plans::State {
                phase_id,
                phase_name,
                ..Default::default()
            };
            navigate(app, Nav::Plans)
        },
        Message::OpenNewPlan(phase_id, phase_name) =>
        {
            app.plans = crate::pages::plans::State {
                phase_id,
                phase_name,
                ..Default::default()
            };
            crate::pages::plan_form::start(app, None);
            crate::pages::plans::update(app, crate::pages::plans::Message::Refresh)
        },
        Message::OpenDay(date) => open_day(app, date),
        Message::OpenStats(id, name) => open_stats(app, id, name),
        Message::Logout => sign_out(app),
        Message::LoggedOut(result) =>
        {
            app.login.checking = false;
            if result.is_err()
            {
                app.login.error = Some(crate::copy::login::text(app.lang).logout_failed.into());
            }
            iced::Task::none()
        },
        Message::Login(message) => crate::pages::login::update(app, message),
        Message::Today(message) => crate::pages::today::update(app, message),
        Message::Record(message) => crate::pages::record::update(app, message),
        Message::History(message) => crate::pages::history::update(app, message),
        Message::Day(message) => crate::pages::day::update(app, message),
        Message::Library(message) => crate::pages::library::update(app, message),
        Message::ExerciseForm(message) => crate::pages::exercise_form::update(app, message),
        Message::Stats(message) => crate::pages::stats::update(app, message),
        Message::Phases(message) => crate::pages::phases::update(app, message),
        Message::PhaseForm(message) => crate::pages::phase_form::update(app, message),
        Message::Templates(message) => crate::pages::templates::update(app, message),
        Message::TemplateForm(message) => crate::pages::template_form::update(app, message),
        Message::Plans(message) => crate::pages::plans::update(app, message),
        Message::PlanForm(message) => crate::pages::plan_form::update(app, message),
        Message::Settings(message) => crate::pages::settings::update(app, message),
        Message::Admin(message) => crate::pages::admin::update(app, message),
        Message::Backup(message) => crate::pages::backup::update(app, message),
        Message::OpenUrl(url) =>
        {
            crate::platform::open_url(&url);
            iced::Task::none()
        },
    }
}

fn on_boot_checked(
    app: &mut App,
    result: Result<crate::model::User, crate::api::ApiError>,
) -> iced::Task<Message>
{
    #[cfg(target_arch = "wasm32")]
    crate::platform::ready(!matches!(result, Err(crate::api::ApiError::Network(_))));
    match result
    {
        Ok(user) =>
        {
            app.user = Some(user);
            navigate(app, Nav::Home(Tab::Dashboard))
        },
        Err(error) =>
        {
            app.route = Nav::Login;
            app.login.checking = false;
            match error
            {
                crate::api::ApiError::Unauthorized =>
                {
                    crate::platform::clear_token();
                },
                other =>
                {
                    app.login.error = Some(other.to_string());
                },
            }
            iced::Task::none()
        },
    }
}

pub fn navigate(app: &mut App, nav: Nav) -> iced::Task<Message>
{
    match nav
    {
        Nav::Login =>
        {
            app.route = Nav::Login;
            iced::Task::none()
        },
        Nav::Home(tab) =>
        {
            app.route = Nav::Home(tab);
            app.tab = tab;
            match tab
            {
                Tab::Dashboard =>
                {
                    app.settings.sync(&app.user);
                    app.settings.confirm_logout = false;
                    app.settings.error = None;
                    crate::pages::settings::update(app, crate::pages::settings::Message::Dashboard)
                },
                Tab::Today =>
                {
                    crate::pages::today::update(app, crate::pages::today::Message::Refresh)
                },
                Tab::Training =>
                {
                    crate::pages::phases::update(app, crate::pages::phases::Message::Refresh)
                },
                Tab::History => iced::Task::batch([
                    crate::pages::history::update(app, crate::pages::history::Message::Refresh),
                    crate::pages::library::update(app, crate::pages::library::Message::Refresh),
                ]),
                Tab::Library =>
                {
                    crate::pages::library::update(app, crate::pages::library::Message::Refresh)
                },
            }
        },
        Nav::Record | Nav::ExerciseForm | Nav::ExerciseDetail =>
        {
            app.route = nav;
            iced::Task::none()
        },
        Nav::ExerciseStats => iced::Task::none(),
        Nav::PhaseForm => iced::Task::none(),
        Nav::Templates =>
        {
            app.route = Nav::Templates;
            crate::pages::templates::update(app, crate::pages::templates::Message::Refresh)
        },
        Nav::TemplateForm => iced::Task::none(),
        Nav::Plans =>
        {
            app.route = Nav::Plans;
            crate::pages::plans::update(app, crate::pages::plans::Message::Refresh)
        },
        Nav::NewPlan | Nav::PlanForm => iced::Task::none(),
        Nav::Day =>
        {
            app.route = Nav::Day;
            crate::pages::day::update(app, crate::pages::day::Message::Refresh)
        },
        Nav::AdminUsers =>
        {
            app.route = Nav::AdminUsers;
            crate::pages::admin::update(app, crate::pages::admin::Message::Refresh)
        },
        Nav::Backup =>
        {
            app.route = Nav::Backup;
            iced::Task::none()
        },
    }
}

pub fn open_record(app: &mut App, plan_id: i64, item_id: i64) -> iced::Task<Message>
{
    if let Some(today) = &app.today.data
        && let Some((_, item)) = app.today.item(plan_id, item_id)
    {
        app.record = crate::pages::record::State::from_item(
            &today.date,
            plan_id,
            item,
            app.user.as_ref().and_then(|u| u.body_weight),
        );
        app.route = Nav::Record;
        let exercise_id = item.exercise_id;
        crate::pages::stats::load(app, exercise_id)
    }
    else
    {
        app.notify(Notice::Error(crate::copy::common(app.lang).unknown.into()));
        iced::Task::none()
    }
}

pub fn open_day(app: &mut App, date: String) -> iced::Task<Message>
{
    app.day.date = date;
    app.day.records.clear();
    app.day.error = None;
    app.route = Nav::Day;
    crate::pages::day::update(app, crate::pages::day::Message::Refresh)
}

pub fn open_stats(app: &mut App, id: i64, name: String) -> iced::Task<Message>
{
    let origin = app.route;
    app.route = Nav::ExerciseStats;
    let task = if app.stats.reusable(id)
    {
        iced::Task::none()
    }
    else
    {
        crate::pages::stats::load(app, id)
    };
    app.stats.back = Some(origin);
    app.stats.name = name;
    task
}

pub fn report_error(app: &mut App, error: crate::api::ApiError) -> iced::Task<Message>
{
    match error
    {
        crate::api::ApiError::Unauthorized =>
        {
            clear_session(app);
            app.login.checking = false;
            iced::Task::none()
        },
        other =>
        {
            app.notify(Notice::Error(other.to_string()));
            iced::Task::none()
        },
    }
}

pub fn reset_data(app: &mut App)
{
    app.today = crate::pages::today::State::default();
    app.history = crate::pages::history::State::new();
    app.day = crate::pages::day::State::default();
    app.library = crate::pages::library::State::default();
    app.exercise_form = crate::pages::exercise_form::State::default();
    app.stats = crate::pages::stats::State::default();
    app.phases = crate::pages::phases::State::default();
    app.phase_form = crate::pages::phase_form::State::default();
    app.templates = crate::pages::templates::State::default();
    app.template_form = crate::pages::template_form::State::default();
    app.plans = crate::pages::plans::State::default();
    app.plan_form = crate::pages::plan_form::State::default();
    app.record = crate::pages::record::State::default();
    app.settings = crate::pages::settings::State::default();
    app.admin = crate::pages::admin::State::default();
    app.backup = crate::pages::backup::State::default();
}

fn clear_session(app: &mut App)
{
    app.user = None;
    reset_data(app);
    app.route = Nav::Login;
    app.tab = Tab::Dashboard;
    app.login = crate::pages::login::State::new();
    crate::platform::clear_token();
    app.api = crate::api::Api::new(crate::platform::base_url(), None);
}

fn sign_out(app: &mut App) -> iced::Task<Message>
{
    let api = app.api.clone();
    clear_session(app);
    iced::Task::perform(
        async move { api.logout().await.map(drop) },
        Message::LoggedOut,
    )
}

pub fn view(app: &App) -> crate::ui::El<'_>
{
    let page = match app.route
    {
        Nav::Login => crate::pages::login::view(app),
        Nav::Home(_) => view_home(app),
        Nav::Record => crate::pages::record::view(app),
        Nav::ExerciseDetail => crate::pages::stats::detail(app),
        Nav::ExerciseForm => crate::pages::exercise_form::view(app),
        Nav::ExerciseStats => crate::pages::stats::view(app),
        Nav::PhaseForm => crate::pages::phase_form::view(app),
        Nav::Templates => crate::pages::templates::view(app),
        Nav::TemplateForm => crate::pages::template_form::view(app),
        Nav::Plans => crate::pages::plans::view(app),
        Nav::NewPlan | Nav::PlanForm => crate::pages::plan_form::view(app),
        Nav::Day => crate::pages::day::view(app),
        Nav::AdminUsers => crate::pages::admin::view(app),
        Nav::Backup => crate::pages::backup::view(app),
    };
    crate::ui::backdrop::stage(page)
}

fn view_home(app: &App) -> crate::ui::El<'_>
{
    let common = crate::copy::common(app.lang);
    match app.tab
    {
        Tab::Today => crate::ui::home_page(app, common.today, crate::pages::today::view(app)),
        Tab::Training =>
        {
            let title = crate::copy::phase::text(app.lang).title;
            crate::ui::home_page(app, title, crate::pages::phases::content(app))
        },
        Tab::History => crate::ui::home_page(app, common.history, crate::pages::history::view(app)),
        Tab::Library => crate::ui::home_page(app, common.library, crate::pages::library::view(app)),
        Tab::Dashboard => crate::ui::home_page(app, common.home, crate::pages::settings::view(app)),
    }
}
