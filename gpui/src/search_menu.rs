// A menu with a search field, for more entries than one can take in at a glance.
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::command as base;
use gpui_kit::component::{Disableable, Selectable, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::kit::{self, icon};
use crate::mark::kbd;
use crate::menu::Entry;
use crate::overlay::popover;
use crate::said::{said, tell};
use crate::theme::Theme;
use crate::tokens;

const WIDTH: Pixels = px(240.);
// The most its list is high.
const MOST_H: Pixels = px(320.);

/// A menu with a search field over its entries, which opens at a [`Button`](crate::Button), a [`Prop`](crate::Prop) or an
/// [`IconButton`](crate::IconButton). Typing narrows the entries, the arrow keys move over them and Enter picks one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::Entry;
/// # fn example() -> impl IntoElement {
/// let trips = ["Lofoten", "Copenhagen"].map(|trip| Entry::new(trip, "hexagon", move |_, _| println!("{trip}")));
/// SearchMenu::new("trip", Button::new("open", "Trip"), trips.into()).placeholder("Find a trip")
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct SearchMenu {
    id: ElementId,
    trigger: Box<dyn FnOnce(bool, Body, Change, ElementId) -> AnyElement>,
    entries: Vec<Entry>,
    hint: Option<SharedString>,
    several: bool,
    search: bool,
}

type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type Change = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

impl fmt::Debug for SearchMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchMenu")
            .field("id", &self.id)
            .field("entries", &self.entries)
            .field("several", &self.several)
            .finish_non_exhaustive()
    }
}

impl SearchMenu {
    /// A menu at `trigger`. An entry that has others within it shows them under its name.
    pub fn new(
        id: impl Into<ElementId>,
        trigger: impl Selectable + IntoElement + 'static,
        entries: Vec<Entry>,
    ) -> Self {
        Self {
            id: id.into(),
            trigger: Box::new(move |open, body, change, id| {
                popover(id, trigger, move |window, cx| body(window, cx))
                    .open(open)
                    .on_open_change(move |open, window, cx| change(open, window, cx))
                    .p(tokens::SPACE_4)
                    .w(WIDTH)
                    .into_any_element()
            }),
            entries,
            hint: None,
            several: false,
            search: true,
        }
    }

    /// What the field says before anything is typed, such as "Find a project".
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.hint = Some(text.into());
        self
    }

    /// Several can be on together: each entry has a check box, and the menu stays open after a pick.
    pub fn several(mut self) -> Self {
        self.several = true;
        self
    }

    // Without the field, for a handful of entries.
    pub(crate) fn short(mut self) -> Self {
        self.search = false;
        self
    }
}

// The entries by part, with those inside others under the name of the one they are in.
fn parts(entries: Vec<Entry>) -> Vec<(Option<SharedString>, Vec<Entry>)> {
    let mut parts: Vec<(Option<SharedString>, Vec<Entry>)> = vec![];
    // After entries of another one, the rest is a part of its own.
    let mut fresh = true;
    for entry in entries {
        if let Some(within) = &entry.within {
            parts.push((Some(entry.label.clone()), within.to_vec()));
            fresh = true;
            continue;
        }
        match parts.last_mut() {
            Some((_, part)) if !fresh && !entry.apart => part.push(entry),
            _ => parts.push((entry.group.clone(), vec![entry])),
        }
        fresh = false;
    }
    parts
}

fn item(entry: &Entry, several: bool) -> base::CommandItem {
    let drawn = entry.clone();
    let row = move |_: &mut Window, cx: &mut App| {
        let c = Theme::of(cx).c;
        let entry = &drawn;
        let ink = if entry.is_danger() { c.err } else { c.fg };
        div()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .gap(tokens::SPACE_8)
            .text_size(tokens::TEXT_SMALL)
            .when(entry.off, |d| d.opacity(tokens::OFF))
            .when(several, |d| d.child(kit::pick_mark(entry.on, true, &c)))
            .when(!entry.icon.is_empty(), |d| {
                d.child(icon(entry.icon, tokens::ICON, entry.mark.unwrap_or(c.fg_muted)))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(ink)
                    .child(entry.label.clone()),
            )
            .children(entry.note.clone().map(|note| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_META)
                    .text_color(c.fg_muted)
                    .child(note)
            }))
            .children(entry.keys.map(|keys| kbd(keys, &c)))
            .when(entry.on && !several, |d| {
                d.child(icon("check", tokens::ICON, c.fg_strong))
            })
            // gpui-kit names the row, and does not tell that it is on.
            .when(entry.on, |d| {
                let on = div().id("on").role(Role::Label).aria_value(hooks().strings.chosen);
                d.child(on.absolute().size_0())
            })
    };
    base::CommandItem::new()
        .label(entry.label.clone())
        .disabled(entry.off)
        .child(row)
}

impl RenderOnce for SearchMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = window.use_keyed_state(ElementId::from((self.id.clone(), "open")), cx, |_, _| false);
        let shown = *open.read(cx);
        let change: Change = {
            let open = open.clone();
            Rc::new(move |now, _, cx| {
                open.update(cx, |open, cx| {
                    *open = *now;
                    cx.notify();
                });
            })
        };
        let Self {
            id,
            trigger,
            entries,
            hint,
            several,
            search,
        } = self;
        let parts = Rc::new(parts(entries));
        let own = ElementId::from((id.clone(), "find"));
        let body: Body = Rc::new(move |window, cx| {
            let strings = hooks().strings;
            // It is gone with the menu, so the field is empty the next time.
            let state = window.use_keyed_state(own.clone(), cx, |window, cx| {
                let state = cx.new(|cx| base::CommandState::new(window, cx));
                let field = state.clone();
                // After the card took the focus.
                window.defer(cx, move |window, cx| {
                    field.update(cx, |state, cx| state.focus(window, cx));
                });
                state
            });
            let state = state.read(cx).clone();
            let mut list = base::Command::new(&state)
                .small()
                .bordered(false)
                .searchable(search)
                .placeholder(hint.clone().unwrap_or_else(|| strings.search.into()))
                .max_h(MOST_H)
                .empty(move |_, _, cx| {
                    div()
                        .p(tokens::SPACE_12)
                        .text_center()
                        .text_color(Theme::of(cx).c.fg_muted)
                        .child(said(strings.no_result))
                })
                .header(move |state, _, _| {
                    let words = match state.matched_count() {
                        0 => strings.no_result.to_owned(),
                        n => (strings.results)(n),
                    };
                    tell("count", words)
                });
            for (i, (name, entries)) in parts.iter().enumerate() {
                let group = base::CommandGroup::new().items(entries.iter().map(|entry| item(entry, several)));
                list = match name {
                    Some(name) => list.group(group.label(name.clone())),
                    None if i > 0 => list.separator().group(group),
                    None => list.group(group),
                };
            }
            let (parts, open) = (parts.clone(), open.clone());
            list.on_confirm(move |at, window, cx| {
                let entry = parts.get(at.section).and_then(|(_, part)| part.get(at.row));
                let Some(entry) = entry.filter(|entry| !entry.off) else {
                    return;
                };
                if !several {
                    open.update(cx, |open, cx| {
                        *open = false;
                        cx.notify();
                    });
                }
                entry.run(window, cx);
                window.refresh();
            })
            .into_any_element()
        });
        trigger(shown, body, change, id)
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn entries_stand_in_the_parts_they_start() {
        let entry = |label: &'static str| Entry::new(label, "", |_, _| {});
        let entries = vec![
            entry("a"),
            entry("b"),
            entry("c").apart(),
            entry("d").group("Later"),
            Entry::within("More", vec![entry("e")]),
            entry("f"),
        ];
        let shown: Vec<_> = parts(entries)
            .into_iter()
            .map(|(name, part)| {
                let labels: Vec<_> = part.iter().map(|e| e.label.to_string()).collect();
                (name.map(|n| n.to_string()), labels.concat())
            })
            .collect();
        let named = |name: &str, labels: &str| (Some(name.to_owned()), labels.to_owned());
        assert_eq!(
            shown,
            [
                (None, "ab".to_owned()),
                (None, "c".to_owned()),
                named("Later", "d"),
                named("More", "e"),
                (None, "f".to_owned()),
            ]
        );
    }
}
