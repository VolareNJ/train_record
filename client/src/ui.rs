pub mod activity;
pub mod backdrop;
pub mod calendar;
pub mod exercises;
mod feedback;
pub mod load;
pub(crate) mod motion;
pub mod navigation;
pub mod progress;

pub type El<'a> = iced::Element<'a, crate::app::Message>;

pub const PAGE_SCROLL: &str = "page-scroll";

pub fn horizontal_divider<'a>() -> El<'a>
{
    iced::widget::container(iced::widget::space())
        .width(iced::Length::Fill)
        .height(1)
        .style(|_| iced::widget::container::background(crate::style::BORDER_SOFT))
        .into()
}

pub fn home_page<'a>(app: &'a crate::app::App, title: &'a str, content: El<'a>) -> El<'a>
{
    page_shell(app, title, None, content, None)
}

pub fn detail_page<'a>(
    app: &'a crate::app::App,
    title: &'a str,
    back: crate::app::Nav,
    content: El<'a>,
) -> El<'a>
{
    page_shell(app, title, Some(back), content, None)
}

pub fn form_page<'a>(
    app: &'a crate::app::App,
    title: &'a str,
    back: crate::app::Nav,
    content: El<'a>,
    action: El<'a>,
) -> El<'a>
{
    page_shell(app, title, Some(back), content, Some(action))
}

pub fn scroll<'a>(content: impl Into<El<'a>>) -> iced::widget::Scrollable<'a, crate::app::Message>
{
    iced::widget::scrollable(content)
        .id(PAGE_SCROLL)
        .direction(iced::widget::scrollable::Direction::Vertical(
            iced::widget::scrollable::Scrollbar::new()
                .width(6)
                .scroller_width(4),
        ))
        .height(iced::Length::Fill)
        .width(iced::Length::Fill)
        .style(crate::style::scrollable)
}

fn page_shell<'a>(
    app: &'a crate::app::App,
    title: &'a str,
    back: Option<crate::app::Nav>,
    content: El<'a>,
    action: Option<El<'a>>,
) -> El<'a>
{
    let wide = app.is_wide();
    let two_columns = matches!(
        app.route,
        crate::app::Nav::Home(_)
            | crate::app::Nav::Day
            | crate::app::Nav::Plans
            | crate::app::Nav::Record
            | crate::app::Nav::ExerciseDetail
            | crate::app::Nav::ExerciseStats
    );
    let max_width = if wide && two_columns { 1080 } else { 720 };
    let header = iced::widget::container(centered(
        iced::widget::container(navigation::header(app, title, back)).max_width(1080),
    ))
    .style(|_| iced::widget::container::background(crate::style::CHROME));
    let mut main = iced::widget::column![]
        .spacing(18)
        .width(iced::Length::Fill);
    if wide && back.is_none()
    {
        main = main.push(navigation::title(title, 30));
    }
    let main = main
        .push(content)
        .padding([if wide { 26 } else { 16 }, app.gutter()])
        .max_width(max_width);
    let mut body = iced::widget::stack![scroll(centered(main))];
    if let Some((notice, created)) = &app.notice
    {
        body = body.push(feedback::overlay(app, notice, *created));
    }
    let mut root = iced::widget::column![header, horizontal_divider(), body];
    let show_tabs = !wide && (action.is_none() || app.window_size.height >= 600.0);
    if let Some(action) = action
    {
        root = root.push(horizontal_divider()).push(centered(
            iced::widget::container(action)
                .max_width(580)
                .width(iced::Length::Fill)
                .padding([
                    if app.window_size.height < 460.0
                    {
                        5
                    }
                    else
                    {
                        10
                    },
                    app.gutter(),
                ]),
        ));
    }
    if show_tabs
    {
        root = root.push(horizontal_divider()).push(navigation::tabs(app));
    }
    iced::widget::container(root)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
}

pub fn split<'a>(
    app: &crate::app::App,
    first: impl Into<El<'a>>,
    second: impl Into<El<'a>>,
) -> El<'a>
{
    if app.is_wide()
    {
        iced::widget::row![
            iced::widget::container(first).width(iced::Length::FillPortion(5)),
            iced::widget::container(second).width(iced::Length::FillPortion(6)),
        ]
        .spacing(22)
        .into()
    }
    else
    {
        iced::widget::column![first.into(), second.into()]
            .spacing(16)
            .into()
    }
}

pub fn section_title<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> El<'a>
{
    iced::widget::text(label)
        .font(crate::style::bold())
        .size(18)
        .color(crate::style::TEXT)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .into()
}

pub fn section_header_with_action<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    action: impl Into<El<'a>>,
) -> El<'a>
{
    iced::widget::row![
        iced::widget::container(section_title(label)).width(iced::Length::Fill),
        action.into(),
    ]
    .spacing(8)
    .width(iced::Length::Fill)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn group_label<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> El<'a>
{
    iced::widget::row![
        iced::widget::text(label)
            .font(crate::style::bold())
            .size(15)
            .color(crate::style::PRIMARY),
        horizontal_divider(),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn muted<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> El<'a>
{
    iced::widget::text(label)
        .size(13)
        .color(crate::style::MUTED)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .into()
}

pub fn notes<'a>(
    common: &crate::copy::Common,
    feeling: &'a str,
    strategy: &'a str,
    key_points: &'a str,
) -> impl Iterator<Item = El<'a>> + use<'a>
{
    [
        (common.feeling, feeling, crate::style::TEXT),
        (common.strategy, strategy, crate::style::WARN),
        (common.key_points, key_points, crate::style::MUTED),
    ]
    .into_iter()
    .filter(|(_, value, _)| !value.trim().is_empty())
    .map(|(label, value, color)| {
        iced::widget::row![
            iced::widget::text(label)
                .size(14)
                .color(crate::style::SUBTLE),
            iced::widget::text(value)
                .size(14)
                .color(color)
                .width(iced::Length::Fill)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
        ]
        .spacing(8)
        .into()
    })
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

pub fn action_row<'a>(
    buttons: impl IntoIterator<Item = El<'a>, IntoIter: ExactSizeIterator>,
) -> El<'a>
{
    let buttons = buttons.into_iter();
    let columns = buttons.len();
    iced::widget::grid(buttons)
        .columns(columns)
        .height(iced::Length::Shrink)
        .spacing(8)
        .into()
}

pub fn cards<'a>(app: &crate::app::App) -> iced::widget::Grid<'a, crate::app::Message>
{
    iced::widget::Grid::new()
        .columns(if app.is_wide() { 2 } else { 1 })
        .height(iced::Length::Shrink)
        .spacing(14)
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
            .size(16)
            .width(iced::Length::Fill)
            .height(50)
            .center()
            .font(crate::style::bold()),
    )
    .width(iced::Length::Fill)
    .padding([0, 16])
    .style(crate::style::primary_button)
    .on_press_maybe(message)
    .into()
}

pub fn secondary_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(14).height(44).center())
        .padding([0, 10])
        .style(crate::style::secondary_button)
        .on_press(message)
        .into()
}

pub fn wide_secondary_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    wide_secondary_button_enabled(label, Some(message))
}

pub fn wide_secondary_button_enabled<'a>(
    label: &'a str,
    message: Option<crate::app::Message>,
) -> El<'a>
{
    iced::widget::button(
        iced::widget::text(label)
            .size(15)
            .width(iced::Length::Fill)
            .height(46)
            .center(),
    )
    .width(iced::Length::Fill)
    .padding([0, 10])
    .style(crate::style::secondary_button)
    .on_press_maybe(message)
    .into()
}

pub fn danger_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(14).height(44).center())
        .padding([0, 10])
        .style(crate::style::danger_button)
        .on_press(message)
        .into()
}

pub fn danger_outline_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(14).height(44).center())
        .padding([0, 10])
        .style(crate::style::danger_outline_button)
        .on_press(message)
        .into()
}

pub fn ghost_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(iced::widget::text(label).size(14).height(44).center())
        .padding([0, 8])
        .style(crate::style::ghost_button)
        .on_press(message)
        .into()
}

pub fn badge<'a>(label: impl iced::widget::text::IntoFragment<'a>, color: iced::Color) -> El<'a>
{
    iced::widget::container(
        iced::widget::text(label)
            .size(13)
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
    kind: crate::keyboard::Kind,
) -> iced::widget::Column<'a, crate::app::Message>
{
    iced::widget::column![
        iced::widget::text(label)
            .size(14)
            .color(crate::style::MUTED),
        iced::widget::text_input(placeholder, value)
            .on_input(on_input)
            .secure(kind == crate::keyboard::Kind::Password)
            .padding([13, 14])
            .size(16)
            .font(crate::style::regular())
            .style(crate::keyboard::appearance(kind, label)),
    ]
    .spacing(6)
}

pub fn pick_field<'a, T: Clone + PartialEq + std::fmt::Display + 'a>(
    label: &'a str,
    options: Vec<T>,
    selected: Option<T>,
    on_select: impl Fn(T) -> crate::app::Message + 'a,
) -> El<'a>
{
    iced::widget::column![
        iced::widget::text(label)
            .size(14)
            .color(crate::style::MUTED),
        iced::widget::pick_list(options, selected, on_select)
            .placeholder(label)
            .width(iced::Length::Fill)
            .padding([13, 14])
            .text_size(16)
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
        .size(23)
        .spacing(10)
        .text_size(15)
        .text_line_height(iced::Pixels(44.0))
        .style(crate::style::checkbox)
        .text_wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .font(crate::style::regular())
        .into()
}

pub fn stat_line<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    value: impl iced::widget::text::IntoFragment<'a>,
) -> El<'a>
{
    iced::widget::row![
        iced::widget::text(label)
            .size(13)
            .color(crate::style::MUTED)
            .width(iced::Length::Fill),
        iced::widget::text(value)
            .size(14)
            .width(iced::Length::FillPortion(2))
            .align_x(iced::Alignment::End)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .font(crate::style::medium())
            .color(crate::style::TEXT),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn metric_tile<'a>(
    label: impl iced::widget::text::IntoFragment<'a>,
    value: impl iced::widget::text::IntoFragment<'a>,
    color: iced::Color,
) -> El<'a>
{
    iced::widget::container(
        iced::widget::column![
            iced::widget::text(label)
                .size(13)
                .color(crate::style::MUTED),
            iced::widget::text(value)
                .size(21)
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
            .size(13)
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

pub fn loading<'a>(label: impl iced::widget::text::IntoFragment<'a>) -> El<'a>
{
    iced::widget::container(
        iced::widget::text(label)
            .size(14)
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

pub fn welcome<'a>(app: &crate::app::App, title: &'a str, hint: &'a str, action: El<'a>) -> El<'a>
{
    centered(
        iced::widget::column![
            crate::icon::dumbbell(if app.is_compact() { 164.0 } else { 228.0 }),
            iced::widget::text(title)
                .size(21)
                .font(crate::style::bold())
                .center(),
            iced::widget::text(hint)
                .size(15)
                .color(crate::style::MUTED)
                .center(),
            gap(5.0),
            action,
        ]
        .width(iced::Length::Fill)
        .max_width(400)
        .align_x(iced::Alignment::Center)
        .spacing(12)
        .padding([16, 12]),
    )
}

pub fn create_button<'a>(label: &'a str, message: crate::app::Message) -> El<'a>
{
    iced::widget::button(
        iced::widget::container(
            iced::widget::row![
                crate::icon::Icon::Plus.draw(19, crate::style::INK),
                iced::widget::text(label)
                    .size(15)
                    .font(crate::style::bold()),
            ]
            .align_y(iced::Alignment::Center)
            .spacing(7),
        )
        .center_x(iced::Length::Fill)
        .center_y(48),
    )
    .width(iced::Length::Fill)
    .padding(0)
    .style(crate::style::primary_button)
    .on_press(message)
    .into()
}

pub fn form_action<'a>(
    label: &'a str,
    saving: bool,
    error: Option<&'a str>,
    message: crate::app::Message,
) -> El<'a>
{
    let mut footer = iced::widget::column![].spacing(6);
    if let Some(error) = error
    {
        footer = footer.push(
            iced::widget::container(
                iced::widget::scrollable(
                    iced::widget::text(error)
                        .size(14)
                        .color(crate::style::DANGER)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
                )
                .height(iced::Length::Shrink),
            )
            .max_height(56),
        );
    }
    footer
        .push(primary_button_enabled(label, (!saving).then_some(message)))
        .into()
}
