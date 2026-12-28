const PAGE_SIZE: usize = 12;

#[derive(Default)]
pub struct State
{
    exercise_id: i64,
    pub back: Option<crate::app::Nav>,
    pub name: String,
    data: Option<crate::model::ExerciseStats>,
    selected: Option<usize>,
    hidden: [bool; 3],
    scale: (f64, f64),
    series: iced::widget::canvas::Cache,
    visible: usize,
    pub fetch: super::Fetch,
    pub stale: bool,
    error: Option<String>,
}

impl State
{
    pub fn reusable(&self, id: i64) -> bool
    {
        self.exercise_id == id && !self.stale && (self.data.is_some() || self.fetch.pending())
    }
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
    Earlier,
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.stats.error = None;
            let api = app.api.clone();
            let id = app.stats.exercise_id;
            let task =
                iced::Task::perform(async move { api.exercise_stats(id).await }, move |result| {
                    crate::app::Message::Stats(Message::Loaded(id, result))
                });
            app.stats.fetch.start(task)
        },
        Message::Select(index) =>
        {
            app.stats.selected = Some(index);
            iced::Task::none()
        },
        Message::Toggle(series) =>
        {
            app.stats.hidden[series] ^= true;
            app.stats.series.clear();
            iced::Task::none()
        },
        Message::Earlier =>
        {
            app.stats.visible += PAGE_SIZE;
            iced::Task::none()
        },
        Message::Loaded(id, _) if id != app.stats.exercise_id => iced::Task::none(),
        Message::Loaded(_, result) => match result
        {
            Ok(data) =>
            {
                app.stats.fetch.finish();
                app.stats.error = None;
                app.stats.visible = PAGE_SIZE;
                app.stats.selected = None;
                app.stats.series.clear();
                app.stats.scale = scale(recent(&data.records).iter().flat_map(values));
                app.stats.data = Some(data);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.stats.fetch.finish();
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
            ]
            .extend(
                (ex.default_mode == "bar")
                    .then(|| crate::ui::stat_line(text.bar_weight, ex.bar_weight))
            )
            .push(crate::ui::stat_line(
                text.defaults,
                common.sets_reps(Some(ex.default_sets), Some(ex.default_reps))
            ),)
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
    if app.stats.fetch.pending()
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
    for record in data.records.iter().rev().take(app.stats.visible)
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
    if app.stats.visible < data.records.len()
    {
        content = content.push(crate::ui::wide_secondary_button(
            text.earlier,
            crate::app::Message::Stats(Message::Earlier),
        ));
    }

    crate::ui::detail_page(
        app,
        text.trend,
        back,
        crate::ui::split(app, summary, content),
    )
}

fn recent(records: &[crate::model::ExerciseRecord]) -> &[crate::model::ExerciseRecord]
{
    &records[records.partition_point(|row| !row.recent)..]
}

fn values(record: &crate::model::ExerciseRecord) -> [f64; 3]
{
    [record.weight, record.one_rm, record.two_rm]
}

fn step<'a>(icon: crate::icon::Icon, index: Option<usize>) -> crate::ui::El<'a>
{
    let color = if index.is_some()
    {
        crate::style::TEXT
    }
    else
    {
        crate::style::BORDER
    };
    iced::widget::button(iced::widget::container(icon.draw(18, color)).center(42))
        .style(crate::style::ghost_button)
        .padding(0)
        .on_press_maybe(index.map(|i| crate::app::Message::Stats(Message::Select(i))))
        .into()
}

pub fn inline_chart(app: &crate::app::App) -> Option<crate::ui::El<'_>>
{
    let text = crate::copy::stats::text(app.lang);
    let records = recent(&app.stats.data.as_ref()?.records);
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
    let readout = iced::widget::row![
        step(crate::icon::Icon::Back, selected.checked_sub(1)),
        crate::ui::centered(
            iced::widget::row![
                iced::widget::text(sample.date.as_str())
                    .size(15)
                    .font(crate::style::bold()),
                iced::widget::text(selected + 1)
                    .size(13)
                    .color(crate::style::MUTED),
                iced::widget::text("/").size(13).color(crate::style::SUBTLE),
                iced::widget::text(records.len())
                    .size(13)
                    .color(crate::style::MUTED),
            ]
            .spacing(5)
            .align_y(iced::Alignment::Center)
        ),
        step(
            crate::icon::Icon::Go,
            (selected + 1 < records.len()).then_some(selected + 1)
        ),
    ]
    .align_y(iced::Alignment::Center);
    let values = values(sample);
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
        iced::widget::button(crate::ui::centered(
            iced::widget::column![
                iced::widget::text(labels[i]).size(13).color(color),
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
                .size(18)
                .font(crate::style::bold())
                .color(color),
            ]
            .align_x(iced::Alignment::Center)
            .spacing(2),
        ))
        .width(iced::Length::Fill)
        .padding([6, 5])
        .style(crate::style::series_button(color, hidden))
        .on_press(crate::app::Message::Stats(Message::Toggle(i)))
        .into()
    }));
    let (low, high) = app.stats.scale;
    let height = if app.is_wide() { 206 } else { 164 };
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
    .height(height)
    .align_x(iced::Alignment::End);
    let graph = iced::widget::canvas::Canvas::new(TrendChart {
        records,
        low,
        high,
        selected,
        hidden: app.stats.hidden,
        cache: &app.stats.series,
        reduce: app.reduce_motion,
        keyboard: matches!(
            app.route,
            crate::app::Nav::ExerciseDetail | crate::app::Nav::ExerciseStats
        ),
    })
    .width(iced::Length::Fill)
    .height(height);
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
            readout,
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

fn scale(mut values: impl Iterator<Item = f64>) -> (f64, f64)
{
    let Some(first) = values.next()
    else
    {
        return (0.0, 10.0);
    };
    let (min, max) = values.fold((first, first), |(low, high), value| {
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
    cache: &'a iced::widget::canvas::Cache,
    reduce: bool,
    keyboard: bool,
}

impl iced::widget::canvas::Program<crate::app::Message> for TrendChart<'_>
{
    type State = crate::ui::motion::Entrance;

    fn update(
        &self,
        state: &mut Self::State,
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
            ) => point_index(cursor.position_in(bounds)?.x, bounds.width, last),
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
            }) if self.keyboard => match key
            {
                iced::keyboard::key::Named::ArrowLeft => self.selected.saturating_sub(1),
                iced::keyboard::key::Named::ArrowRight => (self.selected + 1).min(last),
                iced::keyboard::key::Named::Home => 0,
                iced::keyboard::key::Named::End => last,
                _ => return None,
            },
            _ => return state.update(event, self.reduce, 520),
        };
        state.progress = 1.0;
        (index != self.selected).then(|| {
            iced::widget::canvas::Action::publish(crate::app::Message::Stats(Message::Select(
                index,
            )))
        })
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry>
    {
        let pad = 8.0;
        let width = (bounds.width - pad * 2.0).max(1.0);
        let height = (bounds.height - pad * 2.0).max(1.0);
        let point = |index: usize, value: f64| {
            let fraction = index as f32 / (self.records.len() - 1) as f32;
            let ratio = (value - self.low) / (self.high - self.low);
            iced::Point::new(pad + width * fraction, pad + height * (1.0 - ratio as f32))
        };
        let lines = self.cache.draw(renderer, bounds.size(), |frame| {
            self.draw_series(frame, point, pad, width, height);
        });
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let progress = state.eased();
        if progress < 1.0
        {
            let left = bounds.width * progress;
            frame.fill_rectangle(
                iced::Point::new(left, 0.0),
                iced::Size::new(bounds.width - left, bounds.height),
                crate::style::SURFACE.scale_alpha(0.8 * (1.0 - progress)),
            );
        }
        frame.stroke(
            &iced::widget::canvas::Path::line(
                point(self.selected, self.low),
                point(self.selected, self.high),
            ),
            iced::widget::canvas::Stroke::default().with_color(crate::style::SUBTLE),
        );
        for (series, value) in values(&self.records[self.selected]).into_iter().enumerate()
        {
            if self.hidden[series]
            {
                continue;
            }
            let center = point(self.selected, value);
            let radius = if series == 0 { 6.0 } else { 4.0 };
            let color = COLORS[series];
            frame.fill(
                &iced::widget::canvas::Path::circle(center, radius + 2.0),
                color.scale_alpha(0.22),
            );
            frame.fill(&iced::widget::canvas::Path::circle(center, radius), color);
            frame.fill(
                &iced::widget::canvas::Path::circle(center, 1.9),
                crate::style::BG,
            );
        }
        vec![lines, frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction
    {
        if cursor.is_over(bounds)
        {
            iced::mouse::Interaction::Crosshair
        }
        else
        {
            iced::mouse::Interaction::default()
        }
    }
}

impl TrendChart<'_>
{
    fn draw_series(
        &self,
        frame: &mut iced::widget::canvas::Frame,
        point: impl Fn(usize, f64) -> iced::Point,
        pad: f32,
        width: f32,
        height: f32,
    )
    {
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
        for (series, color) in COLORS.into_iter().enumerate()
        {
            if self.hidden[series]
            {
                continue;
            }
            let mut line = iced::widget::canvas::path::Builder::new();
            let mut dots = iced::widget::canvas::path::Builder::new();
            let sparse = width / (self.records.len() - 1) as f32 >= 11.0;
            let mut fill = (series == 0).then(iced::widget::canvas::path::Builder::new);
            if let Some(area) = &mut fill
            {
                area.move_to(point(0, self.low));
            }
            for (index, record) in self.records.iter().enumerate()
            {
                let position = point(index, values(record)[series]);
                if index == 0
                {
                    line.move_to(position);
                }
                else
                {
                    line.line_to(position);
                }
                if sparse
                {
                    dots.circle(position, if series == 0 { 3.6 } else { 2.5 });
                }
                if let Some(area) = &mut fill
                {
                    area.line_to(position);
                }
            }
            if let Some(mut area) = fill
            {
                area.line_to(point(self.records.len() - 1, self.low));
                area.close();
                frame.fill(&area.build(), color.scale_alpha(0.065));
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
            if sparse
            {
                frame.fill(&dots.build(), color);
            }
        }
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
    fn pending_trend_is_shared_only_until_changed_or_closed()
    {
        let (_task, handle) = iced::Task::done(()).abortable();
        let mut state = super::State {
            exercise_id: 8,
            fetch: crate::pages::Fetch(Some(handle.clone().abort_on_drop())),
            ..Default::default()
        };
        assert!(state.reusable(8));
        assert!(!state.reusable(9));
        state.stale = true;
        assert!(!state.reusable(8));
        drop(state);
        assert!(handle.is_aborted());
    }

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
        assert_eq!(super::scale(std::iter::empty()), (0.0, 10.0));
        assert_eq!(super::scale([0.0].into_iter()), (0.0, 10.0));
        assert_eq!(super::scale([85.0, 85.0].into_iter()), (80.0, 90.0));
        assert_eq!(super::scale([107.7, 72.5, 85.0].into_iter()), (65.0, 115.0));
    }
}
