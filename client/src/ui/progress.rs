struct Ring(f32);

impl iced::widget::canvas::Program<crate::app::Message> for Ring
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
        let center = frame.center();
        let radius = bounds.width * 0.5 - 5.0;
        let stroke = iced::widget::canvas::Stroke::default()
            .with_width(7.0)
            .with_line_cap(iced::widget::canvas::LineCap::Round);
        frame.stroke(
            &iced::widget::canvas::Path::circle(center, radius),
            stroke.with_color(crate::style::PRIMARY_LIGHT.scale_alpha(0.16)),
        );
        if self.0 > 0.0
        {
            let arc = iced::widget::canvas::Path::new(|path| {
                path.arc(iced::widget::canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced::Degrees(-90.0).into(),
                    end_angle: iced::Degrees(360.0 * self.0 - 90.0).into(),
                });
            });
            frame.stroke(&arc, stroke.with_color(crate::style::PRIMARY));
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
        iced::widget::canvas::Canvas::new(Ring(completed as f32 / total.max(1) as f32))
            .width(diameter)
            .height(diameter),
        iced::widget::container(fraction).center(diameter),
    ]
    .into()
}
