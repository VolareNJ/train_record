const HEIGHT: f32 = 48.0;

pub fn view<'a>(app: &crate::app::App, week: &'a [crate::model::ActivityDay]) -> super::El<'a>
{
    let text = crate::copy::settings::text(app.lang);
    let common = crate::copy::common(app.lang);
    let history = iced::widget::button(
        iced::widget::row![
            iced::widget::text(common.history).size(14),
            crate::icon::Icon::Next.draw(16, crate::style::MUTED),
        ]
        .align_y(iced::Alignment::Center)
        .height(40)
        .spacing(5),
    )
    .padding([0, 6])
    .style(crate::style::ghost_button)
    .on_press(crate::app::Message::Tab(crate::app::Tab::History));
    let days = iced::widget::row(week.iter().enumerate().map(|(i, day)| {
        let today = i == week.len() - 1;
        let date = if today
        {
            common.today
        }
        else
        {
            day.date.get(5..).unwrap_or(&day.date)
        };
        let count = iced::widget::text(day.completed)
            .size(15)
            .font(crate::style::bold())
            .height(24)
            .center()
            .color(
                if day.completed == 0
                {
                    crate::style::SUBTLE
                }
                else
                {
                    crate::style::TEXT
                },
            );
        let label = iced::widget::text(date).size(12).height(24).center().color(
            if today
            {
                crate::style::PRIMARY
            }
            else
            {
                crate::style::MUTED
            },
        );
        let button = iced::widget::button(super::centered(
            iced::widget::column![count, iced::widget::space().height(HEIGHT), label]
                .align_x(iced::Alignment::Center),
        ))
        .width(iced::Length::Fill)
        .padding(0)
        .style(crate::style::ghost_button);
        if day.has_records()
        {
            button
                .on_press_with(move || crate::app::Message::OpenDay(day.date.clone()))
                .into()
        }
        else
        {
            button.into()
        }
    }));
    let graph = iced::widget::canvas::Canvas::new(Activity {
        week,
        reduce: app.reduce_motion,
    })
    .width(iced::Length::Fill)
    .height(HEIGHT);
    let mut card = iced::widget::column![
        super::section_header_with_action(text.week, history),
        iced::widget::stack![days]
            .push_under(iced::widget::container(graph).center_y(iced::Length::Fill)),
    ];
    if week.iter().any(|day| day.drafts > 0)
    {
        card = card.push(
            iced::widget::text(text.with_drafts)
                .size(12)
                .color(crate::style::WARN),
        );
    }
    super::card(card)
}

struct Activity<'a>
{
    week: &'a [crate::model::ActivityDay],
    reduce: bool,
}

impl iced::widget::canvas::Program<crate::app::Message> for Activity<'_>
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
        state.update(event, self.reduce, 640)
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
        let max = self
            .week
            .iter()
            .map(|day| day.completed)
            .max()
            .unwrap_or(1)
            .max(1);
        let step = bounds.width / self.week.len() as f32;
        let width = (step * 0.52).min(26.0);
        for (i, day) in self.week.iter().enumerate()
        {
            let bar = |height: f32| {
                iced::widget::canvas::Path::rounded_rectangle(
                    iced::Point::new(
                        (i as f32 + 0.5) * step - width / 2.0,
                        bounds.height - height,
                    ),
                    iced::Size::new(width, height),
                    iced::border::Radius::from(6.0_f32.min(height / 2.0)),
                )
            };
            frame.fill(&bar(bounds.height), crate::style::SURFACE_2);
            if day.completed > 0
            {
                let amount = day.completed as f32 / max as f32;
                let color = if i == self.week.len() - 1
                {
                    crate::style::PRIMARY
                }
                else
                {
                    crate::style::SUCCESS
                };
                frame.fill(
                    &bar((bounds.height * amount * state.eased()).max(2.0)),
                    color,
                );
            }
            if day.drafts > 0
            {
                let point = iced::Point::new((i as f32 + 0.5) * step, 7.0);
                frame.fill(
                    &iced::widget::canvas::Path::circle(point, 5.0),
                    crate::style::SURFACE,
                );
                frame.fill(
                    &iced::widget::canvas::Path::circle(point, 3.0),
                    crate::style::WARN,
                );
            }
        }
        vec![frame.into_geometry()]
    }
}
