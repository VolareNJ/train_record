pub type El<'a> = iced::Element<'a, crate::app::Message>;

fn horizontal_divider<'a>() -> El<'a>
{
    iced::widget::container(iced::widget::space())
        .width(iced::Length::Fill)
        .height(1)
        .style(|_| iced::widget::container::Style {
            background: Some(iced::Background::Color(crate::style::BORDER_SOFT)),
            ..iced::widget::container::Style::default()
        })
        .into()
}

pub fn home_page<'a>(app: &'a crate::app::App, title: &'a str, content: El<'a>) -> El<'a>
{
    page_shell(app, title, None, content, true)
}

pub fn detail_page<'a>(
    app: &'a crate::app::App,
    title: &'a str,
    back: crate::app::Nav,
    content: El<'a>,
) -> El<'a>
{
    page_shell(app, title, Some(back), content, false)
}

fn page_shell<'a>(
    app: &'a crate::app::App,
    title: &'a str,
    back: Option<crate::app::Nav>,
    content: El<'a>,
    with_nav: bool,
) -> El<'a>
{
    let top = top_bar(app, title, back);
    let compact = app.is_compact();
    let body = iced::widget::scrollable(
        iced::widget::container(
            iced::widget::container(content)
                .width(iced::Length::Fill)
                .max_width(760.0)
                .padding(iced::Padding {
                    top: if compact { 14.0 } else { 22.0 },
                    right: if compact { 14.0 } else { 24.0 },
                    bottom: if compact { 22.0 } else { 30.0 },
                    left: if compact { 14.0 } else { 24.0 },
                }),
        )
        .width(iced::Length::Fill)
        .center_x(iced::Length::Fill),
    )
    .height(iced::Length::Fill)
    .style(crate::style::scrollable);

    let mut root = iced::widget::column![top, horizontal_divider()];
    root = root.push(body);
    if with_nav
    {
        root = root.push(bottom_nav(app));
    }
    let page: El<'a> = iced::widget::container(root)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .style(crate::style::app_background)
        .into();
    with_toast(page, app.toast.as_deref())
}

fn with_toast<'a>(page: El<'a>, toast: Option<&'a str>) -> El<'a>
{
    match toast
    {
        Some(message) =>
        {
            let overlay: El<'a> = iced::widget::container(
                iced::widget::container(
                    iced::widget::text(message)
                        .size(13)
                        .color(crate::style::TEXT),
                )
                .padding([10, 16])
                .max_width(460.0)
                .style(crate::style::toast),
            )
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .center_x(iced::Length::Fill)
            .padding(iced::Padding {
                top: 64.0,
                right: 16.0,
                bottom: 0.0,
                left: 16.0,
            })
            .into();
            iced::widget::stack(vec![page, overlay]).into()
        },
        None => page,
    }
}

fn top_bar<'a>(app: &'a crate::app::App, title: &'a str, back: Option<crate::app::Nav>) -> El<'a>
{
    let common = crate::copy::common(app.lang);
    let mut row = iced::widget::row![]
        .width(iced::Length::Fill)
        .spacing(8)
        .align_y(iced::Alignment::Center);
    if let Some(nav) = back
    {
        row = row.push(
            iced::widget::button(iced::widget::text("←").size(19).color(crate::style::TEXT))
                .width(38)
                .height(38)
                .padding(0)
                .style(crate::style::pill_button)
                .on_press(crate::app::Message::Nav(nav)),
        );
    }
    row = row
        .push(
            iced::widget::text(title)
                .font(crate::style::bold())
                .size(20)
                .color(crate::style::TEXT),
        )
        .push(iced::widget::space().width(iced::Length::Fill))
        .push(
            iced::widget::button(
                iced::widget::text(common.lang_switch)
                    .size(11)
                    .font(crate::style::medium())
                    .color(crate::style::MUTED),
            )
            .padding([6, 10])
            .style(crate::style::pill_button)
            .on_press(crate::app::Message::ToggleLang),
        );
    let header = iced::widget::container(
        iced::widget::container(row.padding(iced::Padding {
            top: 8.0,
            right: 14.0,
            bottom: 8.0,
            left: 14.0,
        }))
        .width(iced::Length::Fill)
        .max_width(740.0),
    )
    .width(iced::Length::Fill)
    .center_x(iced::Length::Fill);
    header.into()
}

fn bottom_nav<'a>(app: &'a crate::app::App) -> El<'a>
{
    let common = crate::copy::common(app.lang);
    let tabs = [
        (common.today, crate::app::Tab::Today),
        (common.training, crate::app::Tab::Training),
        (common.history, crate::app::Tab::History),
        (common.library, crate::app::Tab::Library),
        (common.settings, crate::app::Tab::Settings),
    ];
    let mut row = iced::widget::row![].spacing(4).padding(iced::Padding {
        top: 7.0,
        right: 8.0,
        bottom: 9.0,
        left: 8.0,
    });
    for (label, tab) in tabs
    {
        let active = app.tab == tab;
        let indicator = iced::widget::container(iced::widget::space())
            .width(18)
            .height(3)
            .style(move |_| iced::widget::container::Style {
                background: Some(iced::Background::Color(
                    if active
                    {
                        crate::style::PRIMARY
                    }
                    else
                    {
                        iced::Color::TRANSPARENT
                    },
                )),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..iced::Border::default()
                },
                ..iced::widget::container::Style::default()
            });
        let content = iced::widget::column![
            indicator,
            iced::widget::text(label)
                .size(12)
                .font(
                    if active
                    {
                        crate::style::bold()
                    }
                    else
                    {
                        crate::style::regular()
                    }
                )
                .color(
                    if active
                    {
                        crate::style::PRIMARY_LIGHT
                    }
                    else
                    {
                        crate::style::MUTED
                    }
                ),
        ]
        .spacing(4)
        .align_x(iced::Alignment::Center);
        row = row.push(
            iced::widget::button(content)
                .width(iced::Length::FillPortion(1))
                .height(52)
                .padding([4, 2])
                .style(crate::style::nav_button(active))
                .on_press(crate::app::Message::Tab(tab)),
        );
    }
    let inner = iced::widget::column![horizontal_divider(), row];
    iced::widget::container(
        iced::widget::container(inner)
            .width(iced::Length::Fill)
            .max_width(740.0),
    )
    .width(iced::Length::Fill)
    .center_x(iced::Length::Fill)
    .style(|_| iced::widget::container::Style {
        background: Some(iced::Background::Color(crate::style::SURFACE)),
        ..iced::widget::container::Style::default()
    })
    .into()
}

pub fn section_title<'a>(label: impl Into<String>) -> El<'a>
{
    iced::widget::row![
        iced::widget::container(iced::widget::space())
            .width(4)
            .height(16)
            .style(crate::style::section_bar),
        iced::widget::text(label.into())
            .font(crate::style::bold())
            .size(15)
            .color(crate::style::TEXT)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn section_header_with_action<'a>(label: impl Into<String>, action: impl Into<El<'a>>)
-> El<'a>
{
    iced::widget::row![
        section_title(label),
        iced::widget::space().width(iced::Length::Fill),
        action.into(),
    ]
    .width(iced::Length::Fill)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn group_label<'a>(label: impl Into<String>) -> El<'a>
{
    iced::widget::row![
        iced::widget::container(iced::widget::space())
            .width(3)
            .height(13)
            .style(crate::style::section_bar),
        iced::widget::text(label.into())
            .size(13)
            .font(crate::style::medium())
            .color(crate::style::PRIMARY_LIGHT),
    ]
    .spacing(7)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn muted<'a>(label: impl Into<String>) -> El<'a>
{
    iced::widget::text(label.into())
        .size(12)
        .color(crate::style::MUTED)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .into()
}

pub fn card<'a>(content: impl Into<El<'a>>) -> El<'a>
{
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(16)
        .style(crate::style::card)
        .into()
}

pub fn hero_card<'a>(content: impl Into<El<'a>>) -> El<'a>
{
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(18)
        .style(crate::style::hero_card)
        .into()
}

pub fn flat_card<'a>(content: impl Into<El<'a>>) -> El<'a>
{
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(14)
        .style(crate::style::card_flat)
        .into()
}

pub fn inset_card<'a>(content: impl Into<El<'a>>) -> El<'a>
{
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(12)
        .style(crate::style::inset_card)
        .into()
}

/// 把一组按钮排成等宽列，并在每列内居中。
pub fn action_row<'a>(buttons: impl IntoIterator<Item = El<'a>>) -> El<'a>
{
    let mut row = iced::widget::row![]
        .width(iced::Length::Fill)
        .spacing(8)
        .align_y(iced::Alignment::Center);
    for button in buttons
    {
        row = row.push(
            iced::widget::container(button)
                .width(iced::Length::FillPortion(1))
                .center_x(iced::Length::Fill),
        );
    }
    row.into()
}

/// 窄屏纵向堆叠，宽屏并排；用于表单的多列输入行。
pub fn field_row<'a>(app: &crate::app::App, fields: Vec<El<'a>>) -> El<'a>
{
    if app.is_narrow()
    {
        let mut column = iced::widget::column![]
            .spacing(12)
            .width(iced::Length::Fill);
        for field in fields
        {
            column = column.push(field);
        }
        column.into()
    }
    else
    {
        let mut row = iced::widget::row![]
            .spacing(12)
            .width(iced::Length::Fill)
            .align_y(iced::Alignment::Start);
        for field in fields
        {
            row = row.push(iced::widget::container(field).width(iced::Length::FillPortion(1)));
        }
        row.into()
    }
}

pub fn centered<'a>(content: impl Into<El<'a>>) -> El<'a>
{
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .center_x(iced::Length::Fill)
        .into()
}

pub fn primary_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    primary_button_enabled(label, Some(message))
}

pub fn primary_button_enabled<'a>(label: &'a str, message: Option<crate::app::Message>) -> El<'a>
{
    iced::widget::button(
        iced::widget::text(label)
            .size(15)
            .font(crate::style::bold()),
    )
    .width(iced::Length::Fill)
    .height(48)
    .padding([0, 16])
    .style(crate::style::primary_button)
    .on_press_maybe(message)
    .into()
}

pub fn secondary_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(13))
        .height(38)
        .padding([0, 14])
        .style(crate::style::secondary_button)
        .on_press(message)
        .into()
}

pub fn wide_secondary_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(14))
        .width(iced::Length::Fill)
        .height(44)
        .padding([0, 14])
        .style(crate::style::secondary_button)
        .on_press(message)
        .into()
}

pub fn danger_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(13))
        .height(38)
        .padding([0, 14])
        .style(crate::style::danger_button)
        .on_press(message)
        .into()
}

pub fn danger_outline_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(13))
        .height(38)
        .padding([0, 14])
        .style(crate::style::danger_outline_button)
        .on_press(message)
        .into()
}

pub fn ghost_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(12))
        .height(34)
        .padding([0, 11])
        .style(crate::style::ghost_button)
        .on_press(message)
        .into()
}

pub fn badge<'a>(label: impl Into<String>, color: iced::Color) -> El<'a>
{
    iced::widget::container(
        iced::widget::text(label.into())
            .size(11)
            .font(crate::style::medium())
            .color(color),
    )
    .padding([4, 9])
    .style(crate::style::badge(color))
    .into()
}

pub fn text_field<'a>(
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    on_input: impl Fn(String) -> crate::app::Message + 'a,
    secure: bool,
) -> iced::widget::Column<'a, crate::app::Message>
{
    iced::widget::column![
        iced::widget::text(label)
            .size(12)
            .color(crate::style::MUTED),
        iced::widget::text_input(placeholder, value)
            .on_input(on_input)
            .secure(secure)
            .padding([11, 13])
            .size(15)
            .font(crate::style::regular())
            .style(crate::style::text_input),
    ]
    .spacing(6)
}

pub fn pick_field<'a>(
    label: &'a str,
    options: Vec<String>,
    selected: Option<String>,
    on_select: impl Fn(String) -> crate::app::Message + 'a,
) -> El<'a>
{
    iced::widget::column![
        iced::widget::text(label)
            .size(12)
            .color(crate::style::MUTED),
        iced::widget::pick_list(options, selected, on_select)
            .placeholder(label)
            .width(iced::Length::Fill)
            .padding([10, 13])
            .text_size(15)
            .font(crate::style::regular())
            .style(crate::style::pick_list)
            .menu_style(crate::style::pick_menu),
    ]
    .spacing(6)
    .into()
}

pub fn checkbox_field<'a>(
    label: &'a str,
    value: bool,
    on_toggle: impl Fn(bool) -> crate::app::Message + 'a,
) -> El<'a>
{
    iced::widget::checkbox(value)
        .label(label)
        .on_toggle(on_toggle)
        .size(20)
        .text_size(14)
        .font(crate::style::regular())
        .into()
}

pub fn stat_line<'a>(label: impl Into<String>, value: impl Into<String>) -> El<'a>
{
    iced::widget::row![
        iced::widget::text(label.into())
            .size(12)
            .color(crate::style::MUTED)
            .width(iced::Length::Fill),
        iced::widget::text(value.into())
            .size(13)
            .font(crate::style::medium())
            .color(crate::style::TEXT),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn metric_tile<'a>(
    label: impl Into<String>,
    value: impl Into<String>,
    color: iced::Color,
) -> El<'a>
{
    iced::widget::container(
        iced::widget::column![
            iced::widget::text(label.into())
                .size(11)
                .color(crate::style::MUTED),
            iced::widget::text(value.into())
                .size(18)
                .font(crate::style::bold())
                .color(color),
        ]
        .spacing(4),
    )
    .width(iced::Length::Fill)
    .padding(12)
    .style(crate::style::card_flat)
    .into()
}

pub fn empty_card<'a>(title: &'a str, hint: &'a str, action: Option<El<'a>>) -> El<'a>
{
    let mut content = iced::widget::column![
        iced::widget::text(title)
            .size(16)
            .font(crate::style::bold())
            .color(crate::style::TEXT),
        iced::widget::text(hint).size(13).color(crate::style::MUTED),
    ]
    .spacing(8);
    if let Some(action) = action
    {
        content = content.push(gap(4.0)).push(centered(action));
    }
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(20)
        .style(crate::style::card)
        .into()
}

pub fn error_card<'a>(lang: crate::i18n::Lang, message: &'a str, retry: Option<El<'a>>) -> El<'a>
{
    let mut content = iced::widget::column![
        iced::widget::text(crate::copy::common(lang).error)
            .size(14)
            .font(crate::style::bold())
            .color(crate::style::DANGER),
        iced::widget::text(message)
            .size(12)
            .color(crate::style::MUTED)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(6);
    if let Some(retry) = retry
    {
        content = content.push(gap(4.0)).push(centered(retry));
    }
    iced::widget::container(content)
        .width(iced::Length::Fill)
        .padding(16)
        .style(crate::style::card)
        .into()
}

pub fn loading<'a>(label: impl Into<String>) -> El<'a>
{
    iced::widget::container(
        iced::widget::text(label.into())
            .size(13)
            .color(crate::style::MUTED),
    )
    .width(iced::Length::Fill)
    .padding(28)
    .center_x(iced::Length::Fill)
    .into()
}

pub fn gap<'a>(height: f32) -> El<'a>
{
    iced::widget::space().height(height).into()
}
