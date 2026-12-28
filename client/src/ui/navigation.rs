pub fn brand<'a>(app: &crate::app::App) -> super::El<'a>
{
    iced::widget::row![
        crate::icon::mark(),
        iced::widget::text(crate::copy::common(app.lang).brand)
            .size(17)
            .font(crate::style::bold())
            .color(crate::style::TEXT),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(9)
    .into()
}

pub fn language<'a>(app: &crate::app::App) -> super::El<'a>
{
    iced::widget::button(
        iced::widget::row![
            crate::icon::Icon::Globe.draw(17, crate::style::MUTED),
            iced::widget::text(crate::copy::common(app.lang).lang_switch)
                .font(crate::style::bold())
                .size(13)
        ]
        .spacing(7)
        .align_y(iced::Alignment::Center)
        .height(44),
    )
    .padding([0, 8])
    .style(crate::style::ghost_button)
    .on_press(crate::app::Message::ToggleLang)
    .into()
}

pub fn title(label: &str, size: u32) -> iced::widget::Text<'_>
{
    iced::widget::text(label)
        .size(size)
        .font(crate::style::bold())
        .color(crate::style::TEXT)
        .width(iced::Length::Fill)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
}

pub fn header<'a>(
    app: &'a crate::app::App,
    label: &'a str,
    back: Option<crate::app::Nav>,
) -> super::El<'a>
{
    let mut header = iced::widget::row![]
        .spacing(10)
        .align_y(iced::Alignment::Center);
    if let Some(nav) = back
    {
        header = header
            .push(
                iced::widget::button(
                    iced::widget::container(crate::icon::Icon::Back.draw(21, crate::style::TEXT))
                        .center(44),
                )
                .style(crate::style::secondary_button)
                .padding(0)
                .on_press(crate::app::Message::Nav(nav)),
            )
            .push(
                iced::widget::container(title(
                    label,
                    if app.window_size.width < 360.0
                    {
                        16
                    }
                    else
                    {
                        18
                    },
                ))
                .max_height(46)
                .clip(true)
                .width(iced::Length::Fill),
            );
    }
    else if app.is_wide()
    {
        header = header.push(brand(app)).push(tabs(app));
    }
    else
    {
        header = header.push(crate::icon::mark()).push(title(label, 21));
    }
    if back.is_some() && app.is_wide()
    {
        header = header.push(iced::widget::container(tabs(app)).width(520));
    }
    header
        .push(language(app))
        .padding([if app.is_wide() { 12 } else { 6 }, app.gutter()])
        .width(iced::Length::Fill)
        .into()
}

pub fn tabs(app: &crate::app::App) -> super::El<'_>
{
    let common = crate::copy::common(app.lang);
    let wide = app.is_wide();
    let short = app.window_size.height < 460.0;
    let tabs = [
        (
            common.home,
            crate::app::Tab::Dashboard,
            crate::icon::Icon::Today,
        ),
        (
            common.today,
            crate::app::Tab::Today,
            crate::icon::Icon::Train,
        ),
        (
            common.training,
            crate::app::Tab::Training,
            crate::icon::Icon::Chart,
        ),
        (
            common.library,
            crate::app::Tab::Library,
            crate::icon::Icon::Library,
        ),
        (
            common.history,
            crate::app::Tab::History,
            crate::icon::Icon::Calendar,
        ),
    ];
    let items = tabs.into_iter().map(|(label, tab, icon)| {
        let active = match app.route
        {
            crate::app::Nav::Record => tab == crate::app::Tab::Today,
            crate::app::Nav::ExerciseForm | crate::app::Nav::ExerciseDetail =>
            {
                tab == crate::app::Tab::Library
            },
            crate::app::Nav::ExerciseStats | crate::app::Nav::Day =>
            {
                tab == crate::app::Tab::History
            },
            crate::app::Nav::Plans
            | crate::app::Nav::NewPlan
            | crate::app::Nav::PlanForm
            | crate::app::Nav::PhaseForm
            | crate::app::Nav::Templates
            | crate::app::Nav::TemplateForm => tab == crate::app::Tab::Training,
            _ => app.tab == tab,
        };
        let icon = icon.draw(
            if wide { 18 } else { 21 },
            if active
            {
                crate::style::PRIMARY
            }
            else
            {
                crate::style::MUTED
            },
        );
        let text = iced::widget::text(label)
            .size(
                if wide
                {
                    15
                }
                else if short && app.window_size.width >= 360.0
                {
                    14
                }
                else
                {
                    12
                },
            )
            .font(
                if active
                {
                    crate::style::bold()
                }
                else
                {
                    crate::style::regular()
                },
            );
        let content: super::El<'_> = if wide
        {
            iced::widget::row![icon, text]
                .spacing(7)
                .align_y(iced::Alignment::Center)
                .into()
        }
        else if short
        {
            text.into()
        }
        else
        {
            iced::widget::column![icon, text]
                .spacing(4)
                .align_x(iced::Alignment::Center)
                .into()
        };
        iced::widget::button(
            iced::widget::container(content)
                .center_x(iced::Length::Fill)
                .center_y(if wide || short { 44 } else { 54 }),
        )
        .padding(0)
        .width(iced::Length::Fill)
        .style(crate::style::nav_button(active))
        .on_press(crate::app::Message::Tab(tab))
        .into()
    });
    let row = iced::widget::row(items)
        .width(iced::Length::Fill)
        .spacing(if wide { 6 } else { 3 });
    if wide
    {
        super::centered(iced::widget::container(row).max_width(600))
    }
    else
    {
        iced::widget::container(row)
            .padding([if short { 2 } else { 6 }, 8])
            .style(|_| iced::widget::container::background(crate::style::CHROME))
            .into()
    }
}
