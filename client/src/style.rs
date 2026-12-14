pub const BG: iced::Color = iced::Color::from_rgb8(0x0a, 0x0e, 0x15);
pub const SURFACE: iced::Color = iced::Color::from_rgb8(0x12, 0x19, 0x23);
pub const SURFACE_2: iced::Color = iced::Color::from_rgb8(0x18, 0x22, 0x30);
pub const SURFACE_3: iced::Color = iced::Color::from_rgb8(0x22, 0x30, 0x44);
pub const BORDER: iced::Color = iced::Color::from_rgb8(0x2a, 0x38, 0x4d);
pub const BORDER_SOFT: iced::Color = iced::Color::from_rgb8(0x1d, 0x28, 0x38);
pub const TEXT: iced::Color = iced::Color::from_rgb8(0xee, 0xf3, 0xfb);
pub const MUTED: iced::Color = iced::Color::from_rgb8(0x95, 0xa4, 0xb8);
pub const SUBTLE: iced::Color = iced::Color::from_rgb8(0x6d, 0x7c, 0x91);
pub const PRIMARY: iced::Color = iced::Color::from_rgb8(0x4c, 0x8d, 0xff);
pub const PRIMARY_LIGHT: iced::Color = iced::Color::from_rgb8(0x7a, 0xab, 0xff);
pub const PRIMARY_DARK: iced::Color = iced::Color::from_rgb8(0x2f, 0x6f, 0xe0);
pub const SUCCESS: iced::Color = iced::Color::from_rgb8(0x38, 0xc9, 0x8b);
pub const DANGER: iced::Color = iced::Color::from_rgb8(0xff, 0x6b, 0x7a);
pub const WARN: iced::Color = iced::Color::from_rgb8(0xf5, 0xb9, 0x42);

pub const FONT_NAME: &str = "Carlito";

pub fn regular() -> iced::Font
{
    iced::Font::with_name(FONT_NAME)
}

pub fn medium() -> iced::Font
{
    iced::Font {
        weight: iced::font::Weight::Medium,
        ..iced::Font::with_name(FONT_NAME)
    }
}

pub fn bold() -> iced::Font
{
    iced::Font {
        weight: iced::font::Weight::Semibold,
        ..iced::Font::with_name(FONT_NAME)
    }
}

fn soft_shadow() -> iced::Shadow
{
    iced::Shadow {
        offset: iced::Vector::new(0.0, 4.0),
        blur_radius: 14.0,
        color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.22),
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
        iced::widget::button::Status::Disabled => SURFACE_2,
        iced::widget::button::Status::Active => PRIMARY,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: if matches!(status, iced::widget::button::Status::Disabled)
        {
            SUBTLE
        }
        else
        {
            iced::Color::WHITE
        },
        border: iced::Border {
            radius: 12.0.into(),
            ..iced::Border::default()
        },
        shadow: iced::Shadow {
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 14.0,
            color: iced::Color::from_rgba(PRIMARY.r, PRIMARY.g, PRIMARY.b, 0.28),
        },
        snap: true,
    }
}

pub fn secondary_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => SURFACE_3,
        iced::widget::button::Status::Pressed => SURFACE,
        iced::widget::button::Status::Disabled => SURFACE,
        _ => SURFACE_2,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: if matches!(status, iced::widget::button::Status::Disabled)
        {
            SUBTLE
        }
        else
        {
            TEXT
        },
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: 11.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn ghost_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    iced::widget::button::Style {
        background: match status
        {
            iced::widget::button::Status::Hovered => Some(iced::Background::Color(SURFACE_2)),
            iced::widget::button::Status::Pressed => Some(iced::Background::Color(SURFACE_3)),
            _ => None,
        },
        text_color: MUTED,
        border: iced::Border {
            radius: 10.0.into(),
            ..iced::Border::default()
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn pill_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => SURFACE_3,
        iced::widget::button::Status::Pressed => SURFACE_2,
        _ => SURFACE_2,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: MUTED,
        border: iced::Border {
            color: BORDER_SOFT,
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn danger_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => iced::Color::from_rgb8(0xff, 0x85, 0x90),
        iced::widget::button::Status::Pressed => iced::Color::from_rgb8(0xd9, 0x4f, 0x5d),
        iced::widget::button::Status::Disabled => SURFACE_2,
        _ => DANGER,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: if matches!(status, iced::widget::button::Status::Disabled)
        {
            SUBTLE
        }
        else
        {
            iced::Color::WHITE
        },
        border: iced::Border {
            radius: 12.0.into(),
            ..iced::Border::default()
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn danger_outline_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered =>
        {
            iced::Color::from_rgba(DANGER.r, DANGER.g, DANGER.b, 0.16)
        },
        iced::widget::button::Status::Pressed =>
        {
            iced::Color::from_rgba(DANGER.r, DANGER.g, DANGER.b, 0.26)
        },
        _ => SURFACE_2,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: DANGER,
        border: iced::Border {
            color: iced::Color::from_rgba(DANGER.r, DANGER.g, DANGER.b, 0.42),
            width: 1.0,
            radius: 11.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn nav_button(
    active: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'static
{
    move |_theme, status| iced::widget::button::Style {
        background: if active
        {
            Some(iced::Background::Color(iced::Color::from_rgba(
                PRIMARY.r, PRIMARY.g, PRIMARY.b, 0.14,
            )))
        }
        else
        {
            match status
            {
                iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed =>
                {
                    Some(iced::Background::Color(SURFACE_2))
                },
                _ => None,
            }
        },
        text_color: if active { PRIMARY_LIGHT } else { MUTED },
        border: iced::Border {
            radius: 14.0.into(),
            ..iced::Border::default()
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(SURFACE)),
        border: iced::Border {
            color: BORDER_SOFT,
            width: 1.0,
            radius: 16.0.into(),
        },
        shadow: soft_shadow(),
        snap: true,
    }
}

pub fn hero_card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(iced::Color::from_rgb8(
            0x12, 0x1f, 0x34,
        ))),
        border: iced::Border {
            color: iced::Color::from_rgba(PRIMARY.r, PRIMARY.g, PRIMARY.b, 0.32),
            width: 1.0,
            radius: 18.0.into(),
        },
        shadow: iced::Shadow {
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 20.0,
            color: iced::Color::from_rgba(PRIMARY.r, PRIMARY.g, PRIMARY.b, 0.10),
        },
        snap: true,
    }
}

pub fn card_flat(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(SURFACE_2)),
        border: iced::Border {
            color: BORDER_SOFT,
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn inset_card(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(BG)),
        border: iced::Border {
            color: BORDER_SOFT,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn badge(
    color: iced::Color,
) -> impl Fn(&iced::Theme) -> iced::widget::container::Style + 'static
{
    move |_theme| iced::widget::container::Style {
        text_color: Some(color),
        background: Some(iced::Background::Color(iced::Color::from_rgba(
            color.r, color.g, color.b, 0.14,
        ))),
        border: iced::Border {
            color: iced::Color::from_rgba(color.r, color.g, color.b, 0.32),
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn text_input(
    _theme: &iced::Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style
{
    let border_color = match status
    {
        iced::widget::text_input::Status::Focused { .. } => PRIMARY,
        iced::widget::text_input::Status::Hovered => BORDER,
        _ => BORDER_SOFT,
    };
    iced::widget::text_input::Style {
        background: iced::Background::Color(SURFACE_2),
        border: iced::Border {
            color: border_color,
            width: 1.0,
            radius: 12.0.into(),
        },
        icon: MUTED,
        placeholder: SUBTLE,
        value: TEXT,
        selection: PRIMARY_DARK,
    }
}

pub fn pick_list(
    _theme: &iced::Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style
{
    let border_color = match status
    {
        iced::widget::pick_list::Status::Hovered => PRIMARY,
        iced::widget::pick_list::Status::Opened { .. } => PRIMARY,
        iced::widget::pick_list::Status::Active => BORDER_SOFT,
    };
    iced::widget::pick_list::Style {
        text_color: TEXT,
        placeholder_color: SUBTLE,
        handle_color: MUTED,
        background: iced::Background::Color(SURFACE_2),
        border: iced::Border {
            color: border_color,
            width: 1.0,
            radius: 12.0.into(),
        },
    }
}

pub fn app_background(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(BG)),
        ..iced::widget::container::Style::default()
    }
}

pub fn list_button(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style
{
    let background = match status
    {
        iced::widget::button::Status::Hovered => SURFACE_2,
        iced::widget::button::Status::Pressed => SURFACE_3,
        _ => SURFACE,
    };
    iced::widget::button::Style {
        background: Some(iced::Background::Color(background)),
        text_color: TEXT,
        border: iced::Border {
            color: BORDER_SOFT,
            width: 1.0,
            radius: 16.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
    }
}

pub fn pick_menu(_theme: &iced::Theme) -> iced::overlay::menu::Style
{
    iced::overlay::menu::Style {
        background: iced::Background::Color(SURFACE_2),
        border: iced::Border {
            color: BORDER,
            width: 1.0,
            radius: 12.0.into(),
        },
        text_color: TEXT,
        selected_text_color: iced::Color::WHITE,
        selected_background: iced::Background::Color(PRIMARY_DARK),
        shadow: iced::Shadow {
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 18.0,
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.30),
        },
    }
}

pub fn toast(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        text_color: Some(TEXT),
        background: Some(iced::Background::Color(SURFACE_3)),
        border: iced::Border {
            color: iced::Color::from_rgba(PRIMARY.r, PRIMARY.g, PRIMARY.b, 0.45),
            width: 1.0,
            radius: 14.0.into(),
        },
        shadow: iced::Shadow {
            offset: iced::Vector::new(0.0, 8.0),
            blur_radius: 22.0,
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.35),
        },
        snap: true,
    }
}

pub fn section_bar(_theme: &iced::Theme) -> iced::widget::container::Style
{
    iced::widget::container::Style {
        background: Some(iced::Background::Color(PRIMARY)),
        border: iced::Border {
            radius: 2.0.into(),
            ..iced::Border::default()
        },
        ..iced::widget::container::Style::default()
    }
}

pub fn calendar_day(
    active: bool,
    today: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style + 'static
{
    move |_theme, status| iced::widget::button::Style {
        background: Some(iced::Background::Color(
            if active
            {
                match status
                {
                    iced::widget::button::Status::Hovered => PRIMARY_LIGHT,
                    iced::widget::button::Status::Pressed => PRIMARY_DARK,
                    _ => PRIMARY,
                }
            }
            else
            {
                match status
                {
                    iced::widget::button::Status::Hovered => SURFACE_3,
                    _ => SURFACE_2,
                }
            },
        )),
        text_color: if active { iced::Color::WHITE } else { TEXT },
        border: iced::Border {
            color: if today && !active
            {
                PRIMARY
            }
            else
            {
                BORDER_SOFT
            },
            width: if today && !active { 1.5 } else { 1.0 },
            radius: 12.0.into(),
        },
        shadow: iced::Shadow::default(),
        snap: true,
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
