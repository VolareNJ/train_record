pub fn toggle(selected: &mut Vec<i64>, id: i64, checked: bool)
{
    if !checked
    {
        selected.retain(|item| *item != id);
    }
    else if !selected.contains(&id)
    {
        selected.push(id);
    }
}

pub fn filter<'a>(
    lang: crate::i18n::Lang,
    exercises: &[crate::model::Exercise],
    value: Option<&str>,
    select: impl Fn(String) -> crate::app::Message + 'a,
) -> super::El<'a>
{
    let text = crate::copy::plan::text(lang);
    let mut parts = exercises
        .iter()
        .map(|ex| ex.body_part.as_str())
        .collect::<Vec<_>>();
    parts.sort_by_key(|part| (crate::weight::part_rank(part), *part));
    parts.dedup();
    let options = std::iter::once(text.all_parts.to_string())
        .chain(
            parts
                .into_iter()
                .map(|part| crate::i18n::part_label(lang, part)),
        )
        .collect();
    let selected = value.map_or_else(
        || text.all_parts.to_string(),
        |part| crate::i18n::part_label(lang, part),
    );
    super::pick_field(text.filter, options, Some(selected), select)
}

pub fn checklist<'a>(
    lang: crate::i18n::Lang,
    exercises: &'a [crate::model::Exercise],
    selected: &[i64],
    part: Option<&str>,
    select: impl Fn(String) -> crate::app::Message + 'a,
    toggle: impl Fn(i64, bool) -> crate::app::Message + Copy + 'a,
) -> super::El<'a>
{
    let text = crate::copy::template::text(lang);
    let mut list = iced::widget::column![
        filter(lang, exercises, part, select),
        super::section_header_with_action(
            text.selected,
            super::badge(selected.len(), crate::style::PRIMARY_LIGHT)
        ),
    ]
    .spacing(6);
    if exercises.is_empty()
    {
        list = list.push(super::wide_secondary_button(
            crate::copy::library::text(lang).new_exercise,
            crate::app::Message::Library(crate::pages::library::Message::New),
        ));
    }
    let mut current = None;
    for exercise in exercises
        .iter()
        .filter(|ex| part.is_none_or(|value| value == ex.body_part))
    {
        if current != Some(&exercise.body_part)
        {
            current = Some(&exercise.body_part);
            list = list.push(super::group_label(crate::i18n::part_label(
                lang,
                &exercise.body_part,
            )));
        }
        let id = exercise.id;
        list = list.push(super::checkbox_field(
            &exercise.name,
            selected.contains(&id),
            move |checked| toggle(id, checked),
        ));
    }
    list.into()
}
