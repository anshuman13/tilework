// Which rows of a list are picked, with the mouse and the keys as the system's own lists have it.
use std::collections::BTreeSet;

use gpui_kit::{KeyDownEvent, Keystroke, Modifiers};

/// The rows of a list that are picked, by their place. A click picks one row, ⌘ or Ctrl adds or drops one, and Shift
/// picks all from the last one clicked. The keys have a row of their own: [`key_down`](Self::key_down) moves it and picks it.
/// A place is one in the whole list, also when a page of it shows. Call [`moved`](Self::moved) when the rows get other places,
/// [`fit`](Self::fit) when rows go from the end, and [`clear`](Self::clear) when the list shows other things.
///
/// ```
/// # use gpui_kit::Modifiers;
/// # use tilework_gpui::Selection;
/// let mut photos = Selection::default();
/// photos.click(1, Modifiers::default());
/// photos.click(3, Modifiers::shift());
/// assert_eq!(photos.iter().collect::<Vec<_>>(), [1, 2, 3]);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    picked: BTreeSet<usize>,
    // Where Shift starts from.
    from: Option<usize>,
    // The row the keys are on.
    at: usize,
}

// The key that adds one row, and picks all with A: ⌘ on a Mac, Ctrl elsewhere.
fn more() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::command()
    } else {
        Modifiers::control()
    }
}

fn adds(keys: Modifiers) -> bool {
    more().is_subset_of(&keys)
}

impl Selection {
    /// A click on the row at `at` with these keys held, which `ClickEvent::modifiers` tells.
    pub fn click(&mut self, at: usize, keys: Modifiers) {
        self.at = at;
        match self.from {
            Some(from) if keys.shift => {
                if !adds(keys) {
                    self.picked.clear();
                }
                self.picked.extend(from.min(at)..=from.max(at));
            }
            _ if adds(keys) => self.toggle(at),
            _ => {
                self.picked = BTreeSet::from([at]);
                self.from = Some(at);
            }
        }
    }

    /// Adds the row, or drops it when it is picked: what its checkbox does.
    pub fn toggle(&mut self, at: usize) {
        if !self.picked.remove(&at) {
            self.picked.insert(at);
        }
        self.from = Some(at);
        self.at = at;
    }

    /// A key in a list of `n` rows, and whether it did something here. ↑, ↓, Home and End move to another row, Space picks
    /// that row or drops it, and Shift with one that moves picks all from the last one picked. ⌘A or Ctrl A picks all.
    /// Escape picks none, and is left for the dialog around the list when none is picked.
    ///
    /// ```
    /// # use gpui_kit::Keystroke;
    /// # use tilework_gpui::Selection;
    /// let mut photos = Selection::default();
    /// for key in ["down", "space", "shift-end"] {
    ///     photos.press(&Keystroke::parse(key).unwrap(), 4);
    /// }
    /// assert_eq!(photos.iter().collect::<Vec<_>>(), [1, 2, 3]);
    /// ```
    pub fn press(&mut self, key: &Keystroke, n: usize) -> bool {
        let (name, keys) = (key.key.as_str(), key.modifiers);
        if name == "escape" && !keys.modified() {
            let some = !self.is_empty();
            if some {
                self.clear();
            }
            return some;
        }
        if n == 0 {
            return false;
        }
        if name == "a" && keys == more() {
            self.fit(n);
            self.all(n);
            return true;
        }
        let shift = keys == Modifiers::shift();
        if keys.modified() && !shift {
            return false;
        }
        let at = self.at.min(n - 1);
        let to = match name {
            "down" => (at + 1).min(n - 1),
            "up" => at.saturating_sub(1),
            "home" => 0,
            "end" => n - 1,
            "space" if !shift => at,
            _ => return false,
        };
        self.fit(n);
        if name == "space" {
            self.toggle(at);
        } else if shift {
            self.from.get_or_insert(at);
            self.click(to, keys);
        }
        self.at = to;
        true
    }

    /// [`press`](Self::press) for the event of `on_key_down`. A held Space or Escape does nothing more, and a held arrow
    /// moves on.
    ///
    /// ```
    /// # use gpui_kit::*;
    /// # use tilework_gpui::Selection;
    /// # fn example(photos: &mut Selection, event: &KeyDownEvent, cx: &mut App) {
    /// if photos.key_down(event, 4) {
    ///     cx.stop_propagation();
    /// }
    /// # }
    /// ```
    pub fn key_down(&mut self, event: &KeyDownEvent, n: usize) -> bool {
        let (key, plain) = (&event.keystroke, !event.keystroke.modifiers.modified());
        match key.key.as_str() {
            // Else the page would scroll.
            "space" if plain && event.is_held => n > 0,
            "escape" if plain && event.is_held => false,
            _ => self.press(key, n),
        }
    }

    /// Goes along with the rows when the list is sorted or filtered, or rows come or go. `went` has the new place of each old
    /// row, in the old order, or `None` for one that is gone. A row that is gone is no longer picked, and if the keys were on
    /// it, they go to the nearest one that is left.
    ///
    /// ```
    /// # use gpui_kit::Modifiers;
    /// # use tilework_gpui::Selection;
    /// let old = ["Harbour", "Opera", "Museum"];
    /// let mut photos = Selection::default();
    /// photos.click(1, Modifiers::default());
    ///
    /// let new = ["Forest", "Harbour", "Museum", "Opera"];
    /// photos.moved(old.iter().map(|name| new.iter().position(|other| other == name)));
    /// assert_eq!(photos.iter().collect::<Vec<_>>(), [3]);
    /// ```
    pub fn moved(&mut self, went: impl IntoIterator<Item = Option<usize>>) {
        let went: Vec<_> = went.into_iter().collect();
        let to = |at: usize| went.get(at).copied().flatten();
        self.picked = self.picked.iter().filter_map(|at| to(*at)).collect();
        self.from = self.from.and_then(to);
        // Of two as near, the one after it, which took its place.
        let near = (0..went.len())
            .filter(|at| went[*at].is_some())
            .min_by_key(|at| (at.abs_diff(self.at), *at < self.at));
        self.at = near.and_then(to).unwrap_or(0);
    }

    /// Drops what is past the end of a list that now has `n` rows, and moves the keys to its last row if theirs is gone.
    pub fn fit(&mut self, n: usize) {
        self.picked.retain(|at| *at < n);
        self.from = self.from.filter(|at| *at < n);
        self.at = self.at.min(n.saturating_sub(1));
    }

    /// The row the keys are on: the first one until a key, a click or [`moved`](Self::moved) goes to another.
    pub fn at(&self) -> usize {
        self.at
    }

    /// Picks all of `n` rows.
    pub fn all(&mut self, n: usize) {
        self.picked = (0..n).collect();
    }

    /// Picks none. The keys stay on their row.
    pub fn clear(&mut self) {
        self.picked.clear();
        self.from = None;
    }

    /// Whether the row is picked.
    pub fn has(&self, at: usize) -> bool {
        self.picked.contains(&at)
    }

    /// How many are picked.
    pub fn len(&self) -> usize {
        self.picked.len()
    }

    /// Whether none is picked.
    pub fn is_empty(&self) -> bool {
        self.picked.is_empty()
    }

    /// The places of the picked rows, from the top.
    pub fn iter(&self) -> impl Iterator<Item = usize> {
        self.picked.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    const ALL: &str = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };

    fn picked(s: &Selection) -> Vec<usize> {
        s.iter().collect()
    }

    #[test]
    fn clicks_pick_as_the_system_does() {
        let (plain, shift, more) = (Modifiers::default(), Modifiers::shift(), more());
        let mut s = Selection::default();
        // Nothing to start from yet.
        s.click(2, shift);
        assert_eq!(picked(&s), [2]);
        s.click(5, shift);
        assert_eq!(picked(&s), [2, 3, 4, 5]);
        // From the same row, up this time.
        s.click(1, shift);
        assert_eq!(picked(&s), [1, 2]);
        s.click(7, more);
        assert_eq!(picked(&s), [1, 2, 7]);
        s.click(9, Modifiers { shift: true, ..more });
        assert_eq!(picked(&s), [1, 2, 7, 8, 9]);
        s.click(8, more);
        assert_eq!(picked(&s), [1, 2, 7, 9]);
        s.click(4, plain);
        assert_eq!(picked(&s), [4]);
        s.all(3);
        assert_eq!(s.len(), 3);
        s.clear();
        assert!(s.is_empty() && !s.has(0));
    }

    fn press(s: &mut Selection, keys: &'static str, n: usize) -> Vec<bool> {
        keys.split(' ')
            .map(|key| s.press(&Keystroke::parse(key).unwrap(), n))
            .collect()
    }

    #[test]
    fn keys_move_pick_and_drop() {
        let mut s = Selection::default();
        // Moving picks nothing.
        press(&mut s, "down down", 5);
        assert!(s.is_empty() && s.at() == 2);
        press(&mut s, "space up space", 5);
        assert_eq!(picked(&s), [1, 2]);
        press(&mut s, "space", 5);
        assert_eq!(picked(&s), [2]);
        // The ends hold.
        press(&mut s, "up up up", 5);
        assert_eq!(s.at(), 0);
        press(&mut s, "down down down down down down", 5);
        assert_eq!(s.at(), 4);
        // Other keys are left for the page.
        assert_eq!(press(&mut s, "a cmd-down alt-up enter shift-space", 5), [false; 5]);
        assert!(!press(&mut s, "down", 0)[0]);
        assert_eq!((picked(&s), s.at()), (vec![2], 4));
    }

    #[test]
    fn shift_and_an_arrow_pick_on_from_the_last_one() {
        let mut s = Selection::default();
        press(&mut s, "down space shift-down shift-down", 5);
        assert_eq!(picked(&s), [1, 2, 3]);
        // Back over where it started.
        press(&mut s, "shift-up shift-up shift-up", 5);
        assert_eq!(picked(&s), [0, 1]);
        // After a click too, and at the end of the list.
        s.click(3, Modifiers::default());
        press(&mut s, "shift-down shift-down", 5);
        assert_eq!(picked(&s), [3, 4]);
        // With nothing picked yet it starts from the row the keys are on.
        s.clear();
        press(&mut s, "shift-up", 5);
        assert_eq!(picked(&s), [3, 4]);
        // A list that got shorter.
        s.clear();
        press(&mut s, "space", 2);
        assert_eq!(picked(&s), [1]);
    }

    // The rows picked, the row the keys are on, and whether the key did something.
    fn after(s: &Selection, key: &'static str, n: usize) -> (Vec<usize>, usize, bool) {
        let mut s = s.clone();
        let did = press(&mut s, key, n)[0];
        (picked(&s), s.at(), did)
    }

    #[test]
    fn home_end_all_and_escape_work_from_any_selection() {
        let mut none = Selection::default();
        press(&mut none, "down down", 5);
        let mut one = none.clone();
        press(&mut one, "space", 5);
        let mut some = one.clone();
        press(&mut some, "shift-down", 5);
        let all = vec![0, 1, 2, 3, 4];
        for (s, key, want) in [
            (&none, "home", (vec![], 0, true)),
            (&none, "end", (vec![], 4, true)),
            (&none, "shift-home", (vec![0, 1, 2], 0, true)),
            (&none, "shift-end", (vec![2, 3, 4], 4, true)),
            (&none, ALL, (all.clone(), 2, true)),
            (&none, "escape", (vec![], 2, false)),
            (&one, "home", (vec![2], 0, true)),
            (&one, "end", (vec![2], 4, true)),
            (&one, "shift-home", (vec![0, 1, 2], 0, true)),
            (&one, "shift-end", (vec![2, 3, 4], 4, true)),
            (&one, ALL, (all.clone(), 2, true)),
            (&one, "escape", (vec![], 2, true)),
            (&some, "home", (vec![2, 3], 0, true)),
            (&some, "end", (vec![2, 3], 4, true)),
            (&some, "shift-home", (vec![0, 1, 2], 0, true)),
            (&some, "shift-end", (vec![2, 3, 4], 4, true)),
            (&some, ALL, (all, 3, true)),
            (&some, "escape", (vec![], 3, true)),
        ] {
            assert_eq!(after(s, key, 5), want, "{key} with {:?}", picked(s));
        }
        let other = if cfg!(target_os = "macos") { "ctrl-a" } else { "cmd-a" };
        for key in [other, "cmd-shift-a", "cmd-home", "alt-end", "shift-escape"] {
            assert_eq!(after(&some, key, 5), (vec![2, 3], 3, false), "{key}");
        }
    }

    #[test]
    fn a_list_of_no_rows_leaves_the_keys_for_the_page() {
        let none = Selection::default();
        for key in "up down home end shift-up shift-down shift-home shift-end space cmd-a ctrl-a escape".split(' ') {
            assert_eq!(after(&none, key, 0), (vec![], 0, false), "{key}");
        }
        // The rows went while one was picked.
        let mut one = none;
        one.click(4, Modifiers::default());
        assert_eq!(after(&one, "escape", 0), (vec![], 4, true));
        one.fit(0);
        assert!(one.is_empty() && one.at() == 0);
    }

    // Tells the selection how the rows went from `old` to `new`, each row being one letter.
    fn moved(s: &Selection, old: &str, new: &str) -> Selection {
        let mut s = s.clone();
        s.moved(old.chars().map(|row| new.chars().position(|other| other == row)));
        s
    }

    // The rows picked, the one the keys are on, and those picked after Shift and a click on the last row.
    fn rows(s: &Selection, list: &str) -> (String, Option<char>, String) {
        let name = |at: usize| list.chars().nth(at);
        let all = |s: &Selection| s.iter().map(|at| name(at).unwrap()).collect::<String>();
        let mut on = s.clone();
        on.click(list.len().saturating_sub(1), Modifiers::shift());
        let on = if list.is_empty() { String::new() } else { all(&on) };
        (all(s), name(s.at()), on)
    }

    #[test]
    fn picked_rows_stay_picked_when_the_list_changes() {
        // b and d are picked, Shift starts from d, and the keys are on c.
        let mut s = Selection::default();
        s.click(1, Modifiers::default());
        s.toggle(3);
        press(&mut s, "up", 5);
        for (what, new, picked, keys, on) in [
            ("nothing", "abcde", "bd", 'c', "de"),
            ("sorted", "edcba", "db", 'c', "dcba"),
            ("shuffled", "cdaeb", "db", 'c', "daeb"),
            ("filtered", "bcd", "bd", 'c', "d"),
            ("a row at the top", "xabcde", "bd", 'c', "de"),
            ("a picked row gone", "acde", "d", 'c', "de"),
            ("another row gone", "bcde", "bd", 'c', "de"),
            // Shift has nothing to start from, so it picks the row clicked.
            ("the row of Shift gone", "abce", "b", 'c', "e"),
            // The row after it took its place.
            ("the row of the keys gone", "abde", "bd", 'd', "de"),
            ("the next one gone too", "abe", "b", 'b', "e"),
            ("sorted without it", "edba", "db", 'd', "dba"),
            ("only the last left", "e", "", 'e', "e"),
        ] {
            let got = rows(&moved(&s, "abcde", new), new);
            assert_eq!(got, (picked.into(), Some(keys), on.into()), "{what}");
        }
    }

    #[test]
    fn a_list_that_was_or_gets_empty_picks_none() {
        let mut s = Selection::default();
        s.click(2, Modifiers::default());
        let none = moved(&s, "abc", "");
        assert_eq!(none, Selection::default());
        assert_eq!(moved(&none, "", "abc"), Selection::default());
        // All rows are other ones.
        assert_eq!(moved(&s, "abc", "xyz"), Selection::default());
        // The list had got shorter without `fit`.
        assert_eq!(
            rows(&moved(&s, "ab", "ba"), "ba"),
            (String::new(), Some('b'), "a".into())
        );
    }

    #[test]
    fn a_shorter_list_picks_no_row_that_is_gone() {
        let mut last = Selection::default();
        last.click(4, Modifiers::default());
        let mut more = last.clone();
        more.click(0, Modifiers::shift());
        for (s, key, want) in [
            (&last, "up", (vec![], 0)),
            (&last, "down", (vec![], 1)),
            (&last, "home", (vec![], 0)),
            (&last, "end", (vec![], 1)),
            (&last, "space", (vec![1], 1)),
            (&last, "shift-up", (vec![0, 1], 0)),
            (&last, "shift-down", (vec![1], 1)),
            (&last, "shift-home", (vec![0, 1], 0)),
            (&last, "shift-end", (vec![1], 1)),
            (&last, ALL, (vec![0, 1], 1)),
            (&last, "escape", (vec![], 4)),
            (&more, "down", (vec![0, 1], 1)),
            (&more, "shift-end", (vec![0, 1], 1)),
            (&more, ALL, (vec![0, 1], 0)),
            (&more, "escape", (vec![], 0)),
        ] {
            assert_eq!(after(s, key, 2), (want.0, want.1, true), "{key} with {:?}", picked(s));
        }
        more.fit(2);
        assert_eq!((picked(&more), more.at()), (vec![0, 1], 0));
        last.fit(2);
        assert_eq!((picked(&last), last.at()), (vec![], 1));
    }
}
