pub fn stage(page: super::El<'_>) -> super::El<'_>
{
    let field = iced::widget::canvas::Canvas::new(Tracks)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill);
    iced::widget::container(iced::widget::stack![field, page])
        .style(crate::style::app_background)
        .into()
}

struct Tracks;

impl iced::widget::canvas::Program<crate::app::Message> for Tracks
{
    type State = iced::widget::canvas::Cache;

    fn draw(
        &self,
        cache: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry>
    {
        vec![cache.draw(renderer, bounds.size(), |frame| {
            let width = bounds.width;
            let height = bounds.height;
            let span = width.clamp(380.0, 1200.0);
            let stroke = iced::widget::canvas::Stroke::default().with_width(1.0);
            for i in 0..16
            {
                let offset = i as f32;
                let gap = offset * (6.0 + offset * 0.7);
                let track = iced::widget::canvas::Path::new(|path| {
                    path.move_to(iced::Point::new(width - span * 0.48 + gap, 0.0));
                    path.bezier_curve_to(
                        iced::Point::new(width - span * 0.12 + gap, height * 0.24),
                        iced::Point::new(width - span * 0.26 + gap, height * 0.43),
                        iced::Point::new(width + gap, height * 0.53),
                    );
                    path.move_to(iced::Point::new(-gap, height * 0.38));
                    path.bezier_curve_to(
                        iced::Point::new(span * 0.29 - gap, height * 0.53),
                        iced::Point::new(span * 0.10 - gap, height * 0.76),
                        iced::Point::new(span * 0.47 - gap, height),
                    );
                });
                let alpha = if i == 3 { 0.11 } else { 0.052 - offset * 0.003 };
                frame.stroke(
                    &track,
                    stroke.with_color(crate::style::SUCCESS.scale_alpha(alpha)),
                );
            }
            let grid = iced::widget::canvas::Path::new(|path| {
                for row in 0..13
                {
                    for col in 0..(14 - row)
                    {
                        let x = 12.0 + 13.0 * col as f32;
                        let y = 90.0 + 13.0 * row as f32;
                        path.circle(iced::Point::new(x, y), 0.9);
                        path.circle(iced::Point::new(width - x, height - y), 0.9);
                    }
                }
            });
            frame.fill(&grid, crate::style::PRIMARY.scale_alpha(0.1));
        })]
    }
}

pub fn equipment<'a>(height: f32, reduce: bool) -> super::El<'a>
{
    iced::widget::stack![crate::icon::dumbbell(height),]
        .push_under(
            iced::widget::canvas::Canvas::new(Sparks { reduce })
                .width(iced::Length::Fill)
                .height(iced::Length::Fill),
        )
        .into()
}

struct Sparks
{
    reduce: bool,
}

impl iced::widget::canvas::Program<crate::app::Message> for Sparks
{
    type State = super::motion::Entrance;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        _bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::canvas::Action<crate::app::Message>>
    {
        state.update(event, self.reduce, 1250)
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
        let t = state.progress;
        if t >= 1.0
        {
            return Vec::new();
        }
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let size = bounds.height.min(bounds.width * 0.7);
        let center = frame.center();
        let opacity = (t * 6.0).min(1.0) * (1.0 - t);
        for i in 0..32
        {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = (i * 13 % 31) as f32 / 31.0;
            let y = (i * 7 % 23) as f32 / 23.0;
            let distance = (0.16 + x * 0.44) * state.eased();
            let point = iced::Point::new(
                center.x + side * size * (0.28 + distance),
                center.y + size * ((y - 0.5) * 0.9 - side * distance * 0.33),
            );
            let trail = iced::Vector::new(-side, side * 0.56) * size * (1.0 - t) * 0.052;
            frame.stroke(
                &iced::widget::canvas::Path::line(point, point + trail),
                iced::widget::canvas::Stroke::default()
                    .with_line_cap(iced::widget::canvas::LineCap::Round)
                    .with_width(1.0 + x * 1.8)
                    .with_color(crate::style::PRIMARY_LIGHT.scale_alpha(opacity)),
            );
        }
        vec![frame.into_geometry()]
    }
}
