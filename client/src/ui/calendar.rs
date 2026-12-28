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
    grid(lang, year, month, |key| {
        let message = action(key);
        let active = message.is_some();
        (message, active)
    })
}

#[derive(Debug, Clone)]
pub enum Change
{
    Toggle,
    Previous,
    Next,
    Pick(String),
}

#[derive(Debug, Clone, Default)]
pub struct Picker
{
    month: Option<(i32, u32)>,
}

impl Picker
{
    pub fn month(&self) -> Option<(i32, u32)>
    {
        self.month
    }

    pub fn close(&mut self)
    {
        self.month = None;
    }

    pub fn change(&mut self, change: Change, date: &str) -> Option<String>
    {
        match change
        {
            Change::Toggle =>
            {
                self.month = match self.month
                {
                    Some(_) => None,
                    None => Some(anchor(date)),
                };
                None
            },
            Change::Previous =>
            {
                self.step(-1);
                None
            },
            Change::Next =>
            {
                self.step(1);
                None
            },
            Change::Pick(date) =>
            {
                self.close();
                Some(date)
            },
        }
    }

    fn step(&mut self, delta: i32)
    {
        if let Some((year, month)) = self.month
        {
            self.month = Some(crate::platform::shift_month(year, month, delta));
        }
    }

    pub fn view<'a>(
        &'a self,
        lang: crate::i18n::Lang,
        label: &'a str,
        placeholder: &'a str,
        value: &'a str,
        on_input: impl Fn(String) -> crate::app::Message + 'a,
        change: impl Fn(Change) -> crate::app::Message + 'a,
    ) -> iced::widget::Column<'a, crate::app::Message>
    {
        let open = self.month();
        let button = iced::widget::button(
            iced::widget::container(crate::icon::Icon::Calendar.draw(
                20,
                if open.is_some()
                {
                    crate::style::PRIMARY
                }
                else
                {
                    crate::style::MUTED
                },
            ))
            .center(46),
        )
        .padding(0)
        .width(46)
        .height(46)
        .style(crate::style::secondary_button)
        .on_press(change(Change::Toggle));
        let field = iced::widget::row![
            iced::widget::container(super::text_field(
                label,
                placeholder,
                value,
                on_input,
                crate::keyboard::Kind::Text,
            ))
            .width(iced::Length::Fill),
            button,
        ]
        .spacing(8)
        .align_y(iced::Alignment::End);
        let mut content = iced::widget::column![field]
            .spacing(6)
            .width(iced::Length::Fill);
        if let Some((year, month)) = open
        {
            let previous = change(Change::Previous);
            let next = change(Change::Next);
            let pick = move |date| change(Change::Pick(date));
            let selected = crate::platform::valid_date(value.trim()).then_some(value.trim());
            content = content.push(super::inset_card(
                iced::widget::column![
                    header(lang, year, month, previous, next),
                    picker_month(lang, year, month, selected, pick),
                ]
                .spacing(6),
            ));
        }
        content
    }
}

fn picker_month<'a>(
    lang: crate::i18n::Lang,
    year: i32,
    month: u32,
    selected: Option<&str>,
    on_pick: impl Fn(String) -> crate::app::Message,
) -> super::El<'a>
{
    grid(lang, year, month, |key| {
        let active = selected == Some(key.as_str());
        (Some(on_pick(key)), active)
    })
}

fn grid<'a>(
    lang: crate::i18n::Lang,
    year: i32,
    month: u32,
    mut action: impl FnMut(String) -> (Option<crate::app::Message>, bool),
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
        let (message, active) = action(key);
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

fn anchor(date: &str) -> (i32, u32)
{
    let date = date.trim();
    if crate::platform::valid_date(date)
    {
        crate::platform::parse_year_month(date).unwrap_or_else(crate::platform::current_month)
    }
    else
    {
        crate::platform::current_month()
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn picker_anchors_leap_month_and_navigates_across_years()
    {
        let mut picker = super::Picker::default();
        assert_eq!(picker.change(super::Change::Toggle, "2024-02-29"), None);
        assert_eq!(picker.month(), Some((2024, 2)));
        assert_eq!(picker.change(super::Change::Previous, "2024-02-29"), None);
        assert_eq!(picker.month(), Some((2024, 1)));
        assert_eq!(picker.change(super::Change::Previous, "2024-02-29"), None);
        assert_eq!(picker.month(), Some((2023, 12)));
        assert_eq!(picker.change(super::Change::Next, "2024-02-29"), None);
        assert_eq!(picker.month(), Some((2024, 1)));
        picker.close();
        assert_eq!(picker.change(super::Change::Toggle, "2025-12-31"), None);
        assert_eq!(picker.month(), Some((2025, 12)));
        assert_eq!(picker.change(super::Change::Next, "2025-12-31"), None);
        assert_eq!(picker.month(), Some((2026, 1)));
        assert_eq!(picker.change(super::Change::Toggle, "2025-12-31"), None);
        assert_eq!(picker.month(), None);
    }

    #[test]
    fn picker_selects_day_and_closes()
    {
        let mut picker = super::Picker::default();
        picker.change(super::Change::Toggle, "2024-02-01");
        assert_eq!(
            picker.change(super::Change::Pick("2024-02-29".into()), "2024-02-01"),
            Some("2024-02-29".into())
        );
        assert_eq!(picker.month(), None);
    }

    #[test]
    fn picker_empty_or_invalid_date_falls_back_to_current_month()
    {
        let current = crate::platform::current_month();
        let mut picker = super::Picker::default();
        assert_eq!(picker.change(super::Change::Toggle, ""), None);
        assert_eq!(picker.month(), Some(current));
        picker.close();
        assert_eq!(picker.change(super::Change::Toggle, "2025-02-29"), None);
        assert_eq!(picker.month(), Some(current));
    }
}
