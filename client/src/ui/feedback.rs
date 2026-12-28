pub fn overlay<'a>(
    app: &crate::app::App,
    notice: &'a crate::app::Notice,
    created: iced::time::Instant,
) -> super::El<'a>
{
    let label = notice.label(app.lang);
    let color = match notice
    {
        crate::app::Notice::Saved | crate::app::Notice::Deleted => crate::style::SUCCESS,
        crate::app::Notice::Completed => crate::style::PRIMARY,
        crate::app::Notice::Error(_) => crate::style::DANGER,
    };
    let badge = iced::widget::canvas::Canvas::new(Badge {
        created,
        error: matches!(notice, crate::app::Notice::Error(_)),
        color,
        reduce: app.reduce_motion,
    })
    .width(28)
    .height(28);
    let content = iced::widget::row![
        badge,
        iced::widget::text(label)
            .size(15)
            .font(crate::style::bold())
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);
    let message = iced::widget::container(content)
        .max_width(460)
        .padding([8, 17])
        .style(crate::style::toast(color));
    iced::widget::container(
        iced::widget::button(message)
            .padding(0)
            .style(iced::widget::button::text)
            .on_press(crate::app::Message::Dismiss(created)),
    )
    .center_x(iced::Length::Fill)
    .align_bottom(iced::Length::Fill)
    .padding(12)
    .into()
}

struct Badge
{
    created: iced::time::Instant,
    error: bool,
    color: iced::Color,
    reduce: bool,
}

impl iced::widget::canvas::Program<crate::app::Message> for Badge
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
        let iced::Event::Window(iced::window::Event::RedrawRequested(now)) = event
        else
        {
            return None;
        };
        let until =
            self.created + iced::time::Duration::from_millis(if self.error { 6000 } else { 2100 });
        if *now >= until
        {
            return Some(iced::widget::canvas::Action::publish(
                crate::app::Message::Dismiss(self.created),
            ));
        }
        state
            .update(event, self.reduce || self.error, 380)
            .or_else(|| Some(iced::widget::canvas::Action::request_redraw_at(until)))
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
        let t = state.eased();
        let radius = 8.0 + 3.0 * t;
        frame.fill(
            &iced::widget::canvas::Path::circle(center, radius),
            self.color,
        );
        let path = iced::widget::canvas::Path::new(|path| {
            if self.error
            {
                path.move_to(center - iced::Vector::new(0.0, 5.0));
                path.line_to(center + iced::Vector::new(0.0, 1.0));
                path.move_to(center + iced::Vector::new(0.0, 5.0));
                path.line_to(center + iced::Vector::new(0.0, 5.1));
            }
            else
            {
                path.move_to(center - iced::Vector::new(5.0, 0.0));
                let corner = center + iced::Vector::new(-1.5, 3.5);
                path.line_to(corner);
                path.line_to(corner + iced::Vector::new(7.0, -7.0) * t);
            }
        });
        frame.stroke(
            &path,
            iced::widget::canvas::Stroke::default()
                .with_color(crate::style::INK)
                .with_line_cap(iced::widget::canvas::LineCap::Round)
                .with_width(2.3),
        );
        vec![frame.into_geometry()]
    }
}
