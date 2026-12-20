pub fn header<'a>(
    lang: crate::i18n::Lang,
    year: i32,
    month: u32,
    previous: crate::app::Message,
    next: crate::app::Message,
) -> super::El<'a>
{
    let text = crate::copy::history::text(lang);
    iced::widget::row![
        super::ghost_button(text.prev, previous),
        iced::widget::text(crate::platform::month_key(year, month))
            .size(19)
            .font(crate::style::bold())
            .width(iced::Length::Fill)
            .center(),
        super::ghost_button(text.next, next),
    ]
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn month<'a>(
    lang: crate::i18n::Lang,
    year: i32,
    month: u32,
    action: impl Fn(String) -> Option<crate::app::Message>,
) -> super::El<'a>
{
    let headings = crate::copy::history::text(lang)
        .weekdays
        .into_iter()
        .map(|label| {
            iced::widget::text(label)
                .size(12)
                .width(iced::Length::Fill)
                .height(28)
                .center()
                .color(crate::style::SUBTLE)
                .into()
        });
    let today = crate::platform::today();
    let offset = crate::platform::weekday_index(year, month, 1);
    let days = crate::platform::days_in_month(year, month);
    let cells = (0..offset + days).map(|index| {
        if index < offset
        {
            return iced::widget::space()
                .width(iced::Length::Fill)
                .height(44)
                .into();
        }
        let day = index + 1 - offset;
        let key = crate::platform::date_key(year, month, day);
        let is_today = key == today;
        let message = action(key);
        let active = message.is_some();
        iced::widget::button(
            iced::widget::text(day)
                .width(iced::Length::Fill)
                .height(44)
                .size(15)
                .font(
                    if active || is_today
                    {
                        crate::style::bold()
                    }
                    else
                    {
                        crate::style::regular()
                    },
                )
                .center(),
        )
        .width(iced::Length::Fill)
        .padding(0)
        .style(crate::style::calendar_day(active, is_today))
        .on_press_maybe(message)
        .into()
    });
    iced::widget::grid(headings.chain(cells))
        .columns(7)
        .height(iced::Length::Shrink)
        .spacing(3)
        .into()
}
