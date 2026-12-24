// Where the focus goes when a dialog, a palette or a popover closes, and which presses are not for it yet.
use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub(crate) struct Layer {
    pub(crate) focus: FocusHandle,
    // What had the focus as it opened. When that was in another layer, what had it before that one follows, and so on.
    back: Vec<FocusHandle>,
    // Not yet closed, and nothing has given the focus back.
    open: bool,
    // A click began since it opened.
    clicked: Rc<Cell<bool>>,
}

#[derive(Default)]
struct Layers(Vec<WeakEntity<Layer>>);

impl Global for Layers {}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Layers::default());
}

// Drops the second press of a double click that opened a layer with its first one, wherever it lies. `clicked` is false
// as the layer opens.
pub(crate) fn rest_of_click(clicked: Rc<Cell<bool>>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            window.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                if e.click_count < 2 {
                    clicked.set(true);
                } else if !clicked.get() {
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

// The focus is on something in the last frame.
fn has_place(window: &Window, cx: &App) -> bool {
    window.focused(cx).is_some_and(|now| now.is_rendered(window))
}

// What has the focus. When that is in a layer, what had it before the innermost one follows, and so on. `but` is left out.
pub(crate) fn way_back(but: Option<&WeakEntity<Layer>>, window: &Window, cx: &App) -> Vec<FocusHandle> {
    let mut way: Vec<_> = window.focused(cx).into_iter().collect();
    let Some(layers) = cx.try_global::<Layers>() else {
        return way;
    };
    let others = layers.0.iter().filter(|l| Some(*l) != but);
    let mut inner: Option<Entity<Layer>> = None;
    for layer in others.filter_map(WeakEntity::upgrade) {
        let focus = &layer.read(cx).focus;
        let deeper = |inner: &Entity<Layer>| inner.read(cx).focus.contains(focus, window);
        if focus.contains_focused(window, cx) && inner.as_ref().is_none_or(deeper) {
            inner = Some(layer);
        }
    }
    if let Some(inner) = inner {
        way.extend(inner.read(cx).back.iter().cloned());
    }
    way
}

// Whether a layer is open in this window.
pub(crate) fn any_open(window: &Window, cx: &App) -> bool {
    let layers = cx.try_global::<Layers>().into_iter().flat_map(|layers| &layers.0);
    layers.filter_map(WeakEntity::upgrade).any(|layer| {
        let layer = layer.read(cx);
        layer.open && layer.focus.is_rendered(window)
    })
}

impl Layer {
    // One that is closed. `focus` is around all of its content.
    pub(crate) fn new(focus: FocusHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.on_release_in(window, |this, window, cx| this.closed(window, cx))
            .detach();
        Self {
            focus,
            back: vec![],
            open: false,
            clicked: Rc::default(),
        }
    }

    pub(crate) fn opened(focus: FocusHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self::new(focus, window, cx);
        this.open(window, cx);
        this
    }

    // Before the focus goes into it.
    pub(crate) fn open(&mut self, window: &Window, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        self.open = true;
        self.clicked.set(false);
        self.back = way_back(Some(&this), window, cx);
        if !cx.has_global::<Layers>() {
            return;
        }
        let layers = &mut cx.global_mut::<Layers>().0;
        layers.retain(|l| *l != this && l.upgrade().is_some());
        layers.push(this);
    }

    // Goes into it, before what closes it.
    pub(crate) fn rest_of_click(&self) -> impl IntoElement + use<> {
        rest_of_click(self.clicked.clone())
    }

    // The nearest one that is still drawn gets the focus.
    pub(crate) fn give_back(&mut self, window: &mut Window, cx: &mut App) {
        self.open = false;
        let drawn = self.back.iter().find(|part| part.is_rendered(window));
        match drawn.or(self.back.first()) {
            Some(part) => part.focus(window, cx),
            None => window.blur(cx),
        }
    }

    // After the first frame without it. Leaves the focus where closing it or the app put it.
    pub(crate) fn closed(&mut self, window: &mut Window, cx: &mut App) {
        if std::mem::take(&mut self.open) && !has_place(window, cx) {
            self.give_back(window, cx);
        }
    }
}
