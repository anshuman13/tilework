// What a list with a search field says about what it found.
use std::any::TypeId;
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::component::IndexPath;
use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::select::{SearchableVec, SelectDelegate, SelectItem};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::held::once;
use crate::hooks::hooks;
use crate::said::{said, tell};
use crate::theme::Theme;
use crate::tokens;

/// Whether the open list is empty. It is known once the list is laid out.
#[derive(Clone, Default)]
pub(crate) struct Nothing(Rc<Cell<bool>>);

impl Nothing {
    /// The text in place of the rows.
    pub(crate) fn drawn(&self) -> impl Fn(&mut Window, &App) -> Div + 'static {
        let nothing = self.0.clone();
        move |_, cx| {
            nothing.set(true);
            div()
                .p(tokens::SPACE_12)
                .text_center()
                .text_color(Theme::of(cx).c.fg_muted)
                .child(said(hooks().strings.no_result))
        }
    }

    /// Says that nothing is found, or else `words`. It has to stand after the list.
    pub(crate) fn tell(self, words: impl Into<SharedString>) -> impl IntoElement {
        Tell {
            nothing: self,
            words: words.into(),
        }
    }
}

#[derive(IntoElement)]
struct Tell {
    nothing: Nothing,
    words: SharedString,
}

impl RenderOnce for Tell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let words = if self.nothing.0.get() {
            hooks().strings.no_result.into()
        } else {
            self.words
        };
        tell("results", words)
    }
}

type Value<D> = <<D as SelectDelegate>::Item as SelectItem>::Value;

// gpui-kit does not tell how many entries fit, so this keeps all of them and asks each one.
struct Results<D: SelectDelegate + 'static>
where
    Value<D>: PartialEq + Clone,
{
    all: Option<Vec<D::Item>>,
    // What was chosen and what had the focus at the last change of the combobox.
    last: (Vec<Value<D>>, FocusHandle),
    // Whether the next change is that of `read`.
    reading: bool,
    // Whether something was typed. Until then it says nothing.
    typed: bool,
    _watch: Subscription,
}

impl<D: SelectDelegate + 'static> Results<D>
where
    Value<D>: PartialEq + Clone,
{
    fn new(state: &Entity<ComboboxState<D>>, cx: &mut Context<Self>) -> Self {
        let now =
            |state: &Entity<ComboboxState<D>>, cx: &App| (state.read(cx).selected_values(), state.focus_handle(cx));
        Self {
            all: None,
            last: now(state, cx),
            reading: false,
            typed: false,
            _watch: cx.observe(state, move |this, state, cx| {
                let now = now(&state, cx);
                // Neither a choice nor the list that opens or closes: the app may have given it other entries.
                if !std::mem::take(&mut this.reading) && this.last == now {
                    this.all = None;
                }
                this.last = now;
            }),
        }
    }

    // Reads the entries while nothing is typed and all of them are in the list. gpui-kit gives them out only as the chosen
    // ones, so they are chosen for a moment, which sends no event.
    fn read(&mut self, state: &Entity<ComboboxState<D>>, window: &mut Window, cx: &mut Context<Self>) {
        // Others can search in their own way or get their entries later.
        if TypeId::of::<D>() != TypeId::of::<SearchableVec<D::Item>>() || !state.read(cx).query(cx).is_empty() {
            return;
        }
        self.reading = true;
        self.all = Some(state.update(cx, |state, cx| {
            let chosen = state.selected_values();
            let mut most = 1024;
            let all: Vec<_> = loop {
                state.set_selected_indices((0..most).map(IndexPath::new), window, cx);
                let found = state.selection();
                if found.len() < most {
                    break found.iter().map(|(_, item)| item.clone()).collect();
                }
                most *= 8;
            };
            let places = chosen
                .iter()
                .filter_map(|value| all.iter().position(|item| item.value() == value));
            state.set_selected_indices(places.map(IndexPath::new), window, cx);
            all
        }));
    }
}

/// Draws `combobox`, whose empty list is that of `nothing`, and has a screen reader say how many entries fit once the
/// typing pauses.
pub(crate) fn with_results<D>(
    combobox: impl IntoElement,
    nothing: Nothing,
    state: &Entity<ComboboxState<D>>,
    off: bool,
    window: &mut Window,
    cx: &mut App,
) -> Div
where
    D: SelectDelegate + 'static,
    Value<D>: PartialEq + Clone,
{
    let id = ("results-of", state.entity_id());
    let results = window.use_keyed_state(id, cx, |_, cx| Results::new(state, cx));
    // gpui-kit trims it too.
    let query = state.read(cx).query(cx);
    let query = query.trim();
    if !query.is_empty() && !results.read(cx).typed {
        results.update(cx, |results, _| results.typed = true);
    }
    let Results { all, typed, .. } = results.read(cx);
    let typed = *typed;
    let words = all.as_ref().filter(|_| typed).map(|all| {
        let n = all.iter().filter(|item| item.matches(query)).count();
        match n {
            0 => hooks().strings.no_result.to_owned(),
            n => (hooks().strings.results)(n),
        }
    });
    let state = state.clone();
    let part = if off { div() } else { once(div(), "") };
    part.capture_key_down(move |_, window, cx| {
        if window.is_a11y_active() {
            results.update(cx, |results, cx| results.read(&state, window, cx));
        }
    })
    .child(combobox)
    .child(if typed { nothing } else { Nothing::default() }.tell(words.unwrap_or_default()))
}
