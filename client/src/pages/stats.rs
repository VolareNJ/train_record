#[derive(Debug, Clone, Default)]
pub struct State
{
    pub exercise_id: i64,
    pub back: Option<crate::app::Nav>,
    pub name: String,
    pub data: Option<crate::model::ExerciseStats>,
    selected: Option<usize>,
    hidden: [bool; 3],
    pub loading: bool,
    pub error: Option<String>,
}

pub fn load(app: &mut crate::app::App, exercise_id: i64) -> iced::Task<crate::app::Message>
{
    app.stats = State {
        exercise_id,
        ..Default::default()
    };
    update(app, Message::Refresh)
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(
        i64,
        Result<crate::model::ExerciseStats, crate::api::ApiError>,
    ),
    Select(usize),
    Toggle(usize),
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
            iced::Task::perform(async move { api.exercise_stats(id).await }, move |result| {
                crate::app::Message::Stats(Message::Loaded(id, result))
            })
        },
        Message::Select(index) =>
        {
            app.stats.selected = Some(index);
            iced::Task::none()
        },
        Message::Toggle(series) =>
        {
            app.stats.hidden[series] ^= true;
            iced::Task::none()
        },
        Message::Loaded(id, _) if id != app.stats.exercise_id => iced::Task::none(),
        Message::Loaded(_, result) => match result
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

pub fn detail(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::library::text(app.lang);
    let common = crate::copy::common(app.lang);
    let back = crate::app::Nav::Home(crate::app::Tab::Library);
    let Some(data) = &app.stats.data
    else
    {
        let body = if let Some(error) = &app.stats.error
        {
            crate::ui::error_card(
                app.lang,
                error,
                Some(crate::ui::secondary_button(
                    common.retry,
                    crate::app::Message::Stats(Message::Refresh),
                )),
            )
        }
        else
        {
            crate::ui::loading(common.loading)
        };
        return crate::ui::detail_page(app, text.detail, back, body);
    };
    let id = app.stats.exercise_id;
    let ex = &data.exercise;
    let specs = iced::widget::column![
        crate::ui::navigation::title(&ex.name, 23),
        crate::ui::action_row([
            crate::ui::wide_secondary_button(
                common.edit,
                crate::app::Message::Library(super::library::Message::Edit(id))
            ),
            crate::ui::wide_secondary_button(
                text.stats,
                crate::app::Message::OpenStats(id, ex.name.clone())
            ),
        ]),
        crate::ui::card(
            iced::widget::column![
                crate::ui::stat_line(
                    text.body_part,
                    crate::i18n::part_label(app.lang, &ex.body_part)
                ),
                crate::ui::stat_line(
                    text.default_mode,
                    crate::i18n::mode_label(app.lang, &ex.default_mode)
                ),
                crate::ui::stat_line(text.default_unit, ex.default_unit.as_str()),
                crate::ui::stat_line(text.bar_weight, ex.bar_weight),
                crate::ui::stat_line(
                    text.defaults,
                    common.sets_reps(Some(ex.default_sets), Some(ex.default_reps))
                ),
            ]
            .spacing(10)
        ),
        crate::ui::flat_card(
            iced::widget::column![
                crate::ui::section_title(text.key_points),
                crate::ui::muted(
                    if ex.key_points.is_empty()
                    {
                        common.not_set
                    }
                    else
                    {
                        &ex.key_points
                    }
                ),
            ]
            .spacing(8)
        ),
    ]
    .spacing(14);
    let trend = inline_chart(app)
        .unwrap_or_else(|| crate::ui::muted(crate::copy::stats::text(app.lang).no_recent));
    crate::ui::detail_page(app, text.detail, back, crate::ui::split(app, specs, trend))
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

    if data.records.is_empty()
    {
        content = content.push(crate::ui::empty_card(text.no_records, "", None));
        return crate::ui::detail_page(app, text.trend, back, content.into());
    }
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

    content = content.push(inline_chart(app).unwrap_or_else(|| crate::ui::muted(text.no_recent)));
    let summary = content;
    let mut content = iced::widget::column![crate::ui::section_title(text.recent)].spacing(14);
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
                    crate::copy::stats::rm_label(1, record.one_rm),
                    crate::style::PRIMARY_LIGHT
                ),
                crate::ui::badge(
                    crate::copy::stats::rm_label(2, record.two_rm),
                    crate::style::WARN
                ),
                crate::ui::badge(
                    crate::copy::stats::rm_label(3, record.three_rm),
                    crate::style::SUCCESS
                ),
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

pub fn inline_chart(app: &crate::app::App) -> Option<crate::ui::El<'_>>
{
    let text = crate::copy::stats::text(app.lang);
    let records = &app.stats.data.as_ref()?.records;
    let records = &records[records.partition_point(|row| !row.recent)..];
    let [first, .., last] = records
    else
    {
        return None;
    };
    let selected = app
        .stats
        .selected
        .unwrap_or(records.len() - 1)
        .min(records.len() - 1);
    let sample = &records[selected];
    let labels = [text.weight_line, text.one_rm_line, text.two_rm_line];
    let values = [sample.weight, sample.one_rm, sample.two_rm];
    let legend = crate::ui::action_row(std::array::from_fn::<_, 3, _>(|i| {
        let hidden = app.stats.hidden[i];
        let color = if hidden
        {
            crate::style::SUBTLE
        }
        else
        {
            COLORS[i]
        };
        iced::widget::button(
            iced::widget::column![
                iced::widget::text(labels[i]).size(12).color(color),
                iced::widget::text(
                    if hidden
                    {
                        "—".into()
                    }
                    else
                    {
                        format!("{:.1}", values[i])
                    }
                )
                .size(16)
                .font(crate::style::bold())
                .color(color),
            ]
            .spacing(3),
        )
        .width(iced::Length::Fill)
        .padding([6, 5])
        .style(crate::style::ghost_button)
        .on_press(crate::app::Message::Stats(Message::Toggle(i)))
        .into()
    }));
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
    let graph = iced::widget::canvas::Canvas::new(TrendChart {
        records,
        low,
        high,
        selected,
        hidden: app.stats.hidden,
    })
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
    Some(crate::ui::card(
        iced::widget::column![
            crate::ui::section_header_with_action(text.trend, crate::ui::muted(text.chart_hint)),
            crate::ui::muted(sample.date.as_str()),
            legend,
            iced::widget::row![axis, graph].spacing(8),
            dates,
        ]
        .spacing(8),
    ))
}

const COLORS: [iced::Color; 3] = [
    crate::style::WEIGHT,
    crate::style::PRIMARY_LIGHT,
    crate::style::WARN,
];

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
    selected: usize,
    hidden: [bool; 3],
}

impl iced::widget::canvas::Program<crate::app::Message> for TrendChart<'_>
{
    type State = bool;

    fn update(
        &self,
        focused: &mut Self::State,
        event: &iced::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::canvas::Action<crate::app::Message>>
    {
        let last = self.records.len() - 1;
        let index = match event
        {
            iced::Event::Mouse(
                iced::mouse::Event::CursorMoved { .. }
                | iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left),
            ) =>
            {
                if matches!(
                    event,
                    iced::Event::Mouse(iced::mouse::Event::ButtonPressed(_))
                )
                {
                    *focused = cursor.is_over(bounds);
                }
                point_index(cursor.position_in(bounds)?.x, bounds.width, last)
            },
            iced::Event::Touch(
                iced::touch::Event::FingerPressed { position, .. }
                | iced::touch::Event::FingerMoved { position, .. },
            ) if bounds.contains(*position) =>
            {
                point_index(position.x - bounds.x, bounds.width, last)
            },
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(key),
                ..
            }) if *focused => match key
            {
                iced::keyboard::key::Named::ArrowLeft => self.selected.saturating_sub(1),
                iced::keyboard::key::Named::ArrowRight => (self.selected + 1).min(last),
                _ => return None,
            },
            _ => return None,
        };
        (index != self.selected).then(|| {
            iced::widget::canvas::Action::publish(crate::app::Message::Stats(Message::Select(
                index,
            )))
        })
    }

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
            let fraction = index as f32 / (self.records.len() - 1) as f32;
            let x = pad + width * fraction;
            if index == self.selected
            {
                frame.stroke(
                    &iced::widget::canvas::Path::line(
                        iced::Point::new(x, pad),
                        iced::Point::new(x, pad + height),
                    ),
                    iced::widget::canvas::Stroke::default().with_color(crate::style::SUBTLE),
                );
            }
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
                if self.records.len() <= 24 || index == self.selected
                {
                    let size = if series == 0 { 4.5 } else { 3.0 };
                    markers[series].circle(
                        point,
                        if index == self.selected
                        {
                            size + 1.5
                        }
                        else
                        {
                            size
                        },
                    );
                }
            }
        }
        for (series, ((line, dots), color)) in
            lines.into_iter().zip(markers).zip(COLORS).enumerate()
        {
            if self.hidden[series]
            {
                continue;
            }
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

fn point_index(x: f32, width: f32, last: usize) -> usize
{
    (((x - 8.0) / (width - 16.0).max(1.0)).clamp(0.0, 1.0) * last as f32).round() as usize
}

#[cfg(test)]
mod tests
{
    #[test]
    fn chart_selects_by_position_even_for_same_day_samples()
    {
        assert_eq!(super::point_index(0.0, 116.0, 4), 0);
        assert_eq!(super::point_index(34.0, 116.0, 4), 1);
        assert_eq!(super::point_index(58.0, 116.0, 4), 2);
        assert_eq!(super::point_index(116.0, 116.0, 4), 4);
    }

    #[test]
    fn scale_covers_flat_and_varying_series()
    {
        assert_eq!(super::scale([0.0].into_iter()), (0.0, 10.0));
        assert_eq!(super::scale([85.0, 85.0].into_iter()), (80.0, 90.0));
        assert_eq!(super::scale([107.7, 72.5, 85.0].into_iter()), (65.0, 115.0));
    }
}
