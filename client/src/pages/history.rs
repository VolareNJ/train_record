#[derive(Debug, Clone)]
pub struct State
{
    pub year: i32,
    pub month: u32,
    pub calendar: Option<crate::model::Calendar>,
    pub fetch: super::Fetch,
    pub error: Option<String>,
    pub browse: crate::ui::exercises::Browse,
    pub days_expanded: bool,
}

impl State
{
    pub fn new() -> Self
    {
        let (year, month) = crate::platform::current_month();
        Self {
            year,
            month,
            calendar: None,
            fetch: super::Fetch::default(),
            error: None,
            browse: crate::ui::exercises::Browse::default(),
            days_expanded: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Prev,
    Next,
    ThisMonth,
    Year(i32),
    Month(u32),
    Browse(crate::ui::exercises::Change),
    ToggleDays,
    Loaded(
        i32,
        u32,
        Result<crate::model::Calendar, crate::api::ApiError>,
    ),
}

fn set_month(state: &mut State, year: i32, month: u32) -> bool
{
    if (state.year, state.month) == (year, month)
    {
        return false;
    }
    state.year = year;
    state.month = month;
    state.calendar = None;
    state.days_expanded = false;
    state.fetch.finish();
    true
}

fn fetch_calendar(app: &mut crate::app::App) -> iced::Task<crate::app::Message>
{
    app.history.error = None;
    let api = app.api.clone();
    let year = app.history.year;
    let month = app.history.month;
    let task = iced::Task::perform(
        async move { api.calendar(year, month).await },
        move |result| crate::app::Message::History(Message::Loaded(year, month, result)),
    );
    app.history.fetch.start(task)
}

fn change_month(app: &mut crate::app::App, year: i32, month: u32)
-> iced::Task<crate::app::Message>
{
    if !set_month(&mut app.history, year, month)
    {
        return iced::Task::none();
    }
    fetch_calendar(app)
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            if app.history.fetch.pending()
            {
                iced::Task::none()
            }
            else
            {
                fetch_calendar(app)
            }
        },
        Message::Prev =>
        {
            let (year, month) =
                crate::platform::shift_month(app.history.year, app.history.month, -1);
            change_month(app, year, month)
        },
        Message::Next =>
        {
            let (year, month) =
                crate::platform::shift_month(app.history.year, app.history.month, 1);
            change_month(app, year, month)
        },
        Message::ThisMonth =>
        {
            let (year, month) = crate::platform::current_month();
            change_month(app, year, month)
        },
        Message::Year(year) =>
        {
            let month = app.history.month;
            change_month(app, year, month)
        },
        Message::Month(month) =>
        {
            let year = app.history.year;
            change_month(app, year, month)
        },
        Message::Browse(change) =>
        {
            app.history.browse.apply(app.lang, change);
            iced::Task::none()
        },
        Message::ToggleDays =>
        {
            app.history.days_expanded = !app.history.days_expanded;
            iced::Task::none()
        },
        Message::Loaded(year, month, _)
            if (year, month) != (app.history.year, app.history.month) =>
        {
            iced::Task::none()
        },
        Message::Loaded(_, _, result) => match result
        {
            Ok(calendar) =>
            {
                app.history.fetch.finish();
                app.history.error = None;
                app.history.calendar = Some(calendar);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.history.fetch.finish();
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.history.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

const COLLAPSED_DAYS: usize = 3;

fn visible_days<'a>(
    days: &'a [String],
    wide: bool,
    expanded: bool,
) -> impl Iterator<Item = &'a String> + 'a
{
    let shown = if wide || expanded
    {
        days.len()
    }
    else
    {
        COLLAPSED_DAYS.min(days.len())
    };
    days.iter().rev().take(shown)
}

fn can_toggle_days(count: usize, wide: bool) -> bool
{
    !wide && count > COLLAPSED_DAYS
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::history::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);

    let current_year = app.history.year;
    if app
        .history
        .calendar
        .as_ref()
        .is_some_and(|calendar| calendar.training_years.is_empty())
    {
        return crate::ui::welcome(
            app,
            text.empty,
            "",
            crate::ui::primary_button(
                crate::copy::settings::text(app.lang).workout,
                crate::app::Message::Tab(crate::app::Tab::Today),
            ),
        );
    }
    let (today_year, today_month) = crate::platform::current_month();
    let header = crate::ui::calendar::header(
        app.lang,
        current_year,
        app.history.month,
        crate::app::Message::History(Message::Prev),
        crate::app::Message::History(Message::Next),
    );
    let header: crate::ui::El<'_> = if (current_year, app.history.month)
        == (today_year, today_month)
    {
        header
    }
    else
    {
        iced::widget::row![
            iced::widget::container(header).width(iced::Length::Fill),
            crate::ui::ghost_button(
                text.current_month,
                crate::app::Message::History(Message::ThisMonth),
            ),
        ]
        .spacing(4)
        .align_y(iced::Alignment::Center)
        .into()
    };
    let mut month = iced::widget::column![header].spacing(8);
    if let Some(calendar) = &app.history.calendar
    {
        month = month.push(crate::ui::calendar::month(
            app.lang,
            current_year,
            app.history.month,
            |date| {
                calendar
                    .train_days
                    .contains(&date)
                    .then_some(crate::app::Message::OpenDay(date))
            },
        ));
    }
    content = content.push(crate::ui::card(
        month
            .push(crate::ui::horizontal_divider())
            .push(crate::ui::calendar::period(
                app.lang,
                current_year,
                app.history.month,
                app.history
                    .calendar
                    .iter()
                    .flat_map(|cal| cal.training_years.iter().copied()),
                |year| crate::app::Message::History(Message::Year(year)),
                |month| crate::app::Message::History(Message::Month(month)),
            )),
    ));

    if app.history.fetch.pending()
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.history.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::History(Message::Refresh),
            )),
        ));
    }

    if let Some(calendar) = &app.history.calendar
    {
        if calendar.train_days.is_empty()
        {
            content = content.push(
                iced::widget::container(
                    iced::widget::text(text.no_training)
                        .size(12)
                        .color(crate::style::SUBTLE),
                )
                .width(iced::Length::Fill)
                .center_x(iced::Length::Fill),
            );
        }
        else
        {
            content = content.push(
                iced::widget::row![
                    crate::ui::section_title(text.training_days),
                    crate::ui::badge(calendar.train_days.len(), crate::style::PRIMARY_LIGHT),
                ]
                .spacing(10)
                .align_y(iced::Alignment::Center),
            );
            let wide = app.is_wide();
            let expanded = app.history.days_expanded;
            let mut list = iced::widget::column![].spacing(8);
            for date in visible_days(&calendar.train_days, wide, expanded)
            {
                list = list.push(
                    iced::widget::button(
                        iced::widget::row![
                            crate::icon::Icon::Calendar.draw(17, crate::style::SUCCESS),
                            iced::widget::text(date.as_str())
                                .size(15)
                                .font(crate::style::medium())
                                .color(crate::style::TEXT)
                                .width(iced::Length::Fill),
                            crate::icon::Icon::Next.draw(17, crate::style::SUBTLE),
                        ]
                        .spacing(10)
                        .align_y(iced::Alignment::Center),
                    )
                    .width(iced::Length::Fill)
                    .padding([13, 14])
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenDay(date.clone())),
                );
            }
            content = content.push(list);
            if can_toggle_days(calendar.train_days.len(), wide)
            {
                content = content.push(crate::ui::wide_secondary_button(
                    if expanded
                    {
                        text.collapse_days
                    }
                    else
                    {
                        text.expand_days
                    },
                    crate::app::Message::History(Message::ToggleDays),
                ));
            }
        }
    }

    let calendar = content;
    let mut content = iced::widget::column![].spacing(14);
    let library_text = crate::copy::library::text(app.lang);
    content = content.push(crate::ui::section_title(text.by_exercise));
    content = content.push(
        iced::widget::column![
            crate::ui::exercises::filter(
                app.lang,
                &app.library.items,
                app.history.browse.part.as_deref(),
                |value| {
                    crate::app::Message::History(Message::Browse(
                        crate::ui::exercises::Change::Part(value),
                    ))
                },
            ),
            crate::ui::exercises::search(app.lang, &app.history.browse.query, |query| {
                crate::app::Message::History(Message::Browse(crate::ui::exercises::Change::Query(
                    query,
                )))
            }),
        ]
        .spacing(8),
    );
    if app.library.fetch.pending()
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.library.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Library(crate::pages::library::Message::Refresh),
            )),
        ));
    }
    if app.library.items.is_empty()
    {
        if !app.library.fetch.pending() && app.library.error.is_none()
        {
            content = content.push(crate::ui::muted(text.no_exercises));
        }
    }
    else
    {
        let (list, any, has_more) = crate::ui::exercises::page(
            app.history.browse.matches(&app.library.items),
            app.history.browse.visible,
            iced::widget::column![].spacing(8),
            |list, exercise| {
                list.push(
                    iced::widget::button(
                        iced::widget::row![
                            iced::widget::column![
                                iced::widget::text(exercise.name.as_str())
                                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                                    .size(16)
                                    .font(crate::style::bold())
                                    .color(crate::style::TEXT),
                                iced::widget::text(crate::i18n::part_label(
                                    app.lang,
                                    &exercise.body_part
                                ))
                                .size(13)
                                .color(crate::style::SUBTLE),
                            ]
                            .spacing(3)
                            .width(iced::Length::Fill),
                            iced::widget::column![
                                iced::widget::text(
                                    exercise
                                        .last_record_date
                                        .as_deref()
                                        .unwrap_or(common.not_set)
                                )
                                .size(13)
                                .color(crate::style::MUTED),
                                crate::icon::Icon::Next.draw(17, crate::style::SUBTLE),
                            ]
                            .spacing(2)
                            .align_x(iced::Alignment::End),
                        ]
                        .align_y(iced::Alignment::Center),
                    )
                    .width(iced::Length::Fill)
                    .padding([13, 14])
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenStats(
                        exercise.id,
                        exercise.name.clone(),
                    )),
                )
            },
        );
        if any
        {
            content = content.push(list);
        }
        else if !has_more && !app.library.fetch.pending() && app.library.error.is_none()
        {
            content = content.push(crate::ui::muted(library_text.no_matches));
        }
        if has_more
        {
            content = content.push(crate::ui::wide_secondary_button(
                library_text.show_more,
                crate::app::Message::History(Message::Browse(crate::ui::exercises::Change::More)),
            ));
        }
    }

    crate::ui::split(app, calendar, content)
}

#[cfg(test)]
mod tests
{
    fn sample_days() -> Vec<String>
    {
        (1..=5).map(|day| format!("2026-10-{day:02}")).collect()
    }

    #[test]
    fn narrow_days_default_to_latest_three()
    {
        let days = sample_days();
        assert!(
            super::visible_days(&days, false, false)
                .map(String::as_str)
                .eq(["2026-10-05", "2026-10-04", "2026-10-03",])
        );
        assert!(super::can_toggle_days(days.len(), false));
        assert_eq!(super::visible_days(&days, false, true).count(), 5);
    }

    #[test]
    fn wide_days_show_all()
    {
        let days = sample_days();
        assert_eq!(super::visible_days(&days, true, false).count(), 5);
        assert!(!super::can_toggle_days(days.len(), true));
        assert!(!super::can_toggle_days(super::COLLAPSED_DAYS, false));
        assert!(super::can_toggle_days(super::COLLAPSED_DAYS + 1, false));
    }

    #[test]
    fn month_change_resets_expansion_and_skips_same_period()
    {
        let (_task, handle) = iced::Task::done(()).abortable();
        let mut state = super::State {
            year: 2026,
            month: 10,
            calendar: Some(crate::model::Calendar {
                train_days: Vec::new(),
                training_years: vec![2026],
            }),
            fetch: crate::pages::Fetch(Some(handle.clone().abort_on_drop())),
            error: None,
            browse: crate::ui::exercises::Browse::default(),
            days_expanded: true,
        };
        assert!(!super::set_month(&mut state, 2026, 10));
        assert!(!handle.is_aborted());
        assert!(state.days_expanded);
        assert!(state.calendar.is_some());
        assert!(super::set_month(&mut state, 2026, 9));
        assert!(handle.is_aborted());
        assert_eq!((state.year, state.month), (2026, 9));
        assert!(!state.days_expanded);
        assert!(state.calendar.is_none());
    }
}
