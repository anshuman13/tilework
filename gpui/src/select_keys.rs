// Home, End and letters in a select, which gpui-kit does not have.
use std::any::Any;

use gpui_kit::base::actions::{Cancel, Confirm, SelectDown};
use gpui_kit::component::IndexPath;
use gpui_kit::component::select::{SelectDelegate, SelectItem, SelectState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::held::once;
use crate::letters::{Letters, find};

actions!(
    tilework,
    [
        /// Space in a select: a part of the name while one is typed, or else the key that opens and chooses.
        SpaceInSelect
    ]
);

const CONTEXT: &str = "SelectKeys";

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        "space",
        SpaceInSelect,
        Some("SelectKeys > Select && !Input"),
    )]);
}

#[derive(Default)]
struct Typed {
    letters: Letters,
    // The letter that opened the list, until the list is drawn.
    opened_by: Option<Keystroke>,
}

type Value<D> = <<D as SelectDelegate>::Item as SelectItem>::Value;

// gpui-kit gives out the value of an entry and not its title. For plain texts they are the same.
pub(crate) fn text(value: &dyn Any) -> Option<SharedString> {
    if let Some(text) = value.downcast_ref::<SharedString>() {
        return Some(text.clone());
    }
    if let Some(text) = value.downcast_ref::<String>() {
        return Some(text.clone().into());
    }
    value.downcast_ref::<&'static str>().map(|text| (*text).into())
}

fn inside(context: &str, window: &Window) -> bool {
    window.context_stack().iter().any(|part| part.contains(context))
}

struct Keys<D: SelectDelegate + 'static>
where
    Value<D>: PartialEq + Clone,
{
    state: Entity<SelectState<D>>,
    typed: Entity<Typed>,
}

impl<D: SelectDelegate + 'static> Clone for Keys<D>
where
    Value<D>: PartialEq + Clone,
{
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            typed: self.typed.clone(),
        }
    }
}

impl<D: SelectDelegate + 'static> Keys<D>
where
    Value<D>: PartialEq + Clone,
{
    fn marked(&self, cx: &App) -> Option<IndexPath> {
        self.state.read(cx).selected_index(cx)
    }

    // The mark goes down one entry, past the disabled ones and round at the end.
    fn down(&self, window: &mut Window, cx: &mut App) -> Option<IndexPath> {
        let list = self.state.focus_handle(cx);
        list.dispatch_action(&SelectDown, window, cx);
        self.marked(cx)
    }

    // The entries that can be chosen, in their order. It moves the mark.
    fn entries(&self, window: &mut Window, cx: &mut App) -> Vec<IndexPath> {
        let mut entries = vec![];
        while let Some(at) = self.down(window, cx).filter(|at| entries.first() != Some(at)) {
            entries.push(at);
        }
        entries.sort_by_key(|at| (at.section, at.row));
        entries
    }

    // The names of the entries. Each is chosen for a moment, which gpui-kit tells nobody. It leaves the mark on the choice.
    fn names(&self, entries: &[IndexPath], window: &mut Window, cx: &mut App) -> Vec<(usize, SharedString)> {
        self.state.update(cx, |state, cx| {
            let chosen = state.selected_value().cloned();
            let mut names = vec![];
            for (i, at) in entries.iter().enumerate() {
                state.set_selected_index(Some(*at), window, cx);
                names.extend(state.selected_value().and_then(|v| text(v)).map(|name| (i, name)));
            }
            match chosen {
                Some(value) => state.set_selected_value(&value, window, cx),
                None => state.set_selected_index(None, window, cx),
            }
            names
        })
    }

    fn mark(&self, to: IndexPath, entries: usize, window: &mut Window, cx: &mut App) {
        for _ in 0..=entries {
            if self.marked(cx) == Some(to) {
                return;
            }
            self.down(window, cx);
        }
    }

    // Says whether it was a key for the select.
    fn press(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        let held = key.modifiers;
        // The keys of a list with a search field belong to that field.
        if held.control || held.alt || held.platform || held.function || inside("Input", window) {
            return false;
        }
        if !inside("List", window) {
            return self.open(key, window, cx);
        }
        let end = match key.key.as_str() {
            "home" if !held.shift => Some(false),
            "end" if !held.shift => Some(true),
            _ => None,
        };
        if let Some(end) = end {
            let entries = self.entries(window, cx);
            let to = if end { entries.last() } else { entries.first() };
            if let Some(to) = to {
                self.mark(*to, entries.len(), window, cx);
            }
            return true;
        }
        let now = cx.background_executor().now();
        let typed = self
            .typed
            .update(cx, |typed, _| typed.letters.add(key, now).map(str::to_owned));
        let Some(typed) = typed else { return false };
        let before = self.marked(cx);
        let entries = self.entries(window, cx);
        let names = self.names(&entries, window, cx);
        let at = entries.iter().position(|at| Some(*at) == before);
        let found = find(names.into_iter(), &typed, at).map(|i| entries[i]);
        if let Some(to) = found.or(before) {
            self.mark(to, entries.len(), window, cx);
        }
        true
    }

    // A letter opens a closed select and then goes to its list, or to the search field in it.
    fn open(&self, key: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
        if !Letters::starts(key) {
            return false;
        }
        self.typed.update(cx, |typed, _| {
            *typed = Typed {
                opened_by: Some(key.clone()),
                ..Typed::default()
            };
        });
        let field = self.state.focus_handle(cx);
        field.dispatch_action(&Confirm { secondary: false }, window, cx);
        true
    }
}

/// Whether the focus is in the open list of a `control`, by the key contexts of gpui-kit.
pub(crate) fn in_list(control: &str, window: &Window) -> bool {
    let stack = window.context_stack();
    let last = |name: &str| stack.iter().rposition(|part| part.contains(name));
    last("List") > last(control)
}

/// Closes the list of a select or combobox that is disabled while the list is open, which gives the focus back to it.
pub(crate) fn close_list<S: Focusable>(control: &'static str, state: &Entity<S>, window: &mut Window, cx: &mut App) {
    let state = state.clone();
    window.defer(cx, move |window, cx| {
        let list = state.focus_handle(cx);
        if list.contains_focused(window, cx) && in_list(control, window) {
            list.dispatch_action(&Cancel, window, cx);
        }
    });
}

/// Gives the keys to `select`, which draws `state`, unless it is `off`.
pub(crate) fn with_keys<D>(
    select: impl IntoElement,
    state: &Entity<SelectState<D>>,
    off: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div
where
    D: SelectDelegate + 'static,
    Value<D>: PartialEq + Clone,
{
    if off {
        close_list("Select", state, window, cx);
        return div().child(select);
    }
    let id = ("select-keys", state.entity_id());
    let typed = window.use_keyed_state(id, cx, |_, _| Typed::default());
    if let Some(key) = typed.update(cx, |typed, _| typed.opened_by.take()) {
        // Once this frame has drawn the list.
        window.defer(cx, move |window, cx| {
            if inside("List", window) {
                window.dispatch_keystroke(key, cx);
            }
        });
    }
    let keys = Keys {
        state: state.clone(),
        typed,
    };
    let space = keys.clone();
    once(div(), CONTEXT)
        .on_action(move |_: &SpaceInSelect, window, cx| {
            let now = cx.background_executor().now();
            let key = Keystroke {
                key: "space".into(),
                key_char: Some(" ".into()),
                ..Keystroke::default()
            };
            if !space.typed.read(cx).letters.typing(now) || !space.press(&key, window, cx) {
                cx.propagate();
            }
        })
        .on_key_down(move |event, window, cx| {
            if keys.press(&event.keystroke, window, cx) {
                cx.stop_propagation();
            }
        })
        .child(select)
}
