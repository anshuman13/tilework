// Which rows of a list are picked, with the mouse and its keys as the system's own lists have it.
use std::collections::BTreeSet;

use gpui_kit::Modifiers;

/// The rows of a list that are picked, by their place. A click picks one row, ⌘ or Ctrl adds or drops one, and Shift
/// picks all from the last one clicked. Call [`clear`](Self::clear) when the list gets other rows.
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
    }

    /// Picks all of `n` rows.
    pub fn all(&mut self, n: usize) {
        self.picked = (0..n).collect();
    }

    /// Picks none.
    pub fn clear(&mut self) {
        *self = Self::default();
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
}
