// Letters that lead to an entry by its name, in a tree, a menu and a select.
use std::time::{Duration, Instant};

use gpui_kit::{Keystroke, SharedString};

// Letters typed closer together than this are one name.
const TYPING: Duration = Duration::from_secs(1);

#[derive(Default)]
pub(crate) struct Letters {
    typed: String,
    last: Option<Instant>,
}

impl Letters {
    // Whether a name can start with this key.
    pub(crate) fn starts(key: &Keystroke) -> bool {
        Self::default().add(key, Instant::now()).is_some()
    }

    // Whether a letter now goes on with the name.
    pub(crate) fn typing(&self, now: Instant) -> bool {
        self.last.is_some_and(|last| now.duration_since(last) <= TYPING)
    }

    // What is typed so far with this key, or none when the key is no letter.
    pub(crate) fn add(&mut self, key: &Keystroke, now: Instant) -> Option<&str> {
        let letters = key.key_char.as_ref().filter(|l| !l.chars().any(char::is_control))?;
        if !self.typing(now) {
            self.typed.clear();
        }
        // A name does not start with a space.
        if self.typed.is_empty() && letters.trim().is_empty() {
            return None;
        }
        self.typed.push_str(&letters.to_lowercase());
        self.last = Some(now);
        Some(&self.typed)
    }
}

// The entry that the letters lead to from the one it is `at`. The same letter again goes on to the next entry that starts
// with it.
pub(crate) fn find(
    names: impl Iterator<Item = (usize, SharedString)>,
    typed: &str,
    at: Option<usize>,
) -> Option<usize> {
    let mut letters = typed.chars();
    let first = letters.next()?;
    let one = letters.all(|l| l == first);
    let words = if one { first.to_string() } else { typed.to_owned() };
    // A longer name can still be the entry it is at.
    let from = at.map_or(0, |i| if one { i + 1 } else { i });
    let found: Vec<_> = names
        .filter(|(_, name)| name.to_lowercase().starts_with(&words))
        .map(|(i, _)| i)
        .collect();
    found.iter().find(|i| **i >= from).or(found.first()).copied()
}
