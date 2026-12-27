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

pub fn period<'a>(
    lang: crate::i18n::Lang,
    year: i32,
    month: u32,
    years: impl Iterator<Item = i32>,
    select_year: impl Fn(i32) -> crate::app::Message + 'a,
    select_month: impl Fn(u32) -> crate::app::Message + 'a,
) -> super::El<'a>
{
    let mut years: Vec<_> = years.chain(std::iter::once(year)).collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years.dedup();
    let year_pick = iced::widget::pick_list(years, Some(year), select_year)
        .width(102)
        .padding([12, 12])
        .text_size(15)
        .font(crate::style::regular())
        .style(crate::style::pick_list)
        .menu_style(crate::style::pick_menu);
    let month_pick = iced::widget::pick_list(
        std::array::from_fn::<_, 12, _>(|i| i as u32 + 1),
        Some(month),
        select_month,
    )
    .width(78)
    .padding([12, 10])
    .text_size(15)
    .font(crate::style::regular())
    .style(crate::style::pick_list)
    .menu_style(crate::style::pick_menu);
    iced::widget::row![
        super::muted(crate::copy::history::text(lang).period),
        iced::widget::space().width(iced::Length::Fill),
        year_pick,
        month_pick,
    ]
    .spacing(6)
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
