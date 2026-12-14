use std::collections::{HashMap, HashSet};
use std::ops::Range;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{TestCaseError, TestRunner};

use super::{
    Close, Closed, Error, Group, GroupClose, GroupColor, GroupId, RestoredGroup, Switch, Tab,
    TabId, Window,
};

/// A window with a tab for each name, the first one active, and the
/// identifiers of its tabs.
fn window(names: &[&'static str]) -> (Window<&'static str>, Vec<TabId>) {
    let mut window = Window::new(names[0]);
    check(&window);
    let mut ids = vec![window.active().id()];
    for name in &names[1..] {
        ids.push(window.open(*name));
        check(&window);
    }
    (window, ids)
}

/// The contents of the tabs, from left to right.
fn names<T: Copy>(window: &Window<T>) -> Vec<T> {
    window.tabs().iter().map(|tab| *tab.content()).collect()
}

/// What has to hold after any change.
fn check<T>(window: &Window<T>) {
    assert!(window.tab_count() >= 1, "a window without tabs");
    assert_eq!(window.tabs().len(), window.tab_count());
    assert!(window.active_index() < window.tab_count());
    let active = window.active().id();
    assert_eq!(window.tabs()[window.active_index()].id(), active);
    assert_eq!(window.focused().id(), active);
    let ids: HashSet<TabId> = window.tabs().iter().map(Tab::id).collect();
    assert_eq!(ids.len(), window.tab_count(), "a repeated identifier");
    for (index, tab) in window.tabs().iter().enumerate() {
        assert_eq!(window.index_of(tab.id()), Some(index));
        assert_eq!(window.is_visible(tab.id()), tab.id() == active);
    }
    check_groups(window);
}

/// What has to hold for the groups after any change (subphase 6.1): the tabs
/// of each group go together; the window has the groups of its tabs, and no
/// other, once each, in the order of the bar; the bar hides the tabs of the
/// collapsed groups, all but the active tab; and, since 6.2, the tabs that
/// the bar shows are the ones of `tabs_in_bar`, in their order.
fn check_groups<T>(window: &Window<T>) {
    let mut order: Vec<GroupId> = Vec::new();
    for tab in window.tabs() {
        if let Some(group) = tab.group()
            && order.last() != Some(&group)
        {
            assert!(
                !order.contains(&group),
                "the tabs of a group do not go together"
            );
            order.push(group);
        }
    }
    let groups: Vec<GroupId> = window.groups().iter().map(Group::id).collect();
    assert_eq!(
        groups, order,
        "the groups are not those of the tabs, in the order of the bar"
    );
    for group in window.groups() {
        assert_eq!(window.group(group.id()), Some(group));
        let range = window
            .group_range(group.id())
            .expect("a group without tabs");
        for (index, tab) in window.tabs().iter().enumerate() {
            assert_eq!(tab.group() == Some(group.id()), range.contains(&index));
        }
    }
    let active = window.active().id();
    for tab in window.tabs() {
        let collapsed = tab
            .group()
            .and_then(|group| window.group(group))
            .is_some_and(Group::is_collapsed);
        assert_eq!(window.is_in_bar(tab.id()), !collapsed || tab.id() == active);
    }
    assert!(
        window.is_in_bar(active),
        "the bar does not show the active tab"
    );
    let in_bar: Vec<TabId> = window.tabs_in_bar().map(Tab::id).collect();
    let shown: Vec<TabId> = window
        .tabs()
        .iter()
        .map(Tab::id)
        .filter(|id| window.is_in_bar(*id))
        .collect();
    assert_eq!(
        in_bar, shown,
        "the tabs of the bar are not the ones it shows"
    );
}

/// The answer to closing a tab that leaves the window.
fn removed<T>(content: T, activated: Option<TabId>) -> Result<Close<T>, Error> {
    Ok(Close::Removed { content, activated })
}

/// The answer to a change of the active tab.
const fn switched(from: TabId, to: TabId) -> Option<Switch> {
    Some(Switch { from, to })
}

#[test]
fn a_new_window_has_one_tab_and_it_is_active() {
    let window = Window::new("a");
    check(&window);
    assert_eq!(names(&window), ["a"]);
    assert_eq!(window.active_index(), 0);
    assert_eq!(window.active().content(), &"a");
}

#[test]
fn a_tab_opens_at_the_end_without_becoming_active() {
    let (mut window, ids) = window(&["a", "b"]);
    let c = window.open("c");
    check(&window);
    assert_eq!(names(&window), ["a", "b", "c"]);
    assert_eq!(window.active().id(), ids[0]);
    assert_eq!(window.index_of(c), Some(2));
    assert_eq!(window.get(c), Some(&"c"));
}

#[test]
fn a_content_can_know_the_identifier_of_its_tab() {
    let mut window = Window::try_new_with(Ok::<_, ()>).unwrap();
    check(&window);
    let first = window.active().id();
    let second = window.try_open_with(Ok::<_, ()>).unwrap();
    check(&window);
    assert_eq!(names(&window), [first, second]);
    assert_eq!(window.get(second), Some(&second));
    assert_eq!(window.active().id(), first);
}

#[test]
fn a_content_that_cannot_be_made_opens_nothing() {
    let failed = Window::<&str>::try_new_with(|_| Err("no session"));
    assert_eq!(failed.map(|window| window.tab_count()), Err("no session"));
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(
        window.try_open_with(|_| Err("no session")),
        Err("no session")
    );
    check(&window);
    assert_eq!(names(&window), ["a", "b"]);
    assert_eq!(window.active().id(), ids[0]);
}

#[test]
fn an_identifier_comes_back_from_its_number() {
    let (mut window, ids) = window(&["a", "b"]);
    let id = TabId::from_raw(ids[1].get());
    assert_eq!(id, ids[1]);
    assert_eq!(window.index_of(id), Some(1));
    assert_eq!(window.activate(id), Ok(switched(ids[0], ids[1])));
    check(&window);
    // The counter starts at 1, so no tab has the number 0.
    let none = TabId::from_raw(0);
    assert_eq!(window.get(none), None);
    assert_eq!(window.close(none), Err(Error::NoSuchTab(none)));
    check(&window);
}

#[test]
fn identifiers_never_repeat_not_even_in_another_window_or_after_closing() {
    let (mut first, ids) = window(&["a", "b", "c"]);
    let (second, _) = window(&["d", "e"]);
    let mut seen: HashSet<TabId> = first
        .tabs()
        .iter()
        .chain(second.tabs())
        .map(Tab::id)
        .collect();
    assert_eq!(seen.len(), 5);
    assert_ne!(first.id(), second.id());
    assert_eq!(first.close(ids[2]), removed("c", None));
    check(&first);
    assert!(seen.insert(first.open("f")));
    check(&first);
}

#[test]
fn closing_the_active_tab_activates_the_one_on_its_right() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    check(&window);
    assert_eq!(window.close(ids[1]), removed("b", Some(ids[2])));
    check(&window);
    assert_eq!(names(&window), ["a", "c"]);
    assert_eq!(window.active().id(), ids[2]);
}

#[test]
fn closing_the_last_tab_when_it_is_active_activates_the_one_on_its_left() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
    check(&window);
    assert_eq!(window.close(ids[2]), removed("c", Some(ids[1])));
    check(&window);
    assert_eq!(names(&window), ["a", "b"]);
    assert_eq!(window.active().id(), ids[1]);
}

#[test]
fn closing_another_tab_keeps_the_active_one() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
    check(&window);
    // A tab on its left: the active tab moves one place to the left.
    assert_eq!(window.close(ids[0]), removed("a", None));
    check(&window);
    assert_eq!(names(&window), ["b", "c", "d"]);
    assert_eq!(window.active_index(), 1);
    // A tab on its right: the active tab does not move.
    assert_eq!(window.close(ids[3]), removed("d", None));
    check(&window);
    assert_eq!(names(&window), ["b", "c"]);
    assert_eq!(window.active().id(), ids[2]);
}

#[test]
fn the_only_tab_stays_and_the_window_closes_with_it() {
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(window.close(ids[0]), removed("a", Some(ids[1])));
    check(&window);
    assert_eq!(window.close(ids[1]), Ok(Close::LastTab));
    check(&window);
    assert_eq!(names(&window), ["b"]);
}

/// The answer to closing several tabs.
fn removed_tabs<T>(contents: Vec<T>, activated: Option<TabId>) -> Result<Closed<T>, Error> {
    Ok(Closed {
        contents,
        activated,
    })
}

#[test]
fn closing_the_others_leaves_one_tab_and_it_is_active() {
    let (mut first, ids) = window(&["a", "b", "c", "d"]);
    // The active tab is another one: the one that stays becomes active.
    assert_eq!(
        first.close_others(ids[2]),
        removed_tabs(vec!["a", "b", "d"], Some(ids[2]))
    );
    check(&first);
    assert_eq!(names(&first), ["c"]);
    assert_eq!(first.active().id(), ids[2]);
    // With a single tab, nothing closes.
    assert_eq!(first.close_others(ids[2]), removed_tabs(vec![], None));
    check(&first);
    // The one that stays was already active.
    let (mut second, ids) = window(&["a", "b"]);
    assert_eq!(second.close_others(ids[0]), removed_tabs(vec!["b"], None));
    check(&second);
    assert_eq!(names(&second), ["a"]);
}

#[test]
fn closing_the_tabs_on_the_right_activates_the_tab_if_the_active_one_closes() {
    let (mut first, ids) = window(&["a", "b", "c", "d", "e"]);
    assert_eq!(first.activate(ids[3]), Ok(switched(ids[0], ids[3])));
    check(&first);
    assert_eq!(
        first.close_to_the_right(ids[1]),
        removed_tabs(vec!["c", "d", "e"], Some(ids[1]))
    );
    check(&first);
    assert_eq!(names(&first), ["a", "b"]);
    assert_eq!(first.active().id(), ids[1]);
    // An active tab on the left stays active, and the last tab closes none.
    let (mut second, ids) = window(&["a", "b", "c"]);
    assert_eq!(
        second.close_to_the_right(ids[1]),
        removed_tabs(vec!["c"], None)
    );
    check(&second);
    assert_eq!(
        second.close_to_the_right(ids[1]),
        removed_tabs(vec![], None)
    );
    check(&second);
    assert_eq!(names(&second), ["a", "b"]);
    assert_eq!(second.active().id(), ids[0]);
}

#[test]
fn closing_several_tabs_refuses_a_tab_that_is_not_there() {
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(window.close(ids[1]), removed("b", None));
    let gone = ids[1];
    assert_eq!(window.close_others(gone), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(window.close_to_the_right(gone), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(names(&window), ["a"]);
}

#[test]
fn moving_a_tab_shifts_the_ones_in_between() {
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let moves = [
        (ids[1], 3, ["a", "c", "d", "b", "e"]),
        (ids[4], 0, ["e", "a", "c", "d", "b"]),
        // To its own position: nothing changes.
        (ids[2], 2, ["e", "a", "c", "d", "b"]),
    ];
    for (id, to, expected) in moves {
        assert_eq!(window.move_tab(id, to), Ok(()));
        check(&window);
        assert_eq!(names(&window), expected);
    }
}

#[test]
fn the_active_tab_stays_the_same_tab_when_tabs_move() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    check(&window);
    let moves = [
        // The active tab itself.
        (ids[1], 3, ["a", "c", "d", "b"]),
        // A tab from its left to its right.
        (ids[0], 3, ["c", "d", "b", "a"]),
        // A tab from its right to its left.
        (ids[0], 0, ["a", "c", "d", "b"]),
        // A tab that does not cross it.
        (ids[2], 2, ["a", "d", "c", "b"]),
    ];
    for (id, to, expected) in moves {
        assert_eq!(window.move_tab(id, to), Ok(()));
        check(&window);
        assert_eq!(names(&window), expected);
        assert_eq!(window.active().id(), ids[1]);
    }
}

#[test]
fn a_position_past_the_last_tab_is_refused() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    assert_eq!(
        window.move_tab(ids[0], 3),
        Err(Error::OutOfRange { index: 3, count: 3 })
    );
    check(&window);
    assert_eq!(names(&window), ["a", "b", "c"]);
}

#[test]
fn a_closed_tab_is_refused() {
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(window.close(ids[1]), removed("b", None));
    check(&window);
    let gone = ids[1];
    assert_eq!(window.close(gone), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(window.move_tab(gone, 0), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(window.activate(gone), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(window.get(gone), None);
    assert_eq!(window.get_mut(gone), None);
    assert_eq!(window.index_of(gone), None);
    assert!(!window.is_visible(gone));
    assert_eq!(names(&window), ["a"]);
}

#[test]
fn a_tab_of_another_window_is_refused() {
    let (mut first, _) = window(&["a", "b"]);
    let (second, _) = window(&["c"]);
    let other = second.active().id();
    assert_eq!(first.activate(other), Err(Error::NoSuchTab(other)));
    check(&first);
    assert_eq!(first.close(other), Err(Error::NoSuchTab(other)));
    check(&first);
    assert_eq!(names(&first), ["a", "b"]);
}

#[test]
fn activating_answers_the_switch_or_none_if_it_was_already_active() {
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    check(&window);
    assert_eq!(window.activate(ids[1]), Ok(None));
    check(&window);
}

#[test]
fn next_and_previous_go_round_the_bar() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    let steps = [
        (true, 0, 1),
        (true, 1, 2),
        (true, 2, 0),
        (false, 0, 2),
        (false, 2, 1),
    ];
    for (next, from, to) in steps {
        let switch = if next {
            window.activate_next()
        } else {
            window.activate_previous()
        };
        assert_eq!(switch, switched(ids[from], ids[to]));
        check(&window);
    }
}

#[test]
fn with_one_tab_next_and_previous_change_nothing() {
    let mut window = Window::new("a");
    assert_eq!(window.activate_next(), None);
    check(&window);
    assert_eq!(window.activate_previous(), None);
    check(&window);
}

#[test]
fn the_keyboard_and_the_screen_follow_the_active_tab() {
    let (mut window, ids) = window(&["a", "b"]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    check(&window);
    assert_eq!(window.focused().id(), ids[1]);
    assert!(window.is_visible(ids[1]));
    assert!(!window.is_visible(ids[0]));
    *window.focused_mut() = "B";
    check(&window);
    if let Some(content) = window.get_mut(ids[0]) {
        *content = "A";
    }
    check(&window);
    assert_eq!(names(&window), ["A", "B"]);
}

#[test]
fn errors_say_what_failed() {
    let (_, ids) = window(&["a"]);
    assert_eq!(
        Error::NoSuchTab(ids[0]).to_string(),
        format!("the window has no tab {}", ids[0].get())
    );
    assert_eq!(
        Error::OutOfRange { index: 3, count: 3 }.to_string(),
        "position 3 is out of range for 3 tabs"
    );
    assert_eq!(
        Error::OutOfRange { index: 1, count: 1 }.to_string(),
        "position 1 is out of range for 1 tab"
    );
    let mut window = Window::new("a");
    let group = window.new_group(window.active().id()).unwrap();
    assert_eq!(
        Error::NoSuchGroup(group).to_string(),
        format!("the window has no group {}", group.get())
    );
    assert_eq!(
        Error::GroupOutOfRange { index: 4, last: 3 }.to_string(),
        "the group cannot start at position 4: the last one is 3"
    );
    assert_eq!(
        Error::SplitsGroup { index: 1, group }.to_string(),
        format!("position 1 is inside the group {}", group.get())
    );
    assert_eq!(
        Error::ApartFromGroup { index: 2, group }.to_string(),
        format!("position 2 is apart from the group {}", group.get())
    );
    assert_eq!(
        Error::WrongGroup { index: 2 }.to_string(),
        "the tab at position 2 cannot be in its group"
    );
    assert_eq!(
        Error::GroupWithoutTabs { group: 1 }.to_string(),
        "the group 1 has no tabs"
    );
}

#[test]
fn random_changes_keep_the_rules_and_match_a_plain_list() {
    // A fixed pseudo-random sequence (xorshift), so that a failure can be
    // repeated.
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % limit as u64).unwrap_or(0)
    };
    let mut sizes = HashSet::new();
    for _ in 0..20 {
        // The same window as a plain list: the contents of the tabs, from
        // left to right, and the content of the active tab.
        let mut window = Window::new(0_u32);
        let mut list = vec![0_u32];
        let mut active = 0_u32;
        let mut ids = HashMap::from([(0_u32, window.active().id())]);
        let mut closed = Vec::new();
        let mut last = 0_u32;
        for _ in 0..500 {
            let count = list.len();
            sizes.insert(count);
            match next(8) {
                0 | 1 => {
                    last += 1;
                    let id = match next(3) {
                        0 => window.open(last),
                        1 => window.try_open_with(|_| Ok::<_, ()>(last)).unwrap(),
                        _ => {
                            // A content that cannot be made opens nothing.
                            assert_eq!(window.try_open_with(|_| Err::<u32, _>(())), Err(()));
                            check(&window);
                            assert_eq!(names(&window), list);
                            window.open(last)
                        }
                    };
                    ids.insert(last, id);
                    list.push(last);
                }
                2 | 3 => {
                    let index = next(count);
                    let tab = list[index];
                    let answer = window.close(ids[&tab]);
                    if count == 1 {
                        assert_eq!(answer, Ok(Close::LastTab));
                    } else {
                        list.remove(index);
                        let activated = if tab == active {
                            active = list[index.min(count - 2)];
                            Some(ids[&active])
                        } else {
                            None
                        };
                        assert_eq!(answer, removed(tab, activated));
                        closed.push(ids[&tab]);
                    }
                }
                4 => {
                    // Sometimes one past the last tab.
                    let (index, to) = (next(count), next(count + 1));
                    let tab = list[index];
                    let answer = window.move_tab(ids[&tab], to);
                    if to == count {
                        assert_eq!(answer, Err(Error::OutOfRange { index: to, count }));
                    } else {
                        assert_eq!(answer, Ok(()));
                        list.remove(index);
                        list.insert(to, tab);
                    }
                }
                5 | 6 => {
                    let position = list.iter().position(|tab| *tab == active).unwrap_or(0);
                    let (answer, target) = match next(3) {
                        0 => {
                            let target = list[next(count)];
                            (window.activate(ids[&target]), target)
                        }
                        1 => (Ok(window.activate_next()), list[(position + 1) % count]),
                        _ => (
                            Ok(window.activate_previous()),
                            list[(position + count - 1) % count],
                        ),
                    };
                    let switch = (target != active).then(|| Switch {
                        from: ids[&active],
                        to: ids[&target],
                    });
                    assert_eq!(answer, Ok(switch));
                    active = target;
                }
                _ => match next(8) {
                    // Rarely, so that the bar can grow: all the tabs but one,
                    // or the ones on the right of one.
                    0 => {
                        let keep = list[next(count)];
                        let answer = window.close_others(ids[&keep]);
                        let others: Vec<u32> =
                            list.iter().copied().filter(|tab| *tab != keep).collect();
                        let activated = (active != keep).then(|| ids[&keep]);
                        assert_eq!(answer, removed_tabs(others.clone(), activated));
                        closed_ids(&mut closed, &ids, &others);
                        list = vec![keep];
                        active = keep;
                    }
                    1 => {
                        let index = next(count);
                        let answer = window.close_to_the_right(ids[&list[index]]);
                        let right = list.split_off(index + 1);
                        let activated = right.contains(&active).then(|| {
                            active = list[index];
                            ids[&active]
                        });
                        assert_eq!(answer, removed_tabs(right.clone(), activated));
                        closed_ids(&mut closed, &ids, &right);
                    }
                    _ => {
                        if !closed.is_empty() {
                            let gone = closed[next(closed.len())];
                            assert_eq!(window.close(gone), Err(Error::NoSuchTab(gone)));
                            check(&window);
                            assert_eq!(window.activate(gone), Err(Error::NoSuchTab(gone)));
                        }
                    }
                },
            }
            check(&window);
            assert_eq!(names(&window), list);
            assert_eq!(*window.active().content(), active);
        }
    }
    // The bar went from one tab to many: the edges were tried too.
    assert!(sizes.contains(&1) && sizes.contains(&2) && sizes.iter().any(|size| *size >= 10));
}

/// Adds to `closed` the identifiers of the tabs of `contents`.
fn closed_ids(closed: &mut Vec<TabId>, ids: &HashMap<u32, TabId>, contents: &[u32]) {
    closed.extend(contents.iter().map(|tab| ids[tab]));
}

// The groups of tabs (subphase 6.1, ADR 0044). Many cases are the ones of the
// tests of Chrome (`chrome/browser/ui/tabs/tab_strip_model_unittest.cc`).

/// Puts the tabs at the positions `members` in a new group, in this order,
/// and answers it.
fn grouped(window: &mut Window<&'static str>, ids: &[TabId], members: &[usize]) -> GroupId {
    let group = window.new_group(ids[members[0]]).unwrap();
    check(window);
    for member in &members[1..] {
        assert_eq!(window.add_to_group(ids[*member], group), Ok(()));
        check(window);
    }
    group
}

/// The bar as text: the contents of the tabs, the active one between
/// brackets, and the tabs of each group between parentheses, or between
/// braces if it is collapsed. For example, `a ([b] c) {d e}`.
fn layout(window: &Window<&'static str>) -> String {
    let marks = |group: GroupId| {
        if window.group(group).is_some_and(Group::is_collapsed) {
            ('{', '}')
        } else {
            ('(', ')')
        }
    };
    let mut words: Vec<String> = Vec::new();
    let mut previous = None;
    for (index, tab) in window.tabs().iter().enumerate() {
        let mut word = if index == window.active_index() {
            format!("[{}]", tab.content())
        } else {
            (*tab.content()).to_owned()
        };
        if tab.group() != previous {
            if let (Some(group), Some(last)) = (previous, words.last_mut()) {
                last.push(marks(group).1);
            }
            if let Some(group) = tab.group() {
                word.insert(0, marks(group).0);
            }
            previous = tab.group();
        }
        words.push(word);
    }
    if let (Some(group), Some(last)) = (previous, words.last_mut()) {
        last.push(marks(group).1);
    }
    words.join(" ")
}

/// The groups of the window, in the order of the bar.
fn group_ids<T>(window: &Window<T>) -> Vec<GroupId> {
    window.groups().iter().map(Group::id).collect()
}

/// The colour of a group of the window.
fn color<T>(window: &Window<T>, group: GroupId) -> GroupColor {
    window.group(group).map(Group::color).unwrap()
}

#[test]
fn a_new_group_takes_the_tab_where_it_is_without_a_name_and_with_the_first_colour() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    let group = window.new_group(ids[1]).unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] (b) c");
    let data = window.group(group).unwrap();
    assert_eq!(
        (data.id(), data.name(), data.color(), data.is_collapsed()),
        (group, "", GroupColor::Blue, false)
    );
    assert_eq!(window.tabs()[1].group(), Some(group));
    assert_eq!(window.tabs()[0].group(), None);
    assert_eq!(window.group_range(group), Some(1..2));
    assert_eq!(group_ids(&window), [group]);
}

#[test]
fn the_next_colour_is_the_least_used_and_the_first_of_the_palette() {
    use GroupColor::{Blue, Cyan, Green, Orange, Pink, Purple, Red, Yellow};
    assert_eq!(
        GroupColor::ALL,
        [Blue, Purple, Pink, Red, Orange, Yellow, Green, Cyan]
    );
    assert_eq!(GroupColor::next([]), Blue);
    assert_eq!(GroupColor::next([Blue, Blue, Purple]), Pink);
    assert_eq!(GroupColor::next([Purple, Blue]), Pink);
    assert_eq!(GroupColor::next(GroupColor::ALL), Blue);
    let mut most = GroupColor::ALL.to_vec();
    most.extend([Blue, Purple, Pink, Red, Orange, Yellow, Cyan]);
    assert_eq!(GroupColor::next(most), Green);
}

#[test]
fn new_groups_take_the_colour_that_the_other_groups_use_least() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let (mut window, ids) = window(&names);
    let mut groups = Vec::new();
    for id in &ids[..8] {
        groups.push(window.new_group(*id).unwrap());
        check(&window);
    }
    let colors: Vec<GroupColor> = groups.iter().map(|group| color(&window, *group)).collect();
    assert_eq!(colors, GroupColor::ALL);
    // All of them once: the first of the palette again.
    let ninth = window.new_group(ids[8]).unwrap();
    check(&window);
    assert_eq!(color(&window, ninth), GroupColor::Blue);
    // Pink is free again.
    assert_eq!(window.ungroup(groups[2]), Ok(()));
    check(&window);
    let tenth = window.new_group(ids[9]).unwrap();
    check(&window);
    assert_eq!(color(&window, tenth), GroupColor::Pink);
    // The colours of another window do not count.
    let mut other = Window::new("x");
    let first = other.new_group(other.active().id()).unwrap();
    assert_eq!(color(&other, first), GroupColor::Blue);
}

#[test]
fn a_new_group_for_a_tab_inside_another_group_goes_right_after_it() {
    // AddTabToNewGroupMiddleOfExistingGroupTwoGroups, in Chrome.
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let first = grouped(&mut window, &ids, &[0, 1, 2]);
    let second = grouped(&mut window, &ids, &[3]);
    assert_eq!(layout(&window), "([a] b c) (d)");
    let third = window.new_group(ids[1]).unwrap();
    check(&window);
    assert_eq!(layout(&window), "([a] c) (b) (d)");
    assert_eq!(group_ids(&window), [first, third, second]);
    // From the last tab of a group, it stays where it is.
    let fourth = window.new_group(ids[2]).unwrap();
    check(&window);
    assert_eq!(layout(&window), "([a]) (c) (b) (d)");
    assert_eq!(group_ids(&window), [first, fourth, third, second]);
}

#[test]
fn a_new_group_for_the_only_tab_of_a_group_takes_its_place() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    let old = grouped(&mut window, &ids, &[1]);
    let new = window.new_group(ids[1]).unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] (b) c");
    assert_eq!(group_ids(&window), [new]);
    assert_eq!(window.group(old), None);
    assert_ne!(new, old);
    // As in Chrome, the old group still counts when the new one takes its
    // colour.
    assert_eq!(color(&window, new), GroupColor::Purple);
}

#[test]
fn a_tab_added_to_a_group_goes_to_its_start_from_the_left_and_to_its_end_from_the_right() {
    // AddTabToLeftOfExistingGroupReorders, in Chrome.
    let (mut left, ids) = window(&["a", "b", "c"]);
    let group = grouped(&mut left, &ids, &[2]);
    assert_eq!(left.add_to_group(ids[0], group), Ok(()));
    check(&left);
    assert_eq!(layout(&left), "b ([a] c)");
    // AddTabToRighOfExistingGroupReorders, in Chrome.
    let (mut right, ids) = window(&["a", "b", "c"]);
    let group = grouped(&mut right, &ids, &[0]);
    assert_eq!(right.add_to_group(ids[2], group), Ok(()));
    check(&right);
    assert_eq!(layout(&right), "([a] c) b");
    // A tab of the group stays as it is.
    assert_eq!(right.add_to_group(ids[0], group), Ok(()));
    check(&right);
    assert_eq!(layout(&right), "([a] c) b");
}

#[test]
fn a_tab_added_to_another_group_leaves_its_own() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let first = grouped(&mut window, &ids, &[0, 1]);
    let second = grouped(&mut window, &ids, &[3]);
    assert_eq!(layout(&window), "([a] b) c (d)");
    assert_eq!(window.add_to_group(ids[1], second), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "([a]) c (b d)");
    // AddToExistingGroupDeletesGroup, in Chrome: its only tab takes it away.
    assert_eq!(window.add_to_group(ids[0], second), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "c ([a] b d)");
    assert_eq!(group_ids(&window), [second]);
    assert_eq!(window.group(first), None);
}

#[test]
fn a_tab_removed_from_a_group_goes_to_its_nearest_side() {
    // RemoveTabFromGroupMaintainsOrder, in Chrome, and the halves of a group.
    let cases: [(&[usize], usize, &str); 6] = [
        (&[0, 1, 2, 3], 0, "[a] (b c d)"),
        (&[0, 1, 2, 3], 1, "b ([a] c d)"),
        (&[0, 1, 2, 3], 2, "([a] b d) c"),
        (&[0, 1, 2, 3], 3, "([a] b c) d"),
        (&[0, 1, 2], 1, "([a] c) b d"),
        (&[1], 1, "[a] b c d"),
    ];
    for (members, removed, expected) in cases {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        let group = grouped(&mut window, &ids, members);
        assert_eq!(window.remove_from_group(ids[removed]), Ok(()));
        check(&window);
        assert_eq!(layout(&window), expected);
        assert_eq!(
            window.tabs()[window.index_of(ids[removed]).unwrap()].group(),
            None
        );
        assert_eq!(window.group(group).is_some(), members.len() > 1);
    }
    // A tab without a group stays as it is.
    let (mut window, ids) = window(&["a", "b"]);
    grouped(&mut window, &ids, &[1]);
    assert_eq!(window.remove_from_group(ids[0]), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "[a] (b)");
}

#[test]
fn ungrouping_leaves_the_tabs_where_they_are() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let first = grouped(&mut window, &ids, &[1, 2]);
    let second = grouped(&mut window, &ids, &[3]);
    window.collapse_group(first).unwrap();
    assert_eq!(layout(&window), "[a] {b c} (d)");
    assert_eq!(window.ungroup(first), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "[a] b c (d)");
    assert_eq!(group_ids(&window), [second]);
    assert_eq!(window.ungroup(first), Err(Error::NoSuchGroup(first)));
    check(&window);
}

#[test]
fn a_tab_moved_inside_its_group_stays_in_it() {
    // MovingTabToStartOfGroupDoesNotChangeGroup, ToMiddle and ToEnd, in
    // Chrome.
    for (from, to, expected) in [
        (2, 1, "[a] (c b d) e"),
        (1, 2, "[a] (c b d) e"),
        (2, 3, "[a] (b d c) e"),
    ] {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        grouped(&mut window, &ids, &[1, 2, 3]);
        assert_eq!(window.move_tab(ids[from], to), Ok(()));
        check(&window);
        assert_eq!(layout(&window), expected);
    }
}

#[test]
fn a_tab_moved_out_of_its_group_leaves_it() {
    // MovingTabOutsideOfGroupToStartOfTabstripClearsGroup, ToEnd and
    // MovingTabBetweenUngroupedTabsClearsGroup, in Chrome.
    for (members, from, to, expected) in [
        (&[1, 2, 3], 1, 0, "b [a] (c d) e"),
        (&[1, 2, 3], 3, 4, "[a] (b c) e d"),
        (&[0, 1, 2], 1, 3, "([a] c) d b e"),
    ] {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        grouped(&mut window, &ids, members);
        assert_eq!(window.move_tab(ids[from], to), Ok(()));
        check(&window);
        assert_eq!(layout(&window), expected);
    }
}

#[test]
fn a_tab_moved_next_to_a_group_does_not_go_into_it() {
    // MovingUngroupedTabBetweenGroupsDoesNotAssignGroup,
    // BetweenGroupAndUngrouped and BetweenUngroupedAndGroup, in Chrome.
    {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        grouped(&mut window, &ids, &[1, 2]);
        grouped(&mut window, &ids, &[3, 4]);
        assert_eq!(window.move_tab(ids[0], 2), Ok(()));
        check(&window);
        assert_eq!(layout(&window), "(b c) [a] (d e)");
    }
    for (members, to, expected) in [(&[1, 2], 2, "(b c) [a] d"), (&[2, 3], 1, "b [a] (c d)")] {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        grouped(&mut window, &ids, members);
        assert_eq!(window.move_tab(ids[0], to), Ok(()));
        check(&window);
        assert_eq!(layout(&window), expected);
    }
}

#[test]
fn a_tab_moved_between_two_tabs_of_a_group_goes_into_it() {
    // MovingUngroupedTabIntoGroupSetsGroup, in Chrome.
    {
        let (mut window, ids) = window(&["a", "b", "c"]);
        let group = grouped(&mut window, &ids, &[1, 2]);
        assert_eq!(window.move_tab(ids[0], 1), Ok(()));
        check(&window);
        assert_eq!(layout(&window), "(b [a] c)");
        assert_eq!(window.tabs()[1].group(), Some(group));
    }
    // MovingGroupedTabIntoGroupChangesGroup and
    // MoveWebContentsAtCorrectlyRemovesGroupEntries, in Chrome.
    let (mut window, ids) = window(&["a", "b", "c"]);
    let old = grouped(&mut window, &ids, &[0]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    assert_eq!(window.move_tab(ids[0], 1), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(b [a] c)");
    assert_eq!(group_ids(&window), [group]);
    assert_eq!(window.group(old), None);
}

#[test]
fn the_only_tab_of_a_group_takes_its_group_where_it_moves() {
    // MovingSingleTabGroupBetweenTwoGroupsDoesNotClearGroup, in Chrome.
    {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        let first = grouped(&mut window, &ids, &[0]);
        let second = grouped(&mut window, &ids, &[1, 2]);
        let third = grouped(&mut window, &ids, &[3, 4]);
        assert_eq!(window.move_tab(ids[0], 2), Ok(()));
        check(&window);
        assert_eq!(layout(&window), "(b c) ([a]) (d e)");
        assert_eq!(group_ids(&window), [second, first, third]);
    }
    // MovingGroupMemberBetweenTwoDifferentGroupsClearsGroup, in Chrome: a
    // group with more tabs stays.
    let (mut window, ids) = window(&["a", "b", "c", "d", "e", "f"]);
    for members in [[0, 1], [2, 3], [4, 5]] {
        grouped(&mut window, &ids, &members);
    }
    assert_eq!(window.move_tab(ids[0], 3), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(b) (c d) [a] (e f)");
}

// A tab that the bar puts in the group that it chooses (subphase 6.5), as
// Chrome does with a tab that the pointer drags.

#[test]
fn a_tab_at_the_edge_of_a_group_goes_into_it_or_not_as_asked() {
    for (from, to, inside, expected) in [
        (0, 2, true, "(b c [a]) d"),
        (0, 2, false, "(b c) [a] d"),
        (3, 1, true, "[a] (d b c)"),
        (3, 1, false, "[a] d (b c)"),
    ] {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        let group = grouped(&mut window, &ids, &[1, 2]);
        assert_eq!(
            window.move_tab_into(ids[from], to, inside.then_some(group)),
            Ok(())
        );
        check(&window);
        assert_eq!(layout(&window), expected);
    }
}

#[test]
fn a_tab_at_the_edge_of_its_group_leaves_it_where_it_is() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    assert_eq!(window.move_tab_into(ids[2], 2, None), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "[a] (b) c d");
    // And it goes back into it, where it is.
    assert_eq!(window.move_tab_into(ids[2], 2, Some(group)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "[a] (b c) d");
    // A tab of another group goes into it at its edge, and leaves its own.
    let other = grouped(&mut window, &ids, &[3]);
    let third = grouped(&mut window, &ids, &[0]);
    assert_eq!(window.move_tab_into(ids[0], 2, Some(group)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(b c [a]) (d)");
    assert_eq!(group_ids(&window), [group, other]);
    assert_eq!(window.group(third), None);
}

#[test]
fn a_tab_between_two_tabs_of_a_group_can_only_go_into_it() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    let other = grouped(&mut window, &ids, &[3]);
    // From the left, between b and c is 1; from the right, 2.
    for (from, to, wanted) in [
        (0, 1, None),
        (0, 1, Some(other)),
        (3, 2, Some(other)),
        (3, 2, None),
    ] {
        assert_eq!(
            window.move_tab_into(ids[from], to, wanted),
            Err(Error::SplitsGroup { index: to, group })
        );
        check(&window);
        assert_eq!(layout(&window), "[a] (b c) (d)");
    }
    assert_eq!(window.move_tab_into(ids[0], 1, Some(group)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(b [a] c) (d)");
}

#[test]
fn a_tab_cannot_go_into_a_group_apart_from_its_tabs() {
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    // From outside, to the ends of the bar, after or before other tabs; and
    // a tab of the group, out of it.
    for (from, to) in [(0, 4), (4, 0), (1, 4), (2, 0)] {
        assert_eq!(
            window.move_tab_into(ids[from], to, Some(group)),
            Err(Error::ApartFromGroup { index: to, group })
        );
        check(&window);
        assert_eq!(layout(&window), "[a] (b c) d e");
    }
    // The only tab of a group takes it anywhere outside the others.
    let only = grouped(&mut window, &ids, &[3]);
    assert_eq!(window.move_tab_into(ids[3], 0, Some(only)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(d) [a] (b c) e");
    assert_eq!(window.move_tab_into(ids[3], 4, Some(only)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "[a] (b c) e (d)");
    assert_eq!(group_ids(&window), [group, only]);
}

#[test]
fn the_active_tab_of_a_collapsed_group_leaves_it_collapsed() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    assert_eq!(window.collapse_group(group), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "a {[b] c} d");
    assert_eq!(window.move_tab_into(ids[1], 3, None), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "a {c} d [b]");
    assert_eq!(window.active().id(), ids[1]);
    assert!(!window.is_in_bar(ids[2]));
}

#[test]
fn a_tab_put_into_a_group_needs_the_tab_the_place_and_the_group() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    let group = grouped(&mut window, &ids, &[1]);
    let mut other = Window::new("x");
    let foreign = other.new_group(other.active().id()).unwrap();
    assert_eq!(window.close(ids[2]).map(|_| ()), Ok(()));
    assert_eq!(
        window.move_tab_into(ids[2], 0, None),
        Err(Error::NoSuchTab(ids[2]))
    );
    assert_eq!(
        window.move_tab_into(ids[0], 2, Some(foreign)),
        Err(Error::OutOfRange { index: 2, count: 2 })
    );
    assert_eq!(
        window.move_tab_into(ids[0], 1, Some(foreign)),
        Err(Error::NoSuchGroup(foreign))
    );
    check(&window);
    assert_eq!(layout(&window), "[a] (b)");
    assert_eq!(window.move_tab_into(ids[0], 1, Some(group)), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(b [a])");
}

#[test]
fn a_moved_group_takes_all_its_tabs() {
    // MoveGroupToTest, in Chrome.
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let group = grouped(&mut window, &ids, &[0, 1, 2]);
    assert_eq!(window.move_group(group, 2), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "d e ([a] b c)");
    assert_eq!(window.move_group(group, 0), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "([a] b c) d e");
    // To its own place, nothing changes.
    assert_eq!(window.move_group(group, 0), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "([a] b c) d e");
    // The active tab out of the group stays the same tab.
    assert_eq!(window.activate(ids[4]), Ok(switched(ids[0], ids[4])));
    let second = grouped(&mut window, &ids, &[3]);
    assert_eq!(window.move_group(second, 0), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(d) (a b c) [e]");
    assert_eq!(group_ids(&window), [second, group]);
    assert_eq!(window.move_group(group, 2), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(d) [e] (a b c)");
}

#[test]
fn the_active_tab_stays_the_same_tab_wherever_a_group_moves() {
    // Every place of a group of three tabs that starts at the third one, with
    // every tab active: before the group, in it, among the tabs that it
    // passes and after them.
    let tabs = ["a", "b", "c", "d", "e", "f", "g", "h"];
    for to in 0..=5 {
        for active in 0..tabs.len() {
            let (mut window, ids) = window(&tabs);
            let group = grouped(&mut window, &ids, &[2, 3, 4]);
            let _ = window.activate(ids[active]);
            assert_eq!(window.move_group(group, to), Ok(()));
            check(&window);
            assert_eq!(window.active().id(), ids[active]);
            let mut expected = tabs.to_vec();
            let block: Vec<&str> = expected.drain(2..5).collect();
            expected.splice(to..to, block);
            assert_eq!(names(&window), expected);
            assert_eq!(window.group_range(group), Some(to..to + 3));
        }
    }
}

#[test]
fn a_group_cannot_split_another_or_go_past_the_last_tab() {
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let first = grouped(&mut window, &ids, &[0, 1]);
    let second = grouped(&mut window, &ids, &[2, 3]);
    let refusals = [
        (
            1,
            Error::SplitsGroup {
                index: 1,
                group: second,
            },
        ),
        (4, Error::GroupOutOfRange { index: 4, last: 3 }),
        (9, Error::GroupOutOfRange { index: 9, last: 3 }),
    ];
    for (to, error) in refusals {
        assert_eq!(window.move_group(first, to), Err(error));
        check(&window);
        assert_eq!(layout(&window), "([a] b) (c d) e");
    }
    // Next to the other group, or at the end, it can go.
    assert_eq!(window.move_group(first, 2), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(c d) ([a] b) e");
    assert_eq!(window.move_group(first, 3), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "(c d) e ([a] b)");
}

#[test]
fn the_last_tab_of_a_group_takes_it_away_when_it_closes() {
    // CloseTabDeletesGroup, in Chrome.
    let (mut window, ids) = window(&["a", "b"]);
    let group = grouped(&mut window, &ids, &[1]);
    assert_eq!(window.close(ids[1]), removed("b", None));
    check(&window);
    assert_eq!(window.group(group), None);
    assert!(window.groups().is_empty());
}

#[test]
fn closing_the_active_tab_activates_another_tab_of_its_group() {
    // CloseGroupedTabShiftsSelectionWithinGroup, in Chrome: the one on its
    // right, then the one on its left, before a tab out of the group.
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    grouped(&mut window, &ids, &[0, 1, 2]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    assert_eq!(window.close(ids[1]), removed("b", Some(ids[2])));
    check(&window);
    assert_eq!(layout(&window), "(a [c]) d");
    assert_eq!(window.close(ids[2]), removed("c", Some(ids[0])));
    check(&window);
    assert_eq!(layout(&window), "([a]) d");
    // The last tab of its group: the one on its right.
    assert_eq!(window.close(ids[0]), removed("a", Some(ids[3])));
    check(&window);
    assert_eq!(layout(&window), "[d]");
}

#[test]
fn closing_the_active_tab_skips_the_tabs_that_the_bar_hides() {
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let group = grouped(&mut window, &ids, &[2, 3]);
    window.collapse_group(group).unwrap();
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    assert_eq!(layout(&window), "a [b] {c d} e");
    assert_eq!(window.close(ids[1]), removed("b", Some(ids[4])));
    check(&window);
    assert_eq!(layout(&window), "a {c d} [e]");
    // On the left, if there is none on the right.
    assert_eq!(window.close(ids[4]), removed("e", Some(ids[0])));
    check(&window);
    assert_eq!(layout(&window), "[a] {c d}");
}

#[test]
fn closing_the_active_tab_when_the_bar_hides_all_the_others_activates_a_hidden_one() {
    {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        let first = grouped(&mut window, &ids, &[0, 1]);
        let second = grouped(&mut window, &ids, &[3, 4]);
        window.collapse_group(first).unwrap();
        window.collapse_group(second).unwrap();
        assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
        assert_eq!(layout(&window), "{a b} [c] {d e}");
        assert_eq!(window.close(ids[2]), removed("c", Some(ids[3])));
        check(&window);
        // It is shown, next to its group, which stays collapsed.
        assert_eq!(layout(&window), "{a b} {[d] e}");
        assert!(window.is_in_bar(ids[3]));
        assert!(!window.is_in_bar(ids[4]));
    }
    // The one on its left, if it was the last one.
    let (mut window, ids) = window(&["a", "b", "c"]);
    let group = grouped(&mut window, &ids, &[0, 1]);
    window.collapse_group(group).unwrap();
    assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
    assert_eq!(layout(&window), "{a b} [c]");
    assert_eq!(window.close(ids[2]), removed("c", Some(ids[1])));
    check(&window);
    assert_eq!(layout(&window), "{a [b]}");
}

#[test]
fn closing_a_group_closes_its_tabs_and_activates_the_nearest_tab_shown() {
    {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        let group = grouped(&mut window, &ids, &[1, 2]);
        assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
        assert_eq!(
            window.close_group(group),
            Ok(GroupClose::Removed(Closed {
                contents: vec!["b", "c"],
                activated: Some(ids[3]),
            }))
        );
        check(&window);
        assert_eq!(layout(&window), "a [d]");
        assert_eq!(window.group(group), None);
    }
    // On its left, if the bar hides the tabs on its right.
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    let hidden = grouped(&mut window, &ids, &[3]);
    window.collapse_group(hidden).unwrap();
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    assert_eq!(
        window.close_group(group),
        Ok(GroupClose::Removed(Closed {
            contents: vec!["b", "c"],
            activated: Some(ids[0]),
        }))
    );
    check(&window);
    assert_eq!(layout(&window), "[a] {d}");
}

#[test]
fn closing_a_group_when_the_bar_hides_all_the_other_tabs_activates_a_hidden_one() {
    // The one on its right, which the bar shows then next to its group.
    {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        let first = grouped(&mut window, &ids, &[0]);
        let group = grouped(&mut window, &ids, &[1, 2]);
        let last = grouped(&mut window, &ids, &[3]);
        window.collapse_group(first).unwrap();
        window.collapse_group(last).unwrap();
        assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
        assert_eq!(layout(&window), "{a} ([b] c) {d}");
        assert_eq!(
            window.close_group(group),
            Ok(GroupClose::Removed(Closed {
                contents: vec!["b", "c"],
                activated: Some(ids[3]),
            }))
        );
        check(&window);
        assert_eq!(layout(&window), "{a} {[d]}");
    }
    // At the end, the one on its left.
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let first = grouped(&mut window, &ids, &[0, 1]);
    let group = grouped(&mut window, &ids, &[2, 3]);
    window.collapse_group(first).unwrap();
    assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
    assert_eq!(layout(&window), "{a b} ([c] d)");
    assert_eq!(
        window.close_group(group),
        Ok(GroupClose::Removed(Closed {
            contents: vec!["c", "d"],
            activated: Some(ids[1]),
        }))
    );
    check(&window);
    assert_eq!(layout(&window), "{a [b]}");
}

#[test]
fn closing_a_group_without_the_active_tab_keeps_it() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[0, 1]);
    assert_eq!(window.activate(ids[3]), Ok(switched(ids[0], ids[3])));
    assert_eq!(
        window.close_group(group),
        Ok(GroupClose::Removed(Closed {
            contents: vec!["a", "b"],
            activated: None,
        }))
    );
    check(&window);
    assert_eq!(layout(&window), "c [d]");
    assert_eq!(window.active_index(), 1);
}

#[test]
fn a_group_with_all_the_tabs_does_not_close() {
    let (mut window, ids) = window(&["a", "b"]);
    let group = grouped(&mut window, &ids, &[0, 1]);
    assert_eq!(window.close_group(group), Ok(GroupClose::AllTabs));
    check(&window);
    assert_eq!(layout(&window), "([a] b)");
}

#[test]
fn closing_several_tabs_takes_away_the_groups_without_tabs() {
    {
        let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
        let first = grouped(&mut window, &ids, &[0, 1]);
        let second = grouped(&mut window, &ids, &[3, 4]);
        assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
        assert_eq!(
            window.close_others(ids[3]),
            removed_tabs(vec!["a", "b", "c", "e"], Some(ids[3]))
        );
        check(&window);
        assert_eq!(layout(&window), "([d])");
        assert_eq!(group_ids(&window), [second]);
        assert_eq!(window.group(first), None);
    }
    let (mut window, ids) = window(&["a", "b", "c", "d", "e", "f"]);
    let first = grouped(&mut window, &ids, &[0, 1]);
    let second = grouped(&mut window, &ids, &[2, 3, 4]);
    assert_eq!(window.activate(ids[3]), Ok(switched(ids[0], ids[3])));
    assert_eq!(
        window.close_to_the_right(ids[2]),
        removed_tabs(vec!["d", "e", "f"], Some(ids[2]))
    );
    check(&window);
    assert_eq!(layout(&window), "(a b) ([c])");
    assert_eq!(group_ids(&window), [first, second]);
    assert_eq!(
        window.close_to_the_right(ids[1]),
        removed_tabs(vec!["c"], Some(ids[1]))
    );
    check(&window);
    assert_eq!(layout(&window), "(a [b])");
    assert_eq!(group_ids(&window), [first]);
}

#[test]
fn a_collapsed_group_hides_its_tabs_but_the_active_one() {
    let (mut window, ids) = window(&["a", "b", "c", "d", "e"]);
    let group = grouped(&mut window, &ids, &[1, 2, 3]);
    assert_eq!(window.activate(ids[2]), Ok(switched(ids[0], ids[2])));
    // As Firefox does, the active tab does not change, and the bar shows it
    // next to its group.
    assert_eq!(window.collapse_group(group), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "a {b [c] d} e");
    assert!(window.group(group).unwrap().is_collapsed());
    let shown: Vec<bool> = ids.iter().map(|id| window.is_in_bar(*id)).collect();
    assert_eq!(shown, [true, false, true, false, true]);
    // In the order of the bar, for Ctrl+1…8 and Ctrl+9 (subphase 6.2).
    let in_bar: Vec<&str> = window.tabs_in_bar().map(|tab| *tab.content()).collect();
    assert_eq!(in_bar, ["a", "c", "e"]);
    // When another tab is active, the bar hides it too.
    assert_eq!(window.activate(ids[0]), Ok(switched(ids[2], ids[0])));
    check(&window);
    assert!(!window.is_in_bar(ids[2]));
    // A hidden tab can be activated: the group stays collapsed.
    assert_eq!(window.activate(ids[3]), Ok(switched(ids[0], ids[3])));
    check(&window);
    assert_eq!(layout(&window), "a {b c [d]} e");
    assert!(window.is_in_bar(ids[3]));
    assert_eq!(window.expand_group(group), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "a (b c [d]) e");
    assert!(window.is_in_bar(ids[1]));
    // A tab that is not in the window is not in its bar.
    assert!(!window.is_in_bar(TabId::from_raw(0)));
}

#[test]
fn next_and_previous_skip_the_tabs_that_the_bar_hides() {
    {
        let (mut window, ids) = window(&["a", "b", "c", "d"]);
        let group = grouped(&mut window, &ids, &[1, 2]);
        window.collapse_group(group).unwrap();
        assert_eq!(layout(&window), "[a] {b c} d");
        let steps = [(true, 0, 3), (true, 3, 0), (false, 0, 3), (false, 3, 0)];
        for (next, from, to) in steps {
            let switch = if next {
                window.activate_next()
            } else {
                window.activate_previous()
            };
            assert_eq!(switch, switched(ids[from], ids[to]));
            check(&window);
        }
        // From a tab of the collapsed group, to the next one that the bar
        // shows.
        assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
        assert_eq!(window.activate_next(), switched(ids[1], ids[3]));
        check(&window);
    }
    // If the bar hides all the others, nothing changes.
    let (mut window, ids) = window(&["a", "b", "c"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    window.collapse_group(group).unwrap();
    assert_eq!(window.activate_next(), None);
    assert_eq!(window.activate_previous(), None);
    check(&window);
    assert_eq!(layout(&window), "[a] {b c}");
}

#[test]
fn a_group_can_change_its_name_and_its_colour() {
    let (mut window, ids) = window(&["a", "b"]);
    let group = grouped(&mut window, &ids, &[0]);
    assert_eq!(window.rename_group(group, "logs"), Ok(()));
    check(&window);
    assert_eq!(window.group(group).unwrap().name(), "logs");
    assert_eq!(window.rename_group(group, String::new()), Ok(()));
    assert_eq!(window.group(group).unwrap().name(), "");
    assert_eq!(window.recolor_group(group, GroupColor::Red), Ok(()));
    check(&window);
    assert_eq!(color(&window, group), GroupColor::Red);
    // Its colour counts for the next group.
    let next = window.new_group(ids[1]).unwrap();
    assert_eq!(color(&window, next), GroupColor::Blue);
}

#[test]
fn a_tab_opened_after_another_goes_right_after_it_in_its_group() {
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    let e = window.open_after(ids[1], "e").unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] (b e c) d");
    assert_eq!(window.index_of(e), Some(2));
    // After the last tab of the group, too.
    window.open_after(ids[2], "f").unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] (b e c f) d");
    // Without a group, out of the groups.
    window.open_after(ids[0], "g").unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] g (b e c f) d");
    window.open_after(ids[3], "h").unwrap();
    check(&window);
    assert_eq!(layout(&window), "[a] g (b e c f) d h");
    assert_eq!(window.group_range(group), Some(2..6));
    // The active tab on its right stays the same tab.
    assert_eq!(window.activate(ids[3]), Ok(switched(ids[0], ids[3])));
    window.open_after(ids[0], "i").unwrap();
    check(&window);
    assert_eq!(layout(&window), "a i g (b e c f) [d] h");
}

#[test]
fn a_tab_opened_in_a_collapsed_group_expands_it() {
    // As Firefox does, so that the bar shows the new tab.
    let (mut window, ids) = window(&["a", "b", "c", "d"]);
    let group = grouped(&mut window, &ids, &[1, 2]);
    assert_eq!(window.activate(ids[1]), Ok(switched(ids[0], ids[1])));
    assert_eq!(window.collapse_group(group), Ok(()));
    assert_eq!(layout(&window), "a {[b] c} d");
    let e = window.open_after(ids[1], "e").unwrap();
    check(&window);
    assert_eq!(layout(&window), "a ([b] e c) d");
    assert!(window.is_in_bar(e));
    // A tab that goes into a collapsed group without being new does not
    // expand it.
    assert_eq!(window.collapse_group(group), Ok(()));
    assert_eq!(window.add_to_group(ids[3], group), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "a {[b] e c d}");
    assert_eq!(window.move_tab(ids[0], 2), Ok(()));
    check(&window);
    assert_eq!(layout(&window), "{[b] e a c d}");
    // After a tab that the bar hides, too, with a content made knowing its
    // tab.
    assert!(!window.is_in_bar(ids[3]));
    let f = window
        .try_open_after_with(ids[3], |_| Ok::<_, ()>("f"))
        .unwrap()
        .unwrap();
    check(&window);
    assert_eq!(layout(&window), "([b] e a c d f)");
    assert!(window.is_in_bar(f));
}

#[test]
fn a_tab_opened_after_another_can_know_its_identifier() {
    let mut window = Window::try_new_with(Ok::<_, ()>).unwrap();
    let first = window.active().id();
    let group = window.new_group(first).unwrap();
    let second = window
        .try_open_after_with(first, Ok::<_, ()>)
        .unwrap()
        .unwrap();
    check(&window);
    assert_eq!(names(&window), [first, second]);
    assert_eq!(window.tabs()[1].group(), Some(group));
    // A content that cannot be made opens nothing.
    assert_eq!(
        window.try_open_after_with(first, |_| Err("no session")),
        Ok(Err("no session"))
    );
    check(&window);
    assert_eq!(names(&window), [first, second]);
    // After a tab that is not there, the content is not made.
    let gone = TabId::from_raw(0);
    let mut made = false;
    assert_eq!(
        window.try_open_after_with(gone, |id| {
            made = true;
            Ok::<_, ()>(id)
        }),
        Err(Error::NoSuchTab(gone))
    );
    assert!(!made);
    assert_eq!(window.open_after(gone, gone), Err(Error::NoSuchTab(gone)));
    check(&window);
    assert_eq!(names(&window), [first, second]);
}

#[test]
fn a_group_or_a_tab_that_is_not_there_is_refused() {
    let (mut window, ids) = window(&["a", "b", "c"]);
    let gone = grouped(&mut window, &ids, &[1]);
    assert_eq!(window.ungroup(gone), Ok(()));
    let group = grouped(&mut window, &ids, &[2]);
    let mut other = Window::new("x");
    let foreign = other.new_group(other.active().id()).unwrap();
    for absent in [gone, foreign] {
        let refused = Err(Error::NoSuchGroup(absent));
        assert_eq!(window.add_to_group(ids[0], absent), refused);
        assert_eq!(window.ungroup(absent), refused);
        assert_eq!(window.close_group(absent), Err(Error::NoSuchGroup(absent)));
        assert_eq!(window.rename_group(absent, "x"), refused);
        assert_eq!(window.recolor_group(absent, GroupColor::Red), refused);
        assert_eq!(window.collapse_group(absent), refused);
        assert_eq!(window.expand_group(absent), refused);
        assert_eq!(window.move_group(absent, 0), refused);
        assert_eq!(window.group(absent), None);
        assert_eq!(window.group_range(absent), None);
        check(&window);
        assert_eq!(layout(&window), "[a] b (c)");
    }
    assert_eq!(window.close(ids[1]), removed("b", None));
    let closed = Err(Error::NoSuchTab(ids[1]));
    assert_eq!(window.new_group(ids[1]), Err(Error::NoSuchTab(ids[1])));
    assert_eq!(window.add_to_group(ids[1], group), closed);
    assert_eq!(window.remove_from_group(ids[1]), closed);
    assert!(!window.is_in_bar(ids[1]));
    check(&window);
    assert_eq!(layout(&window), "[a] (c)");
}

#[test]
fn group_identifiers_never_repeat() {
    let (mut window, ids) = window(&["a", "b"]);
    let mut seen = HashSet::new();
    for _ in 0..3 {
        let group = window.new_group(ids[0]).unwrap();
        assert!(seen.insert(group));
        assert_eq!(window.ungroup(group), Ok(()));
    }
    let mut other = Window::new("x");
    assert!(seen.insert(other.new_group(other.active().id()).unwrap()));
    assert!(seen.insert(window.new_group(ids[1]).unwrap()));
    assert_eq!(seen.len(), 5);
    // Their numbers, which a message could carry, are different too.
    let numbers: HashSet<u64> = seen.iter().map(|group| group.get()).collect();
    assert_eq!(numbers.len(), 5);
}

#[test]
fn the_colours_have_names() {
    // In the order of the palette, which is the one of Chrome.
    let names: Vec<&str> = GroupColor::ALL.iter().map(|color| color.name()).collect();
    assert_eq!(
        names,
        [
            "blue", "purple", "pink", "red", "orange", "yellow", "green", "cyan"
        ]
    );
    for color in GroupColor::ALL {
        assert_eq!(GroupColor::from_name(color.name()), Some(color));
        assert_eq!(
            GroupColor::from_name(&color.name().to_uppercase()),
            Some(color)
        );
    }
    assert_eq!(GroupColor::from_name("grey"), None);
    assert_eq!(GroupColor::from_name(""), None);
}

// A window made at once, as a restored session (subphase 7.2).

/// A group of a window made at once.
fn restored(name: &str, color: GroupColor, collapsed: bool) -> RestoredGroup {
    RestoredGroup {
        name: name.to_owned(),
        color,
        collapsed,
    }
}

/// The tabs that the bar shows, in its order.
fn in_bar(window: &Window<&'static str>) -> Vec<&'static str> {
    window.tabs_in_bar().map(|tab| *tab.content()).collect()
}

#[test]
fn a_window_made_at_once_has_its_tabs_its_groups_and_its_active_tab() {
    let tabs = vec![
        ("a", None),
        ("b", Some(0)),
        ("c", Some(0)),
        ("d", None),
        ("e", Some(1)),
        ("f", Some(1)),
    ];
    let groups = vec![
        restored("web", GroupColor::Blue, false),
        restored("", GroupColor::Red, true),
    ];
    let window = Window::restore(tabs, groups, 3).unwrap();
    check(&window);
    assert_eq!(layout(&window), "a (b c) [d] {e f}");
    let looks: Vec<(&str, GroupColor, bool)> = window
        .groups()
        .iter()
        .map(|group| (group.name(), group.color(), group.is_collapsed()))
        .collect();
    assert_eq!(
        looks,
        [
            ("web", GroupColor::Blue, false),
            ("", GroupColor::Red, true)
        ]
    );
    // The bar hides the tabs of the collapsed group.
    assert_eq!(in_bar(&window), ["a", "b", "c", "d"]);
    // Its identifiers are new: no other window has them.
    let mut seen: HashSet<TabId> = window.tabs().iter().map(Tab::id).collect();
    assert!(seen.insert(Window::new("x").active().id()));
    let mut groups: HashSet<GroupId> = group_ids(&window).into_iter().collect();
    let mut other = Window::new("x");
    assert!(groups.insert(other.new_group(other.active().id()).unwrap()));
    // One tab, outside the groups.
    let single = Window::restore(vec![("a", None)], Vec::new(), 0).unwrap();
    check(&single);
    assert_eq!(layout(&single), "[a]");
}

#[test]
fn the_active_tab_of_a_window_made_at_once_can_be_in_a_collapsed_group() {
    let tabs = vec![("a", None), ("b", Some(0)), ("c", Some(0)), ("d", Some(0))];
    let groups = vec![restored("build", GroupColor::Green, true)];
    let window = Window::restore(tabs, groups, 2).unwrap();
    check(&window);
    assert_eq!(layout(&window), "a {b [c] d}");
    assert_eq!(in_bar(&window), ["a", "c"]);
}

#[test]
fn a_window_made_at_once_refuses_what_would_break_its_rules() {
    let blue = || restored("", GroupColor::Blue, false);
    let red = || restored("", GroupColor::Red, false);
    let made = |tabs: Vec<(&'static str, Option<usize>)>, groups, active| {
        Window::restore(tabs, groups, active).map(|window| layout(&window))
    };
    // No tabs, or the active one past the last one.
    assert_eq!(
        made(Vec::new(), Vec::new(), 0),
        Err(Error::OutOfRange { index: 0, count: 0 })
    );
    assert_eq!(
        made(vec![("a", None), ("b", None)], Vec::new(), 2),
        Err(Error::OutOfRange { index: 2, count: 2 })
    );
    // A group that is not there.
    assert_eq!(
        made(vec![("a", None), ("b", Some(0))], Vec::new(), 0),
        Err(Error::WrongGroup { index: 1 })
    );
    assert_eq!(
        made(vec![("a", Some(1))], vec![blue()], 0),
        Err(Error::WrongGroup { index: 0 })
    );
    // The tabs of a group apart, by a tab outside the groups or of another
    // group.
    assert_eq!(
        made(
            vec![("a", Some(0)), ("b", None), ("c", Some(0))],
            vec![blue()],
            0
        ),
        Err(Error::WrongGroup { index: 2 })
    );
    assert_eq!(
        made(
            vec![("a", Some(0)), ("b", Some(1)), ("c", Some(0))],
            vec![blue(), red()],
            0
        ),
        Err(Error::WrongGroup { index: 2 })
    );
    // The groups out of the order of their first tabs.
    assert_eq!(
        made(vec![("a", Some(1)), ("b", Some(0))], vec![blue(), red()], 0),
        Err(Error::WrongGroup { index: 0 })
    );
    // A group without tabs.
    assert_eq!(
        made(vec![("a", Some(0))], vec![blue(), red()], 0),
        Err(Error::GroupWithoutTabs { group: 1 })
    );
    assert_eq!(
        made(vec![("a", None)], vec![blue()], 0),
        Err(Error::GroupWithoutTabs { group: 0 })
    );
    // And the same parts in an order that keeps the rules.
    assert_eq!(
        made(vec![("a", Some(0)), ("b", Some(1))], vec![blue(), red()], 1),
        Ok("(a) ([b])".to_owned())
    );
}

/// A change of the random test of the groups. Its numbers choose a tab, a
/// group, a position, a name or a colour among the ones that there are when
/// the change comes. Sometimes, they choose what is not there: the high
/// numbers, a tab that closed, or a group that went or that is of another
/// window, as any number does when there are no groups; and the positions,
/// one past the last one.
#[derive(Clone, Debug)]
enum Change {
    Open,
    OpenAfter(usize),
    Close(usize),
    CloseOthers(usize),
    CloseToTheRight(usize),
    Move(usize, usize),
    Activate(usize),
    Next,
    Previous,
    NewGroup(usize),
    AddToGroup(usize, usize),
    RemoveFromGroup(usize),
    Ungroup(usize),
    CloseGroup(usize),
    Rename(usize, usize),
    Recolor(usize, usize),
    Collapse(usize),
    Expand(usize),
    MoveGroup(usize, usize),
    /// A tab, a position and a group, or none for the numbers under 16: a
    /// tab put into a group by the bar (subphase 6.5).
    Place(usize, usize, usize),
}

fn change() -> impl Strategy<Value = Change> {
    let n = || 0usize..64;
    prop_oneof![
        4 => Just(Change::Open),
        2 => n().prop_map(Change::OpenAfter),
        3 => n().prop_map(Change::Close),
        1 => n().prop_map(Change::CloseOthers),
        1 => n().prop_map(Change::CloseToTheRight),
        4 => (n(), n()).prop_map(|(tab, to)| Change::Move(tab, to)),
        3 => n().prop_map(Change::Activate),
        2 => Just(Change::Next),
        2 => Just(Change::Previous),
        4 => n().prop_map(Change::NewGroup),
        4 => (n(), n()).prop_map(|(tab, group)| Change::AddToGroup(tab, group)),
        2 => n().prop_map(Change::RemoveFromGroup),
        1 => n().prop_map(Change::Ungroup),
        1 => n().prop_map(Change::CloseGroup),
        1 => (n(), n()).prop_map(|(group, name)| Change::Rename(group, name)),
        1 => (n(), n()).prop_map(|(group, color)| Change::Recolor(group, color)),
        3 => n().prop_map(Change::Collapse),
        2 => n().prop_map(Change::Expand),
        3 => (n(), n()).prop_map(|(group, to)| Change::MoveGroup(group, to)),
        3 => (n(), n(), n()).prop_map(|(tab, to, group)| Change::Place(tab, to, group)),
    ]
}

fn changes() -> impl Strategy<Value = Vec<Change>> {
    prop::collection::vec(change(), 1..80)
}

/// The names that the random test gives to the groups.
const GROUP_NAMES: [&str; 4] = ["", "logs", "build", "two words"];

/// The window of the random test of the groups as plain data, changed by
/// the rules written in the simplest way, removing from a list and inserting
/// in it.
struct Plain {
    /// The tabs, from left to right: their contents and their groups.
    tabs: Vec<(u32, Option<GroupId>)>,
    /// The content of the active tab.
    active: u32,
    /// The name and the colour of each group, and whether it is collapsed.
    groups: HashMap<GroupId, (String, GroupColor, bool)>,
}

impl Plain {
    fn position(&self, tab: u32) -> usize {
        self.tabs
            .iter()
            .position(|(content, _)| *content == tab)
            .unwrap()
    }

    fn group_at(&self, index: usize) -> Option<GroupId> {
        self.tabs.get(index).and_then(|(_, group)| *group)
    }

    fn range(&self, group: GroupId) -> Range<usize> {
        let start = self
            .tabs
            .iter()
            .position(|(_, of)| *of == Some(group))
            .unwrap();
        let end = self
            .tabs
            .iter()
            .rposition(|(_, of)| *of == Some(group))
            .unwrap()
            + 1;
        start..end
    }

    fn size(&self, group: GroupId) -> usize {
        self.tabs
            .iter()
            .filter(|(_, of)| *of == Some(group))
            .count()
    }

    fn collapsed(&self, index: usize) -> bool {
        self.group_at(index)
            .is_some_and(|group| self.groups[&group].2)
    }

    fn in_bar(&self, index: usize) -> bool {
        self.tabs[index].0 == self.active || !self.collapsed(index)
    }

    /// The groups, in the order of the bar.
    fn order(&self) -> Vec<GroupId> {
        let mut order = Vec::new();
        for (_, group) in &self.tabs {
            if let Some(group) = group
                && !order.contains(group)
            {
                order.push(*group);
            }
        }
        order
    }

    /// Lets go the groups without tabs, and answers them.
    fn tidy(&mut self) -> Vec<GroupId> {
        let tabs = &self.tabs;
        let gone: Vec<GroupId> = self
            .groups
            .keys()
            .copied()
            .filter(|group| !tabs.iter().any(|(_, of)| *of == Some(*group)))
            .collect();
        for group in &gone {
            self.groups.remove(group);
        }
        gone
    }

    /// The colour of a new group: the first of the palette among the least
    /// used.
    fn next_color(&self) -> GroupColor {
        GroupColor::ALL
            .into_iter()
            .min_by_key(|color| {
                self.groups
                    .values()
                    .filter(|(_, used, _)| used == color)
                    .count()
            })
            .unwrap()
    }

    /// The content of the tab that takes the place of the active one when
    /// the tabs of `block`, which has it, close.
    fn successor(&self, block: Range<usize>, seen: &mut HashSet<&'static str>) -> u32 {
        if let Some(group) = self.tabs[block.start].1 {
            if self.group_at(block.end) == Some(group) {
                seen.insert("a sibling on the right");
                return self.tabs[block.end].0;
            }
            if block.start > 0 && self.group_at(block.start - 1) == Some(group) {
                seen.insert("a sibling on the left");
                return self.tabs[block.start - 1].0;
            }
        }
        for index in block.end..self.tabs.len() {
            if !self.collapsed(index) {
                if index > block.end {
                    seen.insert("a shown tab after hidden ones");
                }
                return self.tabs[index].0;
            }
        }
        for index in (0..block.start).rev() {
            if !self.collapsed(index) {
                seen.insert("a shown tab on the left");
                return self.tabs[index].0;
            }
        }
        if block.end < self.tabs.len() {
            seen.insert("a hidden tab on the right, as none is shown");
            self.tabs[block.end].0
        } else {
            seen.insert("a hidden tab on the left, as none is shown");
            self.tabs[block.start - 1].0
        }
    }

    /// The group of the tab at `from` when it moves to `to`.
    fn group_after_move(
        &self,
        from: usize,
        to: usize,
        seen: &mut HashSet<&'static str>,
    ) -> Option<GroupId> {
        let own = self.tabs[from].1;
        if from == to {
            return own;
        }
        let (left, right) = if to > from {
            (self.group_at(to), self.group_at(to + 1))
        } else if to > 0 {
            (self.group_at(to - 1), self.group_at(to))
        } else {
            (None, self.group_at(to))
        };
        if own == left || own == right {
            own
        } else if left.is_some() && left == right {
            seen.insert("a moved tab goes into a group");
            left
        } else if let Some(group) = own
            && self.size(group) > 1
        {
            seen.insert("a moved tab leaves its group");
            None
        } else {
            if own.is_some() {
                seen.insert("a moved tab takes its group");
            }
            own
        }
    }

    /// Whether the window has the same tabs, groups and active tab.
    fn compare(&self, window: &Window<u32>) -> Result<(), TestCaseError> {
        let tabs: Vec<(u32, Option<GroupId>)> = window
            .tabs()
            .iter()
            .map(|tab| (*tab.content(), tab.group()))
            .collect();
        prop_assert_eq!(&tabs, &self.tabs);
        prop_assert_eq!(*window.active().content(), self.active);
        let groups: Vec<(GroupId, String, GroupColor, bool)> = window
            .groups()
            .iter()
            .map(|group| {
                (
                    group.id(),
                    group.name().to_owned(),
                    group.color(),
                    group.is_collapsed(),
                )
            })
            .collect();
        let expected: Vec<(GroupId, String, GroupColor, bool)> = self
            .order()
            .into_iter()
            .map(|group| {
                let (name, color, collapsed) = &self.groups[&group];
                (group, name.clone(), *color, *collapsed)
            })
            .collect();
        prop_assert_eq!(groups, expected);
        prop_assert_eq!(self.groups.len(), window.groups().len());
        for (index, tab) in window.tabs().iter().enumerate() {
            prop_assert_eq!(window.is_in_bar(tab.id()), self.in_bar(index));
        }
        Ok(())
    }
}

/// A tab that is not there, sometimes, for the high numbers.
fn gone_tab(gone: &[TabId], n: usize) -> Option<TabId> {
    (n >= 60 && !gone.is_empty()).then(|| gone[n % gone.len()])
}

/// A group of the plain window, or, for the high numbers or without groups,
/// one that is not there.
fn pick_group(plain: &Plain, gone: &[GroupId], n: usize) -> Result<GroupId, GroupId> {
    let order = plain.order();
    if n >= 56 || order.is_empty() {
        Err(gone[n % gone.len()])
    } else {
        Ok(order[n % order.len()])
    }
}

/// Makes the `changes` in a window and in its plain list, and checks after
/// each one that the window keeps its rules and matches the list. `seen`
/// gathers the rare cases that the changes reached.
fn run_changes(changes: &[Change], seen: &mut HashSet<&'static str>) -> Result<(), TestCaseError> {
    let mut other = Window::new(0_u32);
    let foreign = other.new_group(other.active().id()).unwrap();
    let mut window = Window::new(0_u32);
    let mut plain = Plain {
        tabs: vec![(0, None)],
        active: 0,
        groups: HashMap::new(),
    };
    let mut ids = HashMap::from([(0_u32, window.active().id())]);
    let mut gone_tabs: Vec<TabId> = Vec::new();
    let mut gone_groups: Vec<GroupId> = vec![foreign];
    let mut last = 0_u32;
    for change in changes {
        let count = plain.tabs.len();
        match *change {
            Change::Open => {
                last += 1;
                ids.insert(last, window.open(last));
                plain.tabs.push((last, None));
            }
            Change::OpenAfter(n) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(
                        window.open_after(gone, last + 1),
                        Err(Error::NoSuchTab(gone))
                    );
                    seen.insert("a tab that is not there");
                } else {
                    let index = n % count;
                    let (after, group) = plain.tabs[index];
                    last += 1;
                    let id = if n % 2 == 0 {
                        window.open_after(ids[&after], last).unwrap()
                    } else {
                        window
                            .try_open_after_with(ids[&after], |_| Ok::<_, ()>(last))
                            .unwrap()
                            .unwrap()
                    };
                    if let Some(group) = group {
                        seen.insert("a tab opened in a group");
                        if plain.groups[&group].2 {
                            seen.insert("a tab opened in a collapsed group");
                            plain.groups.entry(group).and_modify(|data| data.2 = false);
                        }
                    }
                    ids.insert(last, id);
                    plain.tabs.insert(index + 1, (last, group));
                }
            }
            Change::Close(n) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(window.close(gone), Err(Error::NoSuchTab(gone)));
                } else {
                    let index = n % count;
                    let tab = plain.tabs[index].0;
                    let answer = window.close(ids[&tab]);
                    if count == 1 {
                        prop_assert_eq!(answer, Ok(Close::LastTab));
                    } else {
                        let next =
                            (tab == plain.active).then(|| plain.successor(index..index + 1, seen));
                        plain.tabs.remove(index);
                        gone_groups.extend(plain.tidy());
                        if let Some(next) = next {
                            plain.active = next;
                        }
                        prop_assert_eq!(answer, removed(tab, next.map(|next| ids[&next])));
                        gone_tabs.push(ids[&tab]);
                    }
                }
            }
            Change::CloseOthers(n) => {
                let keep = plain.tabs[n % count].0;
                let answer = window.close_others(ids[&keep]);
                let others: Vec<u32> = plain
                    .tabs
                    .iter()
                    .map(|(tab, _)| *tab)
                    .filter(|tab| *tab != keep)
                    .collect();
                let activated = (plain.active != keep).then(|| ids[&keep]);
                prop_assert_eq!(answer, removed_tabs(others.clone(), activated));
                closed_ids(&mut gone_tabs, &ids, &others);
                plain.tabs.retain(|(tab, _)| *tab == keep);
                plain.active = keep;
                gone_groups.extend(plain.tidy());
            }
            Change::CloseToTheRight(n) => {
                let index = n % count;
                let answer = window.close_to_the_right(ids[&plain.tabs[index].0]);
                let right: Vec<u32> = plain
                    .tabs
                    .split_off(index + 1)
                    .into_iter()
                    .map(|(tab, _)| tab)
                    .collect();
                let activated = right.contains(&plain.active).then(|| {
                    plain.active = plain.tabs[index].0;
                    ids[&plain.active]
                });
                prop_assert_eq!(answer, removed_tabs(right.clone(), activated));
                closed_ids(&mut gone_tabs, &ids, &right);
                gone_groups.extend(plain.tidy());
            }
            Change::Move(n, m) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(window.move_tab(gone, 0), Err(Error::NoSuchTab(gone)));
                } else {
                    let (index, to) = (n % count, m % (count + 1));
                    let tab = plain.tabs[index].0;
                    let answer = window.move_tab(ids[&tab], to);
                    if to == count {
                        prop_assert_eq!(answer, Err(Error::OutOfRange { index: to, count }));
                    } else {
                        prop_assert_eq!(answer, Ok(()));
                        let group = plain.group_after_move(index, to, seen);
                        plain.tabs.remove(index);
                        plain.tabs.insert(to, (tab, group));
                        gone_groups.extend(plain.tidy());
                    }
                }
            }
            Change::Activate(n) => {
                let index = n % count;
                let target = plain.tabs[index].0;
                let switch = (target != plain.active).then(|| Switch {
                    from: ids[&plain.active],
                    to: ids[&target],
                });
                if !plain.in_bar(index) {
                    seen.insert("a hidden tab activated");
                }
                prop_assert_eq!(window.activate(ids[&target]), Ok(switch));
                plain.active = target;
            }
            Change::Next | Change::Previous => {
                let position = plain.position(plain.active);
                let next = matches!(change, Change::Next);
                let target = (1..count)
                    .map(|step| {
                        if next {
                            (position + step) % count
                        } else {
                            (position + count - step) % count
                        }
                    })
                    .find(|index| plain.in_bar(*index));
                if target.is_some_and(|index| {
                    index != (position + if next { 1 } else { count - 1 }) % count
                }) {
                    seen.insert("next or previous skips hidden tabs");
                }
                let answer = if next {
                    window.activate_next()
                } else {
                    window.activate_previous()
                };
                let switch = target.map(|index| Switch {
                    from: ids[&plain.active],
                    to: ids[&plain.tabs[index].0],
                });
                prop_assert_eq!(answer, switch);
                if let Some(index) = target {
                    plain.active = plain.tabs[index].0;
                }
            }
            Change::NewGroup(n) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(window.new_group(gone), Err(Error::NoSuchTab(gone)));
                } else {
                    let index = n % count;
                    let (tab, old) = plain.tabs[index];
                    let color = plain.next_color();
                    let to = old.map_or(index, |old| plain.range(old).end - 1);
                    if old.is_some_and(|old| plain.size(old) > 1) {
                        seen.insert("a new group out of another");
                    }
                    let group = window.new_group(ids[&tab]).unwrap();
                    prop_assert!(
                        !plain.groups.contains_key(&group) && !gone_groups.contains(&group)
                    );
                    plain.groups.insert(group, (String::new(), color, false));
                    plain.tabs.remove(index);
                    plain.tabs.insert(to, (tab, Some(group)));
                    gone_groups.extend(plain.tidy());
                }
            }
            Change::AddToGroup(n, m) => {
                let tab = gone_tab(&gone_tabs, n).ok_or(plain.tabs[n % count].0);
                match (tab, pick_group(&plain, &gone_groups, m)) {
                    (Ok(gone), group) => {
                        let group = group.unwrap_or_else(|gone_group| gone_group);
                        prop_assert_eq!(
                            window.add_to_group(gone, group),
                            Err(Error::NoSuchTab(gone))
                        );
                    }
                    (Err(tab), Err(gone)) => {
                        prop_assert_eq!(
                            window.add_to_group(ids[&tab], gone),
                            Err(Error::NoSuchGroup(gone))
                        );
                        seen.insert("a group that is not there");
                    }
                    (Err(tab), Ok(group)) => {
                        prop_assert_eq!(window.add_to_group(ids[&tab], group), Ok(()));
                        let index = plain.position(tab);
                        if plain.tabs[index].1 != Some(group) {
                            let range = plain.range(group);
                            let to = if index < range.start {
                                seen.insert("a tab added from the left");
                                range.start - 1
                            } else {
                                seen.insert("a tab added from the right");
                                range.end
                            };
                            plain.tabs.remove(index);
                            plain.tabs.insert(to, (tab, Some(group)));
                            gone_groups.extend(plain.tidy());
                        }
                    }
                }
            }
            Change::RemoveFromGroup(n) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(window.remove_from_group(gone), Err(Error::NoSuchTab(gone)));
                } else {
                    let index = n % count;
                    let (tab, group) = plain.tabs[index];
                    prop_assert_eq!(window.remove_from_group(ids[&tab]), Ok(()));
                    if let Some(group) = group {
                        let range = plain.range(group);
                        let to = if index - range.start < range.len() / 2 {
                            seen.insert("a tab removed to the left");
                            range.start
                        } else {
                            seen.insert("a tab removed to the right");
                            range.end - 1
                        };
                        plain.tabs.remove(index);
                        plain.tabs.insert(to, (tab, None));
                        gone_groups.extend(plain.tidy());
                    }
                }
            }
            Change::Ungroup(m) => match pick_group(&plain, &gone_groups, m) {
                Err(gone) => prop_assert_eq!(window.ungroup(gone), Err(Error::NoSuchGroup(gone))),
                Ok(group) => {
                    prop_assert_eq!(window.ungroup(group), Ok(()));
                    for (_, of) in &mut plain.tabs {
                        if *of == Some(group) {
                            *of = None;
                        }
                    }
                    gone_groups.extend(plain.tidy());
                }
            },
            Change::CloseGroup(m) => match pick_group(&plain, &gone_groups, m) {
                Err(gone) => {
                    prop_assert_eq!(window.close_group(gone), Err(Error::NoSuchGroup(gone)))
                }
                Ok(group) => {
                    let range = plain.range(group);
                    let answer = window.close_group(group);
                    if range.len() == count {
                        prop_assert_eq!(answer, Ok(GroupClose::AllTabs));
                        seen.insert("a group with all the tabs");
                    } else {
                        let active = plain.position(plain.active);
                        let next = range
                            .contains(&active)
                            .then(|| plain.successor(range.clone(), seen));
                        let contents: Vec<u32> =
                            plain.tabs.drain(range).map(|(tab, _)| tab).collect();
                        if let Some(next) = next {
                            plain.active = next;
                        }
                        prop_assert_eq!(
                            answer,
                            Ok(GroupClose::Removed(Closed {
                                contents: contents.clone(),
                                activated: next.map(|next| ids[&next]),
                            }))
                        );
                        closed_ids(&mut gone_tabs, &ids, &contents);
                        gone_groups.extend(plain.tidy());
                    }
                }
            },
            Change::Rename(m, name) => {
                let name = GROUP_NAMES[name % GROUP_NAMES.len()];
                match pick_group(&plain, &gone_groups, m) {
                    Err(gone) => prop_assert_eq!(
                        window.rename_group(gone, name),
                        Err(Error::NoSuchGroup(gone))
                    ),
                    Ok(group) => {
                        prop_assert_eq!(window.rename_group(group, name), Ok(()));
                        plain
                            .groups
                            .entry(group)
                            .and_modify(|data| data.0 = name.to_owned());
                    }
                }
            }
            Change::Recolor(m, color) => {
                let color = GroupColor::ALL[color % GroupColor::ALL.len()];
                match pick_group(&plain, &gone_groups, m) {
                    Err(gone) => prop_assert_eq!(
                        window.recolor_group(gone, color),
                        Err(Error::NoSuchGroup(gone))
                    ),
                    Ok(group) => {
                        prop_assert_eq!(window.recolor_group(group, color), Ok(()));
                        plain.groups.entry(group).and_modify(|data| data.1 = color);
                    }
                }
            }
            Change::Collapse(m) | Change::Expand(m) => {
                let collapse = matches!(change, Change::Collapse(_));
                match pick_group(&plain, &gone_groups, m) {
                    Err(gone) => {
                        let answer = if collapse {
                            window.collapse_group(gone)
                        } else {
                            window.expand_group(gone)
                        };
                        prop_assert_eq!(answer, Err(Error::NoSuchGroup(gone)));
                    }
                    Ok(group) => {
                        let answer = if collapse {
                            window.collapse_group(group)
                        } else {
                            window.expand_group(group)
                        };
                        prop_assert_eq!(answer, Ok(()));
                        if collapse && plain.range(group).contains(&plain.position(plain.active)) {
                            seen.insert("the group of the active tab collapsed");
                        }
                        plain
                            .groups
                            .entry(group)
                            .and_modify(|data| data.2 = collapse);
                    }
                }
            }
            Change::MoveGroup(m, to) => match pick_group(&plain, &gone_groups, m) {
                Err(gone) => {
                    prop_assert_eq!(window.move_group(gone, 0), Err(Error::NoSuchGroup(gone)))
                }
                Ok(group) => {
                    let range = plain.range(group);
                    let last = count - range.len();
                    let to = to % (last + 2);
                    let answer = window.move_group(group, to);
                    let mut rest = plain.tabs.clone();
                    let block: Vec<(u32, Option<GroupId>)> = rest.drain(range.clone()).collect();
                    let before = to
                        .checked_sub(1)
                        .and_then(|place| rest.get(place))
                        .and_then(|(_, of)| *of);
                    let after = rest.get(to).and_then(|(_, of)| *of);
                    if to > last {
                        prop_assert_eq!(answer, Err(Error::GroupOutOfRange { index: to, last }));
                        seen.insert("a group past the last tab");
                    } else if to == range.start {
                        prop_assert_eq!(answer, Ok(()));
                    } else if let Some(other) = before
                        && before == after
                    {
                        prop_assert_eq!(
                            answer,
                            Err(Error::SplitsGroup {
                                index: to,
                                group: other
                            })
                        );
                        seen.insert("a group that would split another");
                    } else {
                        prop_assert_eq!(answer, Ok(()));
                        seen.insert("a group moved");
                        rest.splice(to..to, block);
                        plain.tabs = rest;
                    }
                }
            },
            Change::Place(n, m, g) => {
                if let Some(gone) = gone_tab(&gone_tabs, n) {
                    prop_assert_eq!(
                        window.move_tab_into(gone, 0, None),
                        Err(Error::NoSuchTab(gone))
                    );
                } else {
                    let (index, to) = (n % count, m % (count + 1));
                    let (tab, own) = plain.tabs[index];
                    // No group under 16; and from 16 on, any group of the
                    // window, the first one too, or one that is not there.
                    let (wanted, missing) = if g < 16 {
                        (None, false)
                    } else {
                        match pick_group(&plain, &gone_groups, g) {
                            Ok(group) => (Some(group), false),
                            Err(gone) => (Some(gone), true),
                        }
                    };
                    let answer = window.move_tab_into(ids[&tab], to, wanted);
                    let mut rest = plain.tabs.clone();
                    rest.remove(index);
                    let left = to
                        .checked_sub(1)
                        .and_then(|place| rest.get(place))
                        .and_then(|(_, of)| *of);
                    let right = rest.get(to).and_then(|(_, of)| *of);
                    if to == count {
                        prop_assert_eq!(answer, Err(Error::OutOfRange { index: to, count }));
                    } else if let (true, Some(gone)) = (missing, wanted) {
                        prop_assert_eq!(answer, Err(Error::NoSuchGroup(gone)));
                        seen.insert("a tab placed in a group that is not there");
                    } else if let Some(other) = left
                        && left == right
                        && wanted != left
                    {
                        prop_assert_eq!(
                            answer,
                            Err(Error::SplitsGroup {
                                index: to,
                                group: other
                            })
                        );
                        seen.insert("a tab placed inside another group");
                    } else if let Some(group) = wanted
                        && left != wanted
                        && right != wanted
                        && !(own == wanted && plain.size(group) == 1)
                    {
                        prop_assert_eq!(answer, Err(Error::ApartFromGroup { index: to, group }));
                        seen.insert("a tab placed apart from a group");
                    } else {
                        prop_assert_eq!(answer, Ok(()));
                        if wanted.is_some() && wanted != own && left != right {
                            seen.insert("a tab placed into a group at its edge");
                        }
                        if own.is_some() && wanted.is_none() {
                            seen.insert("a tab placed out of its group");
                        }
                        if own.is_some() && own == wanted && left != wanted && right != wanted {
                            seen.insert("a tab placed with its group");
                        }
                        rest.insert(to, (tab, wanted));
                        plain.tabs = rest;
                        gone_groups.extend(plain.tidy());
                    }
                }
            }
        }
        check(&window);
        plain.compare(&window)?;
        if plain.tabs.len() >= 10 {
            seen.insert("ten tabs");
        }
        if plain.order().len() >= 3 {
            seen.insert("three groups");
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_000))]

    /// Whatever changes come, the window keeps the rules of the groups, and
    /// matches, change by change, a plain list of its tabs and their groups
    /// changed by the same rules, written in the simplest way.
    #[test]
    fn random_changes_with_groups_keep_the_rules_and_match_a_plain_list(changes in changes()) {
        run_changes(&changes, &mut HashSet::new())?;
    }
}

#[test]
fn random_changes_with_groups_reach_the_rare_cases() {
    // The same changes as the random test, from a fixed seed, so that this
    // test can say which cases they reach.
    let mut runner = TestRunner::deterministic();
    let mut seen = HashSet::new();
    for _ in 0..500 {
        let changes = changes().new_tree(&mut runner).unwrap().current();
        run_changes(&changes, &mut seen).unwrap();
    }
    let expected = [
        "a tab that is not there",
        "a group that is not there",
        "a tab opened in a group",
        "a tab opened in a collapsed group",
        "a sibling on the right",
        "a sibling on the left",
        "a shown tab after hidden ones",
        "a shown tab on the left",
        "a hidden tab on the right, as none is shown",
        "a hidden tab on the left, as none is shown",
        "a moved tab goes into a group",
        "a moved tab leaves its group",
        "a moved tab takes its group",
        "a hidden tab activated",
        "next or previous skips hidden tabs",
        "a new group out of another",
        "a tab added from the left",
        "a tab added from the right",
        "a tab removed to the left",
        "a tab removed to the right",
        "a group with all the tabs",
        "the group of the active tab collapsed",
        "a group past the last tab",
        "a group that would split another",
        "a group moved",
        "a tab placed in a group that is not there",
        "a tab placed inside another group",
        "a tab placed apart from a group",
        "a tab placed into a group at its edge",
        "a tab placed out of its group",
        "a tab placed with its group",
        "ten tabs",
        "three groups",
    ];
    let missing: Vec<&str> = expected
        .into_iter()
        .filter(|case| !seen.contains(case))
        .collect();
    assert!(missing.is_empty(), "never reached: {missing:?}");
}
