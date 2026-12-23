// The tooltip of a control, which shows on the focus from the keyboard too.
use std::cell::OnceCell;
use std::rc::Rc;

use gpui_kit::base::{TOP_PRIORITY, TooltipPositioner};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;

actions!(
    tilework,
    [
        /// Sent from the focused control up. The first part with a tooltip on the way answers it.
        FindTip
    ]
);

// Whether the focus shows the tooltip of a control.
pub(crate) struct Tipped {
    // Never has the focus. It stands in the control, and so tells whether the focus is on something around it.
    inside: FocusHandle,
    // What had the focus at the last frame, if that was the control or something around it.
    at: Option<FocusHandle>,
    shown: bool,
    keys: Option<Subscription>,
}

impl Tipped {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            inside: cx.focus_handle(),
            at: None,
            shown: false,
            keys: None,
        }
    }

    pub(crate) fn shown(&self) -> bool {
        self.shown
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        // Before the key bindings, so that Escape hides the tooltip and does nothing else.
        self.keys = Some(cx.intercept_keystrokes(move |e, window, cx| {
            let key = &e.keystroke;
            let escape = key.key == "escape" && !key.modifiers.modified();
            if !escape && !matches!(key.key.as_str(), "enter" | "space") {
                return;
            }
            let hid = this.update(cx, |this, cx| {
                let here = this.at.as_ref().is_some_and(|at| at.is_focused(window));
                if here {
                    this.hide(cx);
                }
                here
            });
            if escape && hid.unwrap_or(false) {
                cx.stop_propagation();
            }
        }));
        self.shown = true;
        cx.notify();
    }

    fn hide(&mut self, cx: &mut Context<Self>) {
        self.keys = None;
        if std::mem::take(&mut self.shown) {
            cx.notify();
        }
    }
}

type Slot = Rc<OnceCell<Entity<Tipped>>>;

// Shows `text` under the pointer, and while the focus came to `el` from the keyboard. `el` can get its focus after this.
pub(crate) fn tip(el: Stateful<Div>, text: SharedString) -> Stateful<Div> {
    let slot = Slot::default();
    let (pointed, asked, full) = (slot.clone(), slot.clone(), text.clone());
    el.children((hooks().tooltip_mark)(&text))
        .tooltip(move |window, cx| {
            // One is enough.
            if pointed.get().is_some_and(|state| state.read(cx).shown) {
                cx.new(|_| EmptyView).into()
            } else {
                Tooltip::new(full.clone()).build(window, cx)
            }
        })
        .on_action(move |_: &FindTip, window, cx| {
            let Some(state) = asked.get() else { return };
            state.update(cx, |state, cx| {
                // Else the focus is on something else in the control.
                if state.at.as_ref().is_some_and(|at| at.is_focused(window)) {
                    state.show(cx);
                }
            });
        })
        .child(Follow { slot, text })
}

#[derive(IntoElement)]
struct Follow {
    slot: Slot,
    text: SharedString,
}

impl RenderOnce for Follow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state("tip", cx, |_, cx| Tipped::new(cx));
        self.slot.get_or_init(|| state.clone());
        follow(state, None, self.text)
    }
}

// A part over a control that shows its tooltip. `control` is the focus of the control where the caller knows it.
pub(crate) fn follow(state: Entity<Tipped>, control: Option<FocusHandle>, text: SharedString) -> impl IntoElement {
    let pressed = state.clone();
    canvas(
        move |bounds, window, cx| {
            let inside = state.read(cx).inside.clone();
            window.set_focus_handle(&inside, cx);
            let here = match &control {
                Some(control) => control.is_focused(window),
                None => inside.within_focused(window, cx),
            };
            let at = window.focused(cx).filter(|_| here);
            let moved = state.read(cx).at != at;
            if moved {
                state.update(cx, |state, _| state.at = at.clone());
            }
            let active = window.is_window_active();
            if state.read(cx).shown && (moved || !active) {
                state.update(cx, |state, cx| state.hide(cx));
            }
            if let Some(at) = at.filter(|_| moved && active && window.last_input_was_keyboard()) {
                window.defer(cx, move |window, cx| match control {
                    Some(_) if at.is_focused(window) => state.update(cx, |state, cx| state.show(cx)),
                    Some(_) => {}
                    None => at.dispatch_action(&FindTip, window, cx),
                });
            } else if state.read(cx).shown {
                draw_tip(text, bounds, window, cx);
            }
        },
        move |bounds, (), window, cx| {
            if pressed.read(cx).shown {
                window.on_mouse_event(move |e: &MouseDownEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && bounds.contains(&e.position) {
                        pressed.update(cx, |state, cx| state.hide(cx));
                    }
                });
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

// Makes a button a Tab stop unless it is `off`, and gives it its tooltip. One that goes off keeps the focus until the user
// moves it, so that Tab goes on from there. `focus` is a handle of the caller that follows the focus.
pub(crate) fn tip_stop(
    button: Stateful<Div>,
    id: &ElementId,
    text: Option<SharedString>,
    focus: Option<FocusHandle>,
    off: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let own = window.use_keyed_state(ElementId::from((id.clone(), "focus")), cx, |_, cx| cx.focus_handle());
    let handle = focus.unwrap_or_else(|| own.read(cx).clone());
    let button = button.when(!off || handle.is_focused(window), |d| {
        d.track_focus(&handle.tab_index(0).tab_stop(!off))
    });
    match text {
        Some(text) => tip(button, text),
        None => button,
    }
}

// Beside the button, over everything else. Nothing where the button is scrolled out of view.
fn draw_tip(text: SharedString, button: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    if !window.content_mask().bounds.intersects(&button) {
        return;
    }
    let tip = Tooltip::new(text).build(window, cx);
    let mut tip = TooltipPositioner::new(button)
        .child(div().font_weight(FontWeight::NORMAL).whitespace_normal().child(tip))
        .into_any_element();
    let room = window.viewport_size().map(AvailableSpace::Definite);
    tip.layout_as_root(room, window, cx);
    window.defer_draw(tip, Point::default(), TOP_PRIORITY + 1, None);
}
