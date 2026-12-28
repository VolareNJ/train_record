pub const BG: iced::Color = iced::color!(0x0e1011);
pub const CHROME: iced::Color = iced::color!(0x121615);
pub const SURFACE: iced::Color = iced::color!(0x191e1e);
pub const SURFACE_2: iced::Color = iced::color!(0x222928);
pub const SURFACE_3: iced::Color = iced::color!(0x303b39);
pub const BORDER: iced::Color = iced::color!(0x45524f);
pub const BORDER_SOFT: iced::Color = iced::color!(0x303938);
pub const TEXT: iced::Color = iced::color!(0xf4f6f3);
pub const MUTED: iced::Color = iced::color!(0xb4bcb9);
pub const SUBTLE: iced::Color = iced::color!(0x929c99);
pub const PRIMARY: iced::Color = iced::color!(0xc3f45b);
pub const PRIMARY_LIGHT: iced::Color = iced::color!(0xd1f986);
pub const PRIMARY_DARK: iced::Color = iced::color!(0xa6d643);
pub const INK: iced::Color = iced::color!(0x172009);
pub const SUCCESS: iced::Color = iced::color!(0x68dfbd);
pub const WEIGHT: iced::Color = iced::color!(0x86c8ff);
pub const DANGER: iced::Color = iced::color!(0xff8a86);
pub const WARN: iced::Color = iced::color!(0xffc572);

pub fn regular() -> iced::Font
{
    iced::Font::with_name("Carlito")
}

pub fn medium() -> iced::Font
{
    iced::Font {
        weight: iced::font::Weight::Medium,
        ..regular()
    }
}

pub fn bold() -> iced::Font
{
    iced::Font {
        weight: iced::font::Weight::Bold,
        ..iced::Font::with_name("Train Sans")
    }
}

fn border(color: iced::Color, radius: f32) -> iced::Border
{
    iced::Border {
        color,
        width: 1.0,
        radius: radius.into(),
    }
}

fn solid_button(background: iced::Color, text_color: iced::Color) -> iced::widget::button::Style
{
    iced::widget::button::Style {
        background: Some(background.into()),
        text_color,
        border: iced::border::rounded(12),
        ..Default::default()
    }
}

pub fn primary_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => PRIMARY_LIGHT,
        iced::widget::button::Status::Pressed => PRIMARY_DARK,
        iced::widget::button::Status::Disabled => return solid_button(SURFACE_3, SUBTLE),
        iced::widget::button::Status::Active => PRIMARY,
    };
    solid_button(background, INK)
}

pub fn secondary_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => SURFACE_3,
        iced::widget::button::Status::Pressed => BG,
        iced::widget::button::Status::Disabled => return solid_button(SURFACE, SUBTLE),
        iced::widget::button::Status::Active => SURFACE_2,
    };
    iced::widget::button::Style {
        border: border(BORDER, 11.0),
        ..solid_button(background, TEXT)
    }
}

pub fn ghost_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => SURFACE_2,
        iced::widget::button::Status::Pressed => SURFACE_3,
        _ => iced::Color::TRANSPARENT,
    };
    solid_button(background, MUTED)
}

pub fn series_button(
    color: iced::Color,
    hidden: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style
{
    move |_, status| {
        let alpha = match status
        {
            iced::widget::button::Status::Hovered => 0.15,
            iced::widget::button::Status::Pressed => 0.22,
            _ if hidden => 0.0,
            _ => 0.06,
        };
        let edge = if hidden
        {
            BORDER_SOFT
        }
        else
        {
            color.scale_alpha(0.24)
        };
        iced::widget::button::Style {
            border: border(edge, 10.0),
            ..solid_button(color.scale_alpha(alpha), color)
        }
    }
}

pub fn danger_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => iced::color!(0xffaaa3),
        iced::widget::button::Status::Pressed => iced::color!(0xe66e6a),
        iced::widget::button::Status::Disabled => return solid_button(SURFACE_3, SUBTLE),
        _ => DANGER,
    };
    solid_button(background, BG)
}

pub fn danger_outline_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let alpha = match status
    {
        iced::widget::button::Status::Hovered => 0.14,
        iced::widget::button::Status::Pressed => 0.22,
        _ => 0.045,
    };
    iced::widget::button::Style {
        border: border(DANGER.scale_alpha(0.29), 11.0),
        ..solid_button(DANGER.scale_alpha(alpha), DANGER)
    }
}

pub fn nav_button(
    active: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style
{
    move |theme, status| {
        if active
        {
            let alpha = match status
            {
                iced::widget::button::Status::Hovered => 0.16,
                iced::widget::button::Status::Pressed => 0.23,
                _ => 0.09,
            };
            solid_button(PRIMARY.scale_alpha(alpha), PRIMARY)
        }
        else
        {
            ghost_button(theme, status)
        }
    }
}

fn panel(background: iced::Color, edge: iced::Color, radius: f32)
-> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(background.into()),
        border: border(edge, radius),
        ..Default::default()
    }
}

pub fn card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    panel(SURFACE, BORDER_SOFT, 18.0)
}

pub fn hero_card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    panel(iced::color!(0x202c23), iced::color!(0x435637), 20.0)
}

pub fn card_flat(_theme: &iced::Theme) -> iced::widget::container::Style
{
    panel(SURFACE_2, BORDER_SOFT, 14.0)
}

pub fn inset_card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    panel(BG, BORDER_SOFT, 12.0)
}

pub fn badge(color: iced::Color) -> impl Fn(&iced::Theme) -> iced::widget::container::Style
{
    move |_| iced::widget::container::Style {
        text_color: Some(color),
        background: Some(color.scale_alpha(0.10).into()),
        border: iced::border::rounded(9),
        ..Default::default()
    }
}

pub fn text_input(
    _theme: &iced::Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style
{
    let edge = match status
    {
        iced::widget::text_input::Status::Focused { .. } => PRIMARY,
        iced::widget::text_input::Status::Hovered => SUBTLE,
        _ => BORDER,
    };
    iced::widget::text_input::Style {
        background: SURFACE_2.into(),
        border: border(edge, 12.0),
        icon: MUTED,
        placeholder: SUBTLE,
        value: TEXT,
        selection: PRIMARY.scale_alpha(0.30),
    }
}

pub fn checkbox(
    _theme: &iced::Theme,
    status: iced::widget::checkbox::Status,
) -> iced::widget::checkbox::Style
{
    let checked = match status
    {
        iced::widget::checkbox::Status::Active { is_checked }
        | iced::widget::checkbox::Status::Hovered { is_checked }
        | iced::widget::checkbox::Status::Disabled { is_checked } => is_checked,
    };
    iced::widget::checkbox::Style {
        background: (if checked { PRIMARY } else { SURFACE_2 }).into(),
        border: border(if checked { PRIMARY } else { SUBTLE }, 6.0),
        icon_color: INK,
        text_color: Some(TEXT),
    }
}

pub fn radio(
    _theme: &iced::Theme,
    status: iced::widget::radio::Status,
) -> iced::widget::radio::Style
{
    let selected = match status
    {
        iced::widget::radio::Status::Active { is_selected }
        | iced::widget::radio::Status::Hovered { is_selected } => is_selected,
    };
    iced::widget::radio::Style {
        background: SURFACE_2.into(),
        dot_color: PRIMARY,
        border_width: 1.0,
        border_color: if selected { PRIMARY } else { SUBTLE },
        text_color: Some(TEXT),
    }
}

pub fn pick_list(
    _theme: &iced::Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style
{
    let edge = match status
    {
        iced::widget::pick_list::Status::Hovered => SUBTLE,
        iced::widget::pick_list::Status::Opened { .. } => PRIMARY,
        iced::widget::pick_list::Status::Active => BORDER,
    };
    iced::widget::pick_list::Style {
        text_color: TEXT,
        placeholder_color: SUBTLE,
        handle_color: MUTED,
        background: SURFACE_2.into(),
        border: border(edge, 12.0),
    }
}

pub fn app_background(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(BG.into()),
        ..Default::default()
    }
}

pub fn list_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let (background, edge) = match status
    {
        iced::widget::button::Status::Hovered => (SURFACE_2, PRIMARY.scale_alpha(0.44)),
        iced::widget::button::Status::Pressed => (SURFACE_3, PRIMARY),
        _ => (SURFACE, BORDER_SOFT),
    };
    iced::widget::button::Style {
        border: border(edge, 16.0),
        ..solid_button(background, TEXT)
    }
}

pub fn pick_menu(_theme: &iced::Theme) -> iced::overlay::menu::Style
{
    iced::overlay::menu::Style {
        background: SURFACE_2.into(),
        border: border(BORDER, 12.0),
        text_color: TEXT,
        selected_text_color: INK,
        selected_background: PRIMARY.into(),
        shadow: iced::Shadow {
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 18.0,
            color: iced::Color::BLACK.scale_alpha(0.30),
        },
    }
}

pub fn toast(color: iced::Color) -> impl Fn(&iced::Theme) -> iced::widget::container::Style
{
    move |_| panel(CHROME, color.scale_alpha(0.62), 24.0)
}

pub fn calendar_day(
    active: bool,
    today: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style
{
    move |theme, status| {
        if active && today
        {
            return primary_button(theme, status);
        }
        let base = if active
        {
            let alpha = match status
            {
                iced::widget::button::Status::Hovered => 0.24,
                iced::widget::button::Status::Pressed => 0.32,
                _ => 0.12,
            };
            solid_button(PRIMARY.scale_alpha(alpha), PRIMARY_LIGHT)
        }
        else
        {
            solid_button(
                iced::Color::TRANSPARENT,
                if today { PRIMARY } else { MUTED },
            )
        };
        iced::widget::button::Style {
            border: if today
            {
                border(PRIMARY, 12.0)
            }
            else
            {
                iced::border::rounded(12)
            },
            ..base
        }
    }
}
pub fn scrollable(
    _theme: &iced::Theme,
    status: iced::widget::scrollable::Status,
) -> iced::widget::scrollable::Style
{
    let scroller_color = match status
    {
        iced::widget::scrollable::Status::Hovered { .. } => MUTED,
        _ => SURFACE_3,
    };
    let rail = iced::widget::scrollable::Rail {
        background: None,
        border: iced::Border {
            radius: 4.0.into(),
            ..iced::Border::default()
        },
        scroller: iced::widget::scrollable::Scroller {
            background: iced::Background::Color(scroller_color),
            border: iced::Border {
                radius: 4.0.into(),
                ..iced::Border::default()
            },
        },
    };
    iced::widget::scrollable::Style {
        container: iced::widget::container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: iced::widget::scrollable::AutoScroll {
            background: iced::Background::Color(SURFACE_3),
            border: iced::Border {
                radius: 999.0.into(),
                width: 1.0,
                color: BORDER,
            },
            shadow: iced::Shadow::default(),
            icon: TEXT,
        },
    }
}
