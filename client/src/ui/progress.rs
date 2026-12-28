struct Ring
{
    fraction: f32,
    reduce: bool,
}

impl iced::widget::canvas::Program<crate::app::Message> for Ring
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
        state.update(event, self.reduce || self.fraction == 0.0, 720)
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
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = bounds.width * 0.5 - 7.0;
        let stroke = iced::widget::canvas::Stroke::default()
            .with_width(7.0)
            .with_line_cap(iced::widget::canvas::LineCap::Round);
        let circle = iced::widget::canvas::Path::circle(center, radius);
        frame.fill(
            &iced::widget::canvas::Path::circle(center, radius - 3.0),
            crate::style::BG.scale_alpha(0.45),
        );
        frame.stroke(
            &circle,
            stroke.with_color(crate::style::PRIMARY_LIGHT.scale_alpha(0.16)),
        );
        let fraction = self.fraction * state.eased();
        if fraction > 0.0
        {
            let angle = std::f32::consts::TAU * fraction;
            let arc = if fraction >= 1.0
            {
                circle
            }
            else
            {
                iced::widget::canvas::Path::new(|path| {
                    path.arc(iced::widget::canvas::path::Arc {
                        center,
                        radius,
                        start_angle: iced::Degrees(-90.0).into(),
                        end_angle: iced::Degrees(360.0 * fraction - 90.0).into(),
                    });
                })
            };
            let color = if self.fraction >= 1.0
            {
                crate::style::SUCCESS
            }
            else
            {
                crate::style::PRIMARY
            };
            frame.stroke(
                &arc,
                stroke.with_color(color.scale_alpha(0.15)).with_width(13.0),
            );
            frame.stroke(&arc, stroke.with_color(color));
            let tip = center + iced::Vector::new(angle.sin(), -angle.cos()) * radius;
            frame.fill(&iced::widget::canvas::Path::circle(tip, 5.0), color);
            frame.fill(
                &iced::widget::canvas::Path::circle(tip, 2.5),
                crate::style::INK,
            );
        }
        vec![frame.into_geometry()]
    }
}

pub fn ring<'a>(completed: usize, total: usize, app: &crate::app::App) -> super::El<'a>
{
    let diameter = if app.window_size.width < 360.0
    {
        72
    }
    else if app.is_wide()
    {
        104
    }
    else
    {
        88
    };
    let size = if total >= 100
    {
        12
    }
    else if diameter == 72
    {
        16
    }
    else
    {
        21
    };
    let fraction = iced::widget::row![
        iced::widget::text(completed)
            .color(crate::style::PRIMARY_LIGHT)
            .font(crate::style::bold())
            .size(size),
        iced::widget::text("/")
            .color(crate::style::MUTED)
            .font(crate::style::bold())
            .size(size - 3),
        iced::widget::text(total)
            .font(crate::style::bold())
            .size(size - 3),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(3);
    iced::widget::stack![
        iced::widget::canvas::Canvas::new(Ring {
            fraction: completed as f32 / total.max(1) as f32,
            reduce: app.reduce_motion,
        })
        .width(diameter)
        .height(diameter),
        iced::widget::container(fraction).center(diameter),
    ]
    .into()
}
