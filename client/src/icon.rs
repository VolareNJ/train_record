#[derive(Clone, Copy)]
pub enum Icon
{
    Today,
    Train,
    Calendar,
    Library,
    Profile,
    Globe,
    Back,
    Next,
    Go,
    Lock,
    Shield,
    Eye,
    EyeOff,
    Plus,
    Check,
    Chart,
}

impl Icon
{
    fn bytes(self) -> &'static [u8]
    {
        match self
        {
            Self::Today => include_bytes!("../assets/icons/today.svg"),
            Self::Train => include_bytes!("../assets/icons/train.svg"),
            Self::Calendar => include_bytes!("../assets/icons/calendar.svg"),
            Self::Library => include_bytes!("../assets/icons/library.svg"),
            Self::Profile => include_bytes!("../assets/icons/profile.svg"),
            Self::Globe => include_bytes!("../assets/icons/globe.svg"),
            Self::Back => include_bytes!("../assets/icons/back.svg"),
            Self::Next => include_bytes!("../assets/icons/next.svg"),
            Self::Go => include_bytes!("../assets/icons/go.svg"),
            Self::Lock => include_bytes!("../assets/icons/lock.svg"),
            Self::Shield => include_bytes!("../assets/icons/shield.svg"),
            Self::Eye => include_bytes!("../assets/icons/eye.svg"),
            Self::EyeOff => include_bytes!("../assets/icons/eye-off.svg"),
            Self::Plus => include_bytes!("../assets/icons/plus.svg"),
            Self::Check => include_bytes!("../assets/icons/check.svg"),
            Self::Chart => include_bytes!("../assets/icons/chart.svg"),
        }
    }

    pub fn draw<'a>(self, size: u32, color: iced::Color) -> iced::widget::Svg<'a>
    {
        iced::widget::svg(iced::widget::svg::Handle::from_memory(self.bytes()))
            .width(size)
            .height(size)
            .style(move |_, _| iced::widget::svg::Style { color: Some(color) })
    }
}

pub fn mark<'a>() -> iced::widget::Svg<'a>
{
    iced::widget::svg(iced::widget::svg::Handle::from_memory(
        include_bytes!("../assets/mark.svg").as_slice(),
    ))
    .width(36)
    .height(28)
}

pub fn dumbbell<'a>(height: f32) -> iced::widget::Svg<'a>
{
    iced::widget::svg(iced::widget::svg::Handle::from_memory(
        include_bytes!("../assets/dumbbell.svg").as_slice(),
    ))
    .width(iced::Length::Fill)
    .height(height)
}
