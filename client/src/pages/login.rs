#[derive(Debug, Clone)]
pub struct State
{
    pub username: String,
    pub password: String,
    pub reveal_password: bool,
    pub loading: bool,
    pub checking: bool,
    pub error: Option<String>,
}

impl State
{
    pub fn new() -> Self
    {
        Self {
            username: String::new(),
            password: String::new(),
            reveal_password: false,
            loading: false,
            checking: true,
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Username(String),
    Password(String),
    Reveal,
    Submit,
    Loaded(Result<crate::model::LoginResponse, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Username(value) =>
        {
            app.login.username = value;
            iced::Task::none()
        },
        Message::Password(value) =>
        {
            app.login.password = value;
            iced::Task::none()
        },
        Message::Reveal =>
        {
            app.login.reveal_password = !app.login.reveal_password;
            iced::Task::none()
        },
        Message::Submit =>
        {
            if app.login.loading
            {
                return iced::Task::none();
            }
            if app.login.username.trim().is_empty() || app.login.password.is_empty()
            {
                app.login.error = Some(crate::copy::common(app.lang).required.to_string());
                return iced::Task::none();
            }
            app.login.loading = true;
            app.login.error = None;
            let api = app.api.clone();
            let username = app.login.username.clone();
            let password = app.login.password.clone();
            iced::Task::perform(
                async move { api.login(username, password).await },
                |result| crate::app::Message::Login(Message::Loaded(result)),
            )
        },
        Message::Loaded(result) => match result
        {
            Ok(response) =>
            {
                crate::platform::save_token(&response.token);
                app.user = Some(response.user);
                crate::app::reset_data(app);
                app.api = crate::api::Api::new(crate::platform::base_url(), Some(response.token));
                app.login = State::new();
                app.login.checking = false;
                app.route = crate::app::Nav::Home(crate::app::Tab::Today);
                app.tab = crate::app::Tab::Today;
                crate::app::load_home(app)
            },
            Err(error) =>
            {
                app.login.loading = false;
                app.login.checking = false;
                app.login.error = Some(match error
                {
                    crate::api::ApiError::Unauthorized =>
                    {
                        crate::copy::login::text(app.lang).invalid.into()
                    },
                    other => other.to_string(),
                });
                iced::Task::none()
            },
        },
    }
}

fn credential<'a>(app: &'a crate::app::App, password: bool) -> crate::ui::El<'a>
{
    let text = crate::copy::login::text(app.lang);
    let state = &app.login;
    let (label, placeholder, value, icon) = if password
    {
        (
            text.password,
            text.password_hint,
            &state.password,
            crate::icon::Icon::Lock,
        )
    }
    else
    {
        (
            text.username,
            text.username_hint,
            &state.username,
            crate::icon::Icon::Profile,
        )
    };
    let input = iced::widget::text_input(placeholder, value)
        .secure(password && !state.reveal_password)
        .padding(iced::Padding {
            left: 46.0,
            right: if password { 50.0 } else { 14.0 },
            top: 15.0,
            bottom: 15.0,
        })
        .size(16)
        .style(crate::keyboard::appearance(
            if password
            {
                crate::keyboard::Kind::Password
            }
            else
            {
                crate::keyboard::Kind::Username
            },
        ))
        .on_input(move |value| {
            crate::app::Message::Login(
                if password
                {
                    Message::Password(value)
                }
                else
                {
                    Message::Username(value)
                },
            )
        })
        .on_submit(
            if password
            {
                crate::app::Message::Login(Message::Submit)
            }
            else
            {
                crate::app::Message::TabFocus(false)
            },
        );
    let mut field = iced::widget::stack![
        input,
        iced::widget::container(icon.draw(20, crate::style::MUTED))
            .center_x(46)
            .center_y(iced::Length::Fill),
    ];
    if password
    {
        let eye = if state.reveal_password
        {
            crate::icon::Icon::EyeOff
        }
        else
        {
            crate::icon::Icon::Eye
        };
        field = field.push(
            iced::widget::container(
                iced::widget::button(
                    iced::widget::container(eye.draw(20, crate::style::MUTED))
                        .center_x(48)
                        .center_y(iced::Length::Fill),
                )
                .padding(0)
                .style(crate::style::ghost_button)
                .on_press(crate::app::Message::Login(Message::Reveal)),
            )
            .align_right(iced::Length::Fill),
        );
    }
    iced::widget::column![
        iced::widget::text(label).size(15).color(crate::style::TEXT),
        field,
    ]
    .spacing(8)
    .into()
}

fn form(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::login::text(app.lang);
    let state = &app.login;
    let narrow = app.window_size.width < 360.0;
    let compact = app.window_size.height < 680.0;
    let short = app.window_size.height < 460.0;
    let mut heading = iced::widget::column![crate::ui::navigation::title(
        text.title,
        if narrow || short { 24 } else { 28 }
    ),]
    .spacing(7);
    if !short
    {
        heading = heading.push(crate::ui::muted(text.hint));
    }
    let mut fields = iced::widget::column![heading, credential(app, false), credential(app, true),]
        .spacing(
            if short
            {
                10
            }
            else if compact
            {
                14
            }
            else
            {
                21
            },
        );
    if let Some(error) = &state.error
    {
        fields = fields.push(
            iced::widget::text(error)
                .size(14)
                .color(crate::style::DANGER)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        );
    }
    let submit = iced::widget::row![
        iced::widget::text(
            if state.loading
            {
                text.signing_in
            }
            else
            {
                text.submit
            }
        )
        .size(16)
        .font(crate::style::bold()),
        crate::icon::Icon::Go.draw(
            20,
            if state.loading
            {
                crate::style::SUBTLE
            }
            else
            {
                crate::style::INK
            }
        ),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(10);
    fields = fields
        .push(
            iced::widget::button(
                iced::widget::container(submit)
                    .center_x(iced::Length::Fill)
                    .center_y(52),
            )
            .padding(0)
            .width(iced::Length::Fill)
            .style(crate::style::primary_button)
            .on_press_maybe(
                (!state.loading).then_some(crate::app::Message::Login(Message::Submit)),
            ),
        )
        .push(crate::ui::centered(
            iced::widget::row![
                crate::icon::Icon::Shield.draw(16, crate::style::SUBTLE),
                crate::ui::muted(text.remember),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center),
        ));
    if app.is_compact()
    {
        fields.padding([8, if narrow { 4 } else { 10 }]).into()
    }
    else
    {
        iced::widget::container(fields)
            .width(iced::Length::Fill)
            .padding(if short { 14 } else { 32 })
            .style(crate::style::card)
            .into()
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let wide = app.is_wide();
    let height = app.window_size.height;
    let header = iced::widget::row![
        crate::ui::navigation::brand(app),
        iced::widget::space().width(iced::Length::Fill),
        crate::ui::navigation::language(app),
    ]
    .align_y(iced::Alignment::Center)
    .width(iced::Length::Fill)
    .padding([if height < 500.0 { 4 } else { 16 }, app.gutter()]);
    let main: crate::ui::El<'_> = if app.login.checking
    {
        crate::ui::loading(crate::copy::common(app.lang).loading)
    }
    else if wide
    {
        iced::widget::row![
            iced::widget::container(crate::icon::dumbbell((height - 80.0).clamp(210.0, 430.0)))
                .width(iced::Length::FillPortion(6)),
            iced::widget::container(form(app))
                .width(iced::Length::FillPortion(5))
                .max_width(444),
        ]
        .align_y(iced::Alignment::Center)
        .spacing(48)
        .into()
    }
    else
    {
        let graphic: crate::ui::El<'_> = if height < 560.0
        {
            iced::widget::space().height(1).into()
        }
        else
        {
            crate::icon::dumbbell((height - 484.0).clamp(88.0, 228.0)).into()
        };
        iced::widget::column![graphic, form(app)]
            .spacing(if height < 560.0 { 0 } else { 12 })
            .into()
    };
    let body = iced::widget::container(main)
        .width(iced::Length::Fill)
        .max_width(if wide { 1100 } else { 488 })
        .padding(iced::Padding {
            bottom: if height < 460.0
            {
                4.0
            }
            else if wide
            {
                60.0
            }
            else
            {
                16.0
            },
            top: 4.0,
            left: f32::from(app.gutter()),
            right: f32::from(app.gutter()),
        });
    iced::widget::container(iced::widget::column![
        crate::ui::centered(iced::widget::container(header).max_width(1180)),
        iced::widget::container(
            crate::ui::scroll(crate::ui::centered(body)).height(iced::Length::Shrink)
        )
        .center(iced::Length::Fill),
    ])
    .width(iced::Length::Fill)
    .height(iced::Length::Fill)
    .style(crate::style::app_background)
    .into()
}
