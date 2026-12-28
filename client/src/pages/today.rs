#[derive(Debug, Clone, Default)]
pub struct State
{
    pub data: Option<crate::model::Today>,
    pub fetch: super::Fetch,
    pub error: Option<String>,
}

impl State
{
    pub fn item(
        &self,
        plan_id: i64,
        item_id: i64,
    ) -> Option<(&crate::model::TodayPlan, &crate::model::TodayItem)>
    {
        let plan = self
            .data
            .as_ref()?
            .plan
            .as_ref()
            .filter(|plan| plan.id == plan_id)?;
        Some((plan, plan.items.iter().find(|item| item.id == item_id)?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status
{
    Completed,
    Draft,
    Untrained,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NextKind
{
    Draft,
    Untrained,
}

struct NextAction<'a>
{
    item: &'a crate::model::TodayItem,
    kind: NextKind,
}

fn status(item: &crate::model::TodayItem) -> Status
{
    match item.last_record.as_ref()
    {
        Some(record) if record.completed => Status::Completed,
        Some(_) => Status::Draft,
        None => Status::Untrained,
    }
}

fn grouped<'a>(
    items: &'a [crate::model::TodayItem],
) -> Vec<(&'a str, Vec<&'a crate::model::TodayItem>)>
{
    let mut groups: Vec<(&'a str, Vec<&'a crate::model::TodayItem>)> =
        Vec::with_capacity(crate::weight::BODY_PARTS.len());
    for item in items
    {
        match groups.iter_mut().find(|(part, _)| *part == item.body_part)
        {
            Some((_, group)) => group.push(item),
            None => groups.push((&item.body_part, vec![item])),
        }
    }
    groups.sort_by_key(|(part, _)| crate::weight::part_rank(part));
    groups
}

fn next_action<'a>(groups: &[(&'a str, Vec<&'a crate::model::TodayItem>)])
-> Option<NextAction<'a>>
{
    let mut untrained = None;
    for item in groups.iter().flat_map(|(_, items)| items.iter().copied())
    {
        match status(item)
        {
            Status::Draft =>
            {
                return Some(NextAction {
                    item,
                    kind: NextKind::Draft,
                });
            },
            Status::Untrained if untrained.is_none() =>
            {
                untrained = Some(item);
            },
            _ =>
            {},
        }
    }
    untrained.map(|item| NextAction {
        item,
        kind: NextKind::Untrained,
    })
}

fn quick_row<'a>(
    plan_id: i64,
    next: Option<NextAction<'a>>,
    text: crate::copy::today::Text,
) -> crate::ui::El<'a>
{
    let Some(next) = next
    else
    {
        return iced::widget::text(text.all_done)
            .size(13)
            .color(crate::style::SUCCESS)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .into();
    };
    let (label, color) = match next.kind
    {
        NextKind::Draft => (text.resume, crate::style::WARN),
        NextKind::Untrained => (text.next_up, crate::style::PRIMARY),
    };
    iced::widget::button(
        iced::widget::row![
            iced::widget::text(label)
                .size(13)
                .font(crate::style::bold())
                .color(color),
            iced::widget::text(next.item.exercise_name.as_str())
                .size(15)
                .font(crate::style::bold())
                .color(crate::style::TEXT)
                .width(iced::Length::Fill)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            crate::icon::Icon::Next.draw(16, color),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    )
    .width(iced::Length::Fill)
    .padding([13, 12])
    .style(crate::style::secondary_button)
    .on_press(crate::app::Message::OpenRecord(plan_id, next.item.id))
    .into()
}

#[derive(Debug, Clone)]
pub enum Message
{
    Refresh,
    Loaded(Result<crate::model::Today, crate::api::ApiError>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match message
    {
        Message::Refresh =>
        {
            app.today.error = None;
            let api = app.api.clone();
            let task = iced::Task::perform(async move { api.today().await }, |result| {
                crate::app::Message::Today(Message::Loaded(result))
            });
            app.today.fetch.start(task)
        },
        Message::Loaded(result) => match result
        {
            Ok(today) =>
            {
                app.today.fetch.finish();
                app.today.error = None;
                app.today.data = Some(today);
                iced::Task::none()
            },
            Err(error) =>
            {
                app.today.fetch.finish();
                if matches!(error, crate::api::ApiError::Unauthorized)
                {
                    crate::app::report_error(app, error)
                }
                else
                {
                    app.today.error = Some(error.to_string());
                    iced::Task::none()
                }
            },
        },
    }
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::today::text(app.lang);
    let common = crate::copy::common(app.lang);
    if app.today.fetch.pending()
    {
        return crate::ui::loading(common.loading);
    }
    if let Some(error) = &app.today.error
    {
        return crate::ui::error_card(
            app.lang,
            error,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Today(Message::Refresh),
            )),
        );
    }
    let Some(today) = &app.today.data
    else
    {
        return crate::ui::empty_card(
            text.plan_missing,
            text.plan_missing_hint,
            Some(crate::ui::secondary_button(
                common.retry,
                crate::app::Message::Today(Message::Refresh),
            )),
        );
    };

    let Some(phase) = &today.phase
    else
    {
        return crate::ui::welcome(
            app,
            text.phase_missing,
            text.phase_missing_hint,
            crate::ui::primary_button(
                crate::copy::phase::text(app.lang).new_phase,
                crate::app::Message::Phases(crate::pages::phases::Message::New),
            ),
        );
    };

    let date = iced::widget::row![
        crate::icon::Icon::Calendar.draw(17, crate::style::PRIMARY),
        iced::widget::text(today.date.as_str())
            .size(16)
            .font(crate::style::medium())
            .color(crate::style::PRIMARY_LIGHT)
            .width(iced::Length::Fill),
        crate::ui::badge(common.days_text(phase.days), crate::style::PRIMARY_LIGHT),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(8);
    let title = crate::ui::navigation::title(&phase.name, if app.is_compact() { 22 } else { 27 });

    let Some(plan) = &today.plan
    else
    {
        return crate::ui::split(
            app,
            crate::ui::hero_card(iced::widget::column![date, title].spacing(16)),
            crate::ui::empty_card(
                text.plan_missing,
                text.plan_missing_hint,
                Some(crate::ui::create_button(
                    text.create_plan,
                    crate::app::Message::OpenNewPlan(phase.id, phase.name.clone()),
                )),
            ),
        );
    };

    let groups = grouped(&plan.items);
    let total = plan.items.len();
    let mut summary = iced::widget::column![date].spacing(12);
    if total == 0
    {
        summary = summary.push(title);
    }
    else
    {
        let completed = plan
            .items
            .iter()
            .filter(|item| status(item) == Status::Completed)
            .count();
        summary = summary.push(
            iced::widget::row![
                iced::widget::column![
                    title,
                    iced::widget::row![
                        crate::icon::Icon::Check.draw(16, crate::style::PRIMARY),
                        iced::widget::text(text.progress)
                            .size(14)
                            .color(crate::style::MUTED),
                    ]
                    .spacing(5)
                    .align_y(iced::Alignment::Center),
                ]
                .width(iced::Length::Fill)
                .spacing(10),
                crate::ui::progress::ring(completed, total, app),
            ]
            .spacing(12)
            .align_y(iced::Alignment::Center),
        );
        summary = summary.push(quick_row(plan.id, next_action(&groups), text));
    }
    let mut overview = iced::widget::column![crate::ui::hero_card(summary)].spacing(12);
    if !plan.note.trim().is_empty()
    {
        overview = overview.push(crate::ui::card(
            iced::widget::column![
                crate::ui::muted(text.plan_note),
                iced::widget::text(plan.note.as_str())
                    .size(15)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
            ]
            .spacing(6),
        ));
    }

    let mut content = iced::widget::column![crate::ui::section_header_with_action(
        text.today_plan,
        crate::ui::secondary_button(
            text.manage_plan,
            crate::app::Message::OpenPlans(phase.id, phase.name.clone()),
        ),
    )]
    .spacing(12);

    for (part, items) in groups
    {
        content = content.push(crate::ui::group_label(crate::i18n::part_label(
            app.lang, part,
        )));
        for item in items
        {
            let (label, color) = match status(item)
            {
                Status::Completed => (text.trained, crate::style::SUCCESS),
                Status::Draft => (text.draft, crate::style::WARN),
                Status::Untrained => (text.untrained, crate::style::MUTED),
            };
            let plan_line = format!(
                "{} {}",
                common.plan,
                common.plan_line(item, app.user.as_ref().and_then(|u| u.body_weight))
            );
            let mut body = iced::widget::column![
                iced::widget::row![
                    iced::widget::text(item.exercise_name.as_str())
                        .size(17)
                        .font(crate::style::bold())
                        .color(crate::style::TEXT)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .width(iced::Length::Fill),
                    crate::ui::badge(label, color),
                    crate::icon::Icon::Next.draw(16, crate::style::SUBTLE),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
                iced::widget::text(plan_line)
                    .size(15)
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                    .color(crate::style::MUTED),
            ]
            .spacing(8);
            match item
                .last_record
                .as_ref()
                .filter(|record| record.completed)
                .or(item.previous_completed.as_ref())
            {
                Some(record) =>
                {
                    let is_today = record.record_date == today.date;
                    let label = if is_today
                    {
                        common.today
                    }
                    else
                    {
                        text.last_record
                    };
                    let volume = common.volume(record.sets, record.reps, record.weight);
                    let feeling = record.feeling.trim();
                    let separator = if feeling.is_empty() { "" } else { " · " };
                    body = body.push(
                        iced::widget::text(format!("{label} {volume}{separator}{feeling}"))
                            .size(14)
                            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                            .color(crate::style::TEXT),
                    );
                    if !record.strategy.trim().is_empty()
                    {
                        body = body.push(
                            iced::widget::text(format!(
                                "{}: {}",
                                if is_today
                                {
                                    common.strategy
                                }
                                else
                                {
                                    text.strategy_hint
                                },
                                record.strategy
                            ))
                            .size(14)
                            .color(crate::style::WARN),
                        );
                    }
                },
                None =>
                {
                    body = body.push(
                        iced::widget::text(text.no_last)
                            .size(13)
                            .color(crate::style::SUBTLE),
                    );
                },
            }
            content = content.push(
                iced::widget::button(body)
                    .width(iced::Length::Fill)
                    .padding(15)
                    .style(crate::style::list_button)
                    .on_press(crate::app::Message::OpenRecord(plan.id, item.id)),
            );
        }
    }

    content = content.push(crate::ui::centered(crate::ui::muted(
        if plan.items.is_empty()
        {
            crate::copy::plan::text(app.lang).no_items
        }
        else
        {
            text.tap_to_log
        },
    )));
    crate::ui::split(app, overview, content)
}

#[cfg(test)]
mod tests
{
    fn item(id: i64, body_part: &str, completed: Option<bool>) -> crate::model::TodayItem
    {
        let last_record = completed.map(|completed| {
            serde_json::json!({
                "id": id * 10,
                "record_date": "2026-06-03",
                "weight": 60.0,
                "sets": 3,
                "reps": 8,
                "rest": 90,
                "feeling": "",
                "strategy": "",
                "completed": completed,
                "mode": "bar",
                "key_points": ""
            })
        });
        serde_json::from_value(serde_json::json!({
            "id": id,
            "exercise_id": id,
            "exercise_name": format!("exercise-{id}"),
            "body_part": body_part,
            "default_mode": "bar",
            "bar_weight": 20.0,
            "default_unit": "kg",
            "default_key_points": "",
            "last_record": last_record
        }))
        .unwrap()
    }

    fn next(items: &[crate::model::TodayItem]) -> Option<(i64, super::NextKind)>
    {
        let groups = super::grouped(items);
        super::next_action(&groups).map(|next| (next.item.id, next.kind))
    }

    #[test]
    fn next_action_prefers_first_draft_in_screen_order()
    {
        let items = [
            item(1, "胸", None),
            item(2, "胸", Some(false)),
            item(3, "腿", None),
            item(4, "腿", Some(false)),
        ];
        assert_eq!(next(&items), Some((4, super::NextKind::Draft)));
        let drafts_across_groups = [
            item(1, "胸", Some(false)),
            item(2, "背", Some(false)),
            item(3, "腿", Some(true)),
        ];
        assert_eq!(
            next(&drafts_across_groups),
            Some((2, super::NextKind::Draft))
        );
    }

    #[test]
    fn untrained_fallback_follows_screen_order_after_completed()
    {
        let items = [
            item(1, "胸", None),
            item(2, "胸", Some(true)),
            item(3, "腿", None),
            item(4, "腿", Some(true)),
        ];
        assert_eq!(next(&items), Some((3, super::NextKind::Untrained)));
        let skipped_first_group = [
            item(1, "胸", None),
            item(2, "胸", None),
            item(3, "腿", Some(true)),
        ];
        assert_eq!(
            next(&skipped_first_group),
            Some((1, super::NextKind::Untrained))
        );
    }

    #[test]
    fn completed_and_empty_plans_have_no_next_action()
    {
        assert!(super::grouped(&[]).is_empty());
        assert_eq!(next(&[]), None);
        let done = [item(1, "胸", Some(true)), item(2, "腿", Some(true))];
        assert_eq!(next(&done), None);
        let single_done = [item(1, "腿", Some(true))];
        assert_eq!(next(&single_done), None);
    }
}
