#[derive(Debug, Clone, Default)]
pub struct State
{
    pub exercise_id: i64,
    pub back: Option<crate::app::Nav>,
    pub name: String,
    pub data: Option<crate::model::ExerciseStats>,
    pub loading: bool,
    pub error: Option<String>,
}

impl State
{
    pub fn new(exercise_id: i64, name: String, back: crate::app::Nav) -> Self
    {
        Self {
            exercise_id,
            back: Some(back),
            name,
            data: None,
            loading: false,
            error: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(Result<crate::model::ExerciseStats, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.stats.loading = true;
            app.stats.error = None;
            let api = app.api.clone();
            let id = app.stats.exercise_id;
            iced::Task::perform(async move { api.exercise_stats(id).await }, |result| {
                crate::app::Message::Stats(Message::Loaded(result))
            })
        },
        Message::Loaded(result) => match result
        {
            Ok(data) =>
            {
                app.stats.loading = false;
                app.stats.error = None;
                app.stats.data = Some(data);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.stats.loading = false;
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.stats.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::stats::text(app.lang);
    let common = crate::copy::common(app.lang);
    let mut content = iced::widget::column![].spacing(14);
    let back = app.stats.back.unwrap_or(crate::app::Nav::Home(app.tab));
    let title = app
        .stats
        .data
        .as_ref()
        .map(|data| data.exercise.name.as_str())
        .unwrap_or(app.stats.name.as_str());
    content = content.push(
        iced::widget::text(title)
            .size(24)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .font(crate::style::bold())
            .color(crate::style::TEXT),
    );
    if app.stats.loading
    {
        content = content.push(crate::ui::loading(common.loading));
    }
    if let Some(error) = &app.stats.error
    {
        content = content.push(crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Stats(Message::Refresh),
            )),
        ));
    }
    let Some(data) = &app.stats.data
    else
    {
        return crate::ui::detail_page(app, text.trend, back, content.into());
    };

    let metric = |label: &'static str, value: f64, color: iced::Color| {
        iced::widget::column![
            crate::ui::muted(label),
            iced::widget::row![
                iced::widget::text(format!("{value:.1}"))
                    .size(
                        if app.window_size.width < 360.0
                        {
                            17
                        }
                        else
                        {
                            21
                        }
                    )
                    .font(crate::style::bold())
                    .color(color),
                iced::widget::text(common.kg)
                    .size(12)
                    .color(crate::style::MUTED),
            ]
            .align_y(iced::Alignment::Center)
            .spacing(3),
        ]
        .width(iced::Length::Fill)
        .spacing(4)
    };
    let metrics = iced::widget::row![
        metric(text.best, data.best_1rm, crate::style::PRIMARY_LIGHT),
        metric(text.best_2rm, data.best_2rm, crate::style::WARN),
        metric(text.best_3rm, data.best_3rm, crate::style::SUCCESS),
    ]
    .spacing(6);
    let exercise = &data.exercise;
    let mode = crate::i18n::mode_label(app.lang, &exercise.default_mode);
    let mode = if exercise.default_mode == "bar"
    {
        format!("{mode} {}kg", exercise.bar_weight)
    }
    else
    {
        mode
    };
    content = content.push(crate::ui::card(
        iced::widget::column![
            metrics,
            crate::ui::horizontal_divider(),
            iced::widget::row![
                crate::ui::badge(
                    crate::i18n::part_label(app.lang, &data.exercise.body_part),
                    crate::style::PRIMARY_LIGHT,
                ),
                crate::ui::badge(
                    format!("{} {}", data.records.len(), text.record_count),
                    crate::style::MUTED,
                ),
                crate::ui::badge(
                    common.sets_reps(Some(exercise.default_sets), Some(exercise.default_reps)),
                    crate::style::MUTED
                ),
            ]
            .spacing(6)
            .align_y(iced::Alignment::Center),
            crate::ui::stat_line(
                mode,
                format!(
                    "{}: {}",
                    crate::copy::library::text(app.lang).default_unit,
                    exercise.default_unit
                ),
            ),
        ]
        .spacing(10),
    ));

    if data.records.is_empty()
    {
        content = content.push(crate::ui::section_title(text.trend));
        content = content.push(crate::ui::empty_card(text.no_records, "", None));
    }
    else
    {
        content = content.push(crate::ui::section_header_with_action(
            text.trend,
            iced::widget::text(text.chart_hint)
                .size(13)
                .color(crate::style::SUBTLE),
        ));
        content = content.push(crate::ui::card(chart(app.lang, &data.records)));
    }

    let summary = content;
    let mut content = iced::widget::column![].spacing(14);
    if !data.records.is_empty()
    {
        content = content.push(crate::ui::section_title(text.recent));
    }
    for record in data.records.iter().rev()
    {
        let observed = common.observed_label(
            &record.mode,
            record.weight,
            record.bar_weight,
            app.user.as_ref().and_then(|user| user.body_weight),
            &record.unit,
        );
        let card = iced::widget::column![
            iced::widget::row![
                iced::widget::text(record.date.as_str())
                    .size(13)
                    .color(crate::style::MUTED),
                iced::widget::space().width(iced::Length::Fill),
                crate::ui::badge(
                    if record.completed
                    {
                        common.completed
                    }
                    else
                    {
                        common.logged
                    },
                    if record.completed
                    {
                        crate::style::SUCCESS
                    }
                    else
                    {
                        crate::style::WARN
                    },
                ),
            ]
            .align_y(iced::Alignment::Center),
            iced::widget::text(observed)
                .size(15)
                .font(crate::style::bold())
                .color(crate::style::TEXT),
            iced::widget::text(format!(
                "{}  {}",
                common.volume(record.sets, record.reps, record.weight),
                common.rest_time(Some(record.rest))
            ))
            .size(14)
            .color(crate::style::MUTED),
            iced::widget::row![
                crate::ui::badge(
                    format!("1RM {:.1}", record.one_rm),
                    crate::style::PRIMARY_LIGHT
                ),
                crate::ui::badge(format!("2RM {:.1}", record.two_rm), crate::style::WARN),
                crate::ui::badge(format!("3RM {:.1}", record.three_rm), crate::style::SUCCESS),
            ]
            .spacing(6),
        ]
        .extend(crate::ui::notes(
            &common,
            &record.feeling,
            &record.strategy,
            "",
        ))
        .spacing(7);
        content = content.push(crate::ui::flat_card(card));
    }

    crate::ui::detail_page(
        app,
        text.trend,
        back,
        crate::ui::split(app, summary, content),
    )
}

fn legend(label: &'static str, color: iced::Color) -> crate::ui::El<'static>
{
    iced::widget::row![
        iced::widget::container(iced::widget::space())
            .width(16)
            .height(4)
            .style(move |_| iced::widget::container::Style {
                background: Some(iced::Background::Color(color)),
                border: iced::Border {
                    radius: 5.0.into(),
                    ..iced::Border::default()
                },
                ..iced::widget::container::Style::default()
            }),
        iced::widget::text(label)
            .size(13)
            .color(crate::style::MUTED),
    ]
    .spacing(6)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn chart(lang: crate::i18n::Lang, records: &[crate::model::ExerciseRecord])
-> crate::ui::El<'_>
{
    let text = crate::copy::stats::text(lang);
    let today = crate::platform::day_number(&crate::platform::today());
    let start = records.partition_point(|record| {
        crate::platform::day_number(&record.date)
            .zip(today)
            .is_some_and(|(day, now)| now - day > 180)
    });
    let records = &records[start..];
    let (Some(first), Some(last)) = (records.first(), records.last())
    else
    {
        return crate::ui::muted(text.no_recent);
    };
    let (low, high) = scale(
        records
            .iter()
            .flat_map(|item| [item.weight, item.one_rm, item.two_rm]),
    );
    let tick = |value: f64| {
        iced::widget::text(value)
            .size(12)
            .color(crate::style::SUBTLE)
    };
    let axis = iced::widget::column![
        tick(high),
        iced::widget::space().height(iced::Length::Fill),
        tick((low + high) / 2.0),
        iced::widget::space().height(iced::Length::Fill),
        tick(low),
    ]
    .height(168)
    .align_x(iced::Alignment::End);
    let graph = iced::widget::canvas::Canvas::new(TrendChart { records, low, high })
        .width(iced::Length::Fill)
        .height(168);
    let dates = if first.date == last.date
    {
        crate::ui::centered(crate::ui::muted(first.date.as_str()))
    }
    else
    {
        iced::widget::row![
            crate::ui::muted(first.date.as_str()),
            iced::widget::space().width(iced::Length::Fill),
            crate::ui::muted(last.date.as_str()),
        ]
        .into()
    };
    iced::widget::column![
        iced::widget::row![axis, graph].spacing(8),
        dates,
        crate::ui::horizontal_divider(),
        iced::widget::row![
            legend(text.weight_line, crate::style::WEIGHT),
            legend(text.one_rm_line, crate::style::PRIMARY_LIGHT),
            legend(text.two_rm_line, crate::style::WARN),
        ]
        .spacing(14)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(10)
    .into()
}

fn scale(values: impl Iterator<Item = f64>) -> (f64, f64)
{
    let (min, max) = values.fold((f64::INFINITY, 0.0_f64), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    let low = ((min / 5.0).floor() - 1.0).max(0.0) * 5.0;
    let steps = ((max - low) / 10.0).ceil();
    (low, low + steps.max(1.0) * 10.0)
}

struct TrendChart<'a>
{
    records: &'a [crate::model::ExerciseRecord],
    low: f64,
    high: f64,
}

impl iced::widget::canvas::Program<crate::app::Message> for TrendChart<'_>
{
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry>
    {
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let pad = 8.0;
        let width = (bounds.width - pad * 2.0).max(1.0);
        let height = (bounds.height - pad * 2.0).max(1.0);
        let first_day = self
            .records
            .first()
            .and_then(|item| crate::platform::day_number(&item.date));
        let span = self
            .records
            .last()
            .and_then(|item| crate::platform::day_number(&item.date))
            .zip(first_day)
            .map(|(last, first)| last - first)
            .unwrap_or_default();
        for fraction in [0.0_f32, 0.25, 0.5, 0.75, 1.0]
        {
            let y = pad + height * fraction;
            let line = iced::widget::canvas::Path::line(
                iced::Point::new(pad, y),
                iced::Point::new(pad + width, y),
            );
            frame.stroke(
                &line,
                iced::widget::canvas::Stroke::default()
                    .with_color(crate::style::BORDER_SOFT)
                    .with_width(1.0),
            );
        }
        let mut lines =
            std::array::from_fn::<_, 3, _>(|_| iced::widget::canvas::path::Builder::new());
        let mut markers =
            std::array::from_fn::<_, 3, _>(|_| iced::widget::canvas::path::Builder::new());
        for (index, record) in self.records.iter().enumerate()
        {
            let fraction = if span > 0
            {
                crate::platform::day_number(&record.date)
                    .zip(first_day)
                    .map_or(0.0, |(day, first)| (day - first) as f32 / span as f32)
            }
            else if self.records.len() > 1
            {
                index as f32 / (self.records.len() - 1) as f32
            }
            else
            {
                0.5
            };
            let x = pad + width * fraction;
            for (series, value) in [record.weight, record.one_rm, record.two_rm]
                .into_iter()
                .enumerate()
            {
                let ratio = (value - self.low) / (self.high - self.low);
                let point = iced::Point::new(x, pad + height * (1.0 - ratio as f32));
                if index == 0
                {
                    lines[series].move_to(point);
                }
                else
                {
                    lines[series].line_to(point);
                }
                if self.records.len() <= 24 || index == self.records.len() - 1
                {
                    markers[series].circle(point, if series == 0 { 4.5 } else { 3.0 });
                }
            }
        }
        let colors = [
            crate::style::WEIGHT,
            crate::style::PRIMARY_LIGHT,
            crate::style::WARN,
        ];
        for (series, ((line, dots), color)) in
            lines.into_iter().zip(markers).zip(colors).enumerate()
        {
            let mut stroke = iced::widget::canvas::Stroke::default()
                .with_color(color)
                .with_line_join(iced::widget::canvas::LineJoin::Round)
                .with_width(2.5);
            if series == 2
            {
                stroke.line_dash.segments = &[6.0, 6.0];
                stroke.width = 1.75;
            }
            frame.stroke(&line.build(), stroke);
            frame.fill(&dots.build(), color);
        }
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn scale_covers_flat_and_varying_series()
    {
        assert_eq!(super::scale([0.0].into_iter()), (0.0, 10.0));
        assert_eq!(super::scale([85.0, 85.0].into_iter()), (80.0, 90.0));
        assert_eq!(super::scale([107.7, 72.5, 85.0].into_iter()), (65.0, 115.0));
    }
}
