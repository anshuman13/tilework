// Where the focus goes when a dialog, a palette or a popover closes.
use gpui_kit::*;

pub(crate) struct Layer {
    pub(crate) focus: FocusHandle,
    // What had the focus as it opened. When that was in another layer, what had it before that one follows, and so on.
    back: Vec<FocusHandle>,
    // Not yet closed, and nothing has given the focus back.
    open: bool,
}

#[derive(Default)]
struct Layers(Vec<WeakEntity<Layer>>);

impl Global for Layers {}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Layers::default());
}

// The focus is on something in the last frame.
fn has_place(window: &Window, cx: &App) -> bool {
    window.focused(cx).is_some_and(|now| now.is_rendered(window))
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
        self.back = window.focused(cx).into_iter().collect();
        let Some(layers) = cx.try_global::<Layers>() else {
            return;
        };
        let others = layers.0.iter().filter(|l| **l != this).filter_map(WeakEntity::upgrade);
        let mut inner: Option<Entity<Self>> = None;
        for layer in others {
            let focus = &layer.read(cx).focus;
            let deeper = |inner: &Entity<Self>| inner.read(cx).focus.contains(focus, window);
            if focus.contains_focused(window, cx) && inner.as_ref().is_none_or(deeper) {
                inner = Some(layer);
            }
        }
        if let Some(inner) = inner {
            self.back.extend(inner.read(cx).back.iter().cloned());
        }
        let layers = &mut cx.global_mut::<Layers>().0;
        layers.retain(|l| *l != this && l.upgrade().is_some());
        layers.push(this);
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
