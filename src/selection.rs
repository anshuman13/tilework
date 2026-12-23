// Which rows of a list are picked, with the mouse and the keys as the system's own lists have it.
use std::collections::BTreeSet;

use gpui_kit::{Keystroke, Modifiers};

/// The rows of a list that are picked, by their place. A click picks one row, ⌘ or Ctrl adds or drops one, and Shift
/// picks all from the last one clicked. The keys have a row of their own: [`press`](Self::press) moves it and picks it.
/// Call [`clear`](Self::clear) when the list gets other rows.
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

// The key that adds one row: ⌘ on a Mac, Ctrl elsewhere.
fn adds(keys: Modifiers) -> bool {
    if cfg!(target_os = "macos") {
        keys.platform
    } else {
        keys.control
    }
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

    /// A key in a list of `n` rows, and whether it did something here. ↑ and ↓ move to another row, Space picks that row or
    /// drops it, and Shift with an arrow picks all from the last one picked.
    ///
    /// ```
    /// # use gpui_kit::Keystroke;
    /// # use tilework_gpui::Selection;
    /// let mut photos = Selection::default();
    /// for key in ["down", "space", "shift-down"] {
    ///     photos.press(&Keystroke::parse(key).unwrap(), 4);
    /// }
    /// assert_eq!(photos.iter().collect::<Vec<_>>(), [1, 2]);
    /// ```
    pub fn press(&mut self, key: &Keystroke, n: usize) -> bool {
        let keys = key.modifiers;
        let shift = keys == Modifiers::shift();
        if n == 0 || keys.modified() && !shift {
            return false;
        }
        // The list may have fewer rows than before.
        let at = self.at.min(n - 1);
        let to = match key.key.as_str() {
            "down" => (at + 1).min(n - 1),
            "up" => at.saturating_sub(1),
            "space" if !shift => {
                self.toggle(at);
                return true;
            }
            _ => return false,
        };
        if shift {
            self.from.get_or_insert(at);
            self.click(to, keys);
        }
        self.at = to;
        true
    }

    /// The row the keys are on: the first one until a key or a click goes to another.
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

    fn picked(s: &Selection) -> Vec<usize> {
        s.iter().collect()
    }

    #[test]
    fn clicks_pick_as_the_system_does() {
        let (plain, shift, more) = (
            Modifiers::default(),
            Modifiers::shift(),
            if cfg!(target_os = "macos") {
                Modifiers::command()
            } else {
                Modifiers::control()
            },
        );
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
}
