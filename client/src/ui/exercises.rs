pub const PAGE: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Browse
{
    pub part: Option<String>,
    pub query: String,
    pub visible: usize,
}

impl Default for Browse
{
    fn default() -> Self
    {
        Self {
            part: None,
            query: String::new(),
            visible: PAGE,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change
{
    Part(String),
    Query(String),
    More,
}

impl Browse
{
    pub fn apply(&mut self, lang: crate::i18n::Lang, change: Change)
    {
        match change
        {
            Change::Part(label) =>
            {
                let all_parts = crate::copy::plan::text(lang).all_parts;
                self.part = (label != all_parts).then(|| crate::i18n::part_code(lang, &label));
                self.visible = PAGE;
            },
            Change::Query(query) =>
            {
                self.query = query;
                self.visible = PAGE;
            },
            Change::More => self.visible = self.visible.saturating_add(PAGE),
        }
    }

    pub fn matches<'a>(
        &'a self,
        exercises: &'a [crate::model::Exercise],
    ) -> impl Iterator<Item = &'a crate::model::Exercise> + 'a
    {
        exercises.iter().filter(move |exercise| {
            self.part
                .as_deref()
                .is_none_or(|part| exercise.body_part == part)
                && matches_name(&exercise.name, &self.query)
        })
    }

    pub fn candidates<'a>(
        &'a self,
        exercises: &'a [crate::model::Exercise],
        selected: impl Fn(i64) -> bool + 'a,
    ) -> impl Iterator<Item = &'a crate::model::Exercise> + 'a
    {
        self.matches(exercises)
            .filter(move |exercise| !selected(exercise.id))
    }

    pub fn prune_part(&mut self, exercises: &[crate::model::Exercise])
    {
        let invalid = self
            .part
            .as_deref()
            .is_some_and(|part| !exercises.iter().any(|exercise| exercise.body_part == part));
        if invalid
        {
            self.part = None;
            self.visible = PAGE;
        }
    }
}

pub fn page<'a, T: 'a, S>(
    matches: impl Iterator<Item = &'a T>,
    visible: usize,
    mut state: S,
    mut render: impl FnMut(S, &'a T) -> S,
) -> (S, bool, bool)
{
    let mut any = false;
    let mut more = false;
    for (index, item) in matches.enumerate()
    {
        if index >= visible
        {
            more = true;
            break;
        }
        any = true;
        state = render(state, item);
    }
    (state, any, more)
}

fn matches_name(name: &str, query: &str) -> bool
{
    let query = query.trim().as_bytes();
    query.is_empty()
        || name
            .as_bytes()
            .windows(query.len())
            .any(|s| s.eq_ignore_ascii_case(query))
}

pub fn search<'a>(
    lang: crate::i18n::Lang,
    query: &'a str,
    on_change: impl Fn(String) -> crate::app::Message + Copy + 'a,
) -> super::El<'a>
{
    let text = crate::copy::library::text(lang);
    let input = iced::widget::text_input(text.search, query)
        .padding([13, 14])
        .size(16)
        .style(crate::keyboard::appearance(
            crate::keyboard::Kind::Text,
            text.search,
        ))
        .on_input(on_change);
    let mut row = iced::widget::row![input]
        .spacing(8)
        .align_y(iced::Alignment::Center);
    if !query.is_empty()
    {
        row = row.push(super::ghost_button(text.clear, on_change(String::new())));
    }
    row.into()
}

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
    let mut parts = Vec::with_capacity(6);
    for part in exercises.iter().map(|exercise| exercise.body_part.as_str())
    {
        if !parts.contains(&part)
        {
            parts.push(part);
        }
    }
    parts.sort_by_key(|part| (crate::weight::part_rank(part), *part));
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

#[derive(Clone, Copy, PartialEq)]
struct Choice<'a>
{
    id: i64,
    name: &'a str,
}

impl std::fmt::Display for Choice<'_>
{
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        formatter.write_str(self.name)
    }
}

pub fn picker<'a>(
    lang: crate::i18n::Lang,
    label: &'a str,
    exercises: &'a [crate::model::Exercise],
    browse: &'a Browse,
    selected: impl Fn(i64) -> bool + 'a,
    change: impl Fn(Change) -> crate::app::Message + Copy + 'a,
    pick: impl Fn(i64) -> crate::app::Message + 'a,
) -> super::El<'a>
{
    let text = crate::copy::library::text(lang);
    let mut content = iced::widget::column![filter(
        lang,
        exercises,
        browse.part.as_deref(),
        move |part| change(Change::Part(part)),
    )]
    .spacing(10);
    if exercises.len() > PAGE
    {
        content = content.push(search(lang, &browse.query, move |query| {
            change(Change::Query(query))
        }));
    }
    let (options, any, more) = page(
        browse.candidates(exercises, selected),
        browse.visible,
        Vec::with_capacity(browse.visible.min(exercises.len())),
        |mut options, exercise| {
            options.push(Choice {
                id: exercise.id,
                name: &exercise.name,
            });
            options
        },
    );
    content = if any
    {
        content.push(super::pick_field(label, options, None, move |item| {
            pick(item.id)
        }))
    }
    else
    {
        content.push(super::muted(text.no_matches))
    };
    if more
    {
        content = content.push(super::wide_secondary_button(
            text.show_more,
            change(Change::More),
        ));
    }
    content.into()
}

pub fn checklist<'a>(
    lang: crate::i18n::Lang,
    exercises: &'a [crate::model::Exercise],
    selected: &[i64],
    browse: &'a Browse,
    change: impl Fn(Change) -> crate::app::Message + Copy + 'a,
    toggle: impl Fn(i64, bool) -> crate::app::Message + Copy + 'a,
) -> super::El<'a>
{
    let text = crate::copy::template::text(lang);
    let library = crate::copy::library::text(lang);
    let mut list = iced::widget::column![
        filter(
            lang,
            exercises,
            browse.part.as_deref(),
            move |value| change(Change::Part(value))
        ),
        search(lang, &browse.query, move |query| change(Change::Query(
            query
        ))),
        super::section_header_with_action(
            text.selected,
            super::badge(selected.len(), crate::style::PRIMARY_LIGHT)
        ),
    ]
    .spacing(6);
    if exercises.is_empty()
    {
        list = list.push(super::wide_secondary_button(
            library.new_exercise,
            crate::app::Message::Library(crate::pages::library::Message::New),
        ));
    }
    let state: (
        iced::widget::Column<'a, crate::app::Message>,
        Option<&'a str>,
    ) = (list, None);
    let ((mut list, _), any, more) = page(
        browse.matches(exercises),
        browse.visible,
        state,
        |(mut list, current), exercise| {
            if current != Some(exercise.body_part.as_str())
            {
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
            (list, Some(exercise.body_part.as_str()))
        },
    );
    if !any && !more && !exercises.is_empty()
    {
        list = list.push(super::muted(library.no_matches));
    }
    if more
    {
        list = list.push(super::wide_secondary_button(
            library.show_more,
            change(Change::More),
        ));
    }
    list.into()
}

#[cfg(test)]
mod tests
{
    fn exercise(id: i64, name: &str, body_part: &str) -> crate::model::Exercise
    {
        crate::model::Exercise {
            id,
            name: name.to_string(),
            body_part: body_part.to_string(),
            default_mode: "std".to_string(),
            bar_weight: 0.0,
            default_unit: "kg".to_string(),
            default_sets: 3,
            default_reps: 8,
            key_points: String::new(),
            last_record_date: None,
            last_record: None,
            best_1rm: None,
        }
    }

    fn page_summary(
        browse: &super::Browse,
        items: &[crate::model::Exercise],
    ) -> (usize, Option<i64>, bool)
    {
        let ((count, last), _, more) = super::page(
            browse.matches(items),
            browse.visible,
            (0usize, None),
            |(count, _), item| (count + 1, Some(item.id)),
        );
        (count, last, more)
    }

    #[test]
    fn name_search_matches_contiguous_text()
    {
        let name = "杠铃卧推 Bench Press";
        assert!(super::matches_name(name, "  "));
        assert!(super::matches_name(name, "杠铃"));
        assert!(super::matches_name(name, " 推 bench  "));
        assert!(!super::matches_name(name, "杠铃 Bench"));
        assert!(!super::matches_name("深蹲", name));
    }

    #[test]
    fn part_and_name_filters_intersect()
    {
        let items = [
            exercise(1, "杠铃卧推 Bench Press", "胸"),
            exercise(2, "哑铃卧推", "胸"),
            exercise(3, "杠铃卧推", "背"),
            exercise(4, "深蹲", "腿"),
        ];
        let mut browse = super::Browse::default();
        browse.apply(crate::i18n::Lang::En, super::Change::Part("Chest".into()));
        assert_eq!(browse.part.as_deref(), Some("胸"));
        browse.apply(
            crate::i18n::Lang::En,
            super::Change::Query(" 推 bench ".into()),
        );
        assert!(browse.matches(&items).map(|item| item.id).eq([1]));
        browse.apply(crate::i18n::Lang::Zh, super::Change::Query("卧推".into()));
        assert!(browse.matches(&items).map(|item| item.id).eq([1, 2]));
    }

    #[test]
    fn items_beyond_first_page_remain_reachable()
    {
        let items: Vec<_> = (1..=30)
            .map(|id| exercise(id, &format!("动作{id}"), "胸"))
            .collect();
        let mut browse = super::Browse::default();
        let (count, last, more) = page_summary(&browse, &items);
        assert_eq!((count, last, more), (24, Some(24), true));
        browse.apply(crate::i18n::Lang::Zh, super::Change::More);
        assert_eq!(browse.visible, 48);
        let (count, last, more) = page_summary(&browse, &items);
        assert_eq!((count, last, more), (30, Some(30), false));
    }

    #[test]
    fn clearing_query_resets_visible_window()
    {
        let mut browse = super::Browse {
            part: Some("背".into()),
            query: "row".into(),
            visible: 72,
        };
        browse.apply(crate::i18n::Lang::Zh, super::Change::Query(String::new()));
        assert_eq!(
            browse,
            super::Browse {
                part: Some("背".into()),
                query: String::new(),
                visible: super::PAGE,
            }
        );
        browse.apply(crate::i18n::Lang::Zh, super::Change::Part("全部".into()));
        assert_eq!(browse, super::Browse::default());
    }

    #[test]
    fn invalid_part_is_cleared_after_load()
    {
        let items = [exercise(1, "深蹲", "腿")];
        let mut browse = super::Browse {
            part: Some("胸".into()),
            query: String::new(),
            visible: 48,
        };
        browse.prune_part(&items);
        assert_eq!(browse, super::Browse::default());
    }

    #[test]
    fn candidates_filter_without_truncating_or_reordering()
    {
        let items: Vec<_> = (1..=super::PAGE * 3)
            .map(|id| {
                let id = id as i64;
                exercise(
                    id,
                    if id == 4 { "杠铃卧推" } else { "深蹲" },
                    if id % 2 == 0 { "胸" } else { "背" },
                )
            })
            .collect();
        let mut browse = super::Browse::default();
        browse.apply(crate::i18n::Lang::Zh, super::Change::Part("胸".into()));
        let ids: Vec<_> = browse
            .candidates(&items, |id| id == 2)
            .map(|item| item.id)
            .collect();
        assert_eq!(ids.len(), 35);
        assert_eq!(ids.first(), Some(&4));
        assert_eq!(ids.last(), Some(&72));
        browse.apply(crate::i18n::Lang::Zh, super::Change::Query("卧推".into()));
        assert!(browse.candidates(&items, |id| id == 4).next().is_none());
        assert!(
            browse
                .candidates(&items, |_| false)
                .map(|item| item.id)
                .eq([4])
        );
        assert_eq!(browse.visible, super::PAGE);
    }
}
