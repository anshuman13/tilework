// The tooltip of a control, which shows on the focus from the keyboard too.
use std::cell::{Cell, OnceCell};
use std::rc::Rc;

use gpui_kit::base::{TOP_PRIORITY, TooltipPositioner};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::held::pressed_here;
use crate::hooks::hooks;

actions!(
    tilework,
    [
        /// Sent from the focused control up. The first part with a tooltip on the way answers it.
        FindTip
    ]
);

/// Whether a text was too long for its place when it was last laid out.
pub(crate) type Cut = Rc<Cell<bool>>;

// The tooltip that the focus shows. Only one part has the focus.
#[derive(Default)]
struct ByFocus(Option<WeakEntity<Tipped>>);

impl Global for ByFocus {}

// Whether the focus shows the tooltip of a control around `part`.
pub(crate) fn shown_around(part: Bounds<Pixels>, cx: &App) -> bool {
    let by_focus = cx.try_global::<ByFocus>().and_then(|by| by.0.as_ref()?.upgrade());
    by_focus.is_some_and(|state| {
        let state = state.read(cx);
        state.shown && state.bounds.contains(&part.center())
    })
}

// Whether the focus shows the tooltip of a control.
pub(crate) struct Tipped {
    // Never has the focus. It stands in the control, and so tells whether the focus is on something around it.
    inside: FocusHandle,
    // What had the focus at the last frame, if that was the control or something around it.
    at: Option<FocusHandle>,
    shown: bool,
    // Whether it has nothing to show now. A tooltip that waits since before the last frame asks here.
    off: bool,
    // Where the control stands.
    bounds: Bounds<Pixels>,
    keys: Option<Subscription>,
}

impl Tipped {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        Self {
            inside: cx.focus_handle(),
            at: None,
            shown: false,
            off: false,
            bounds: Bounds::default(),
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
        cx.set_global(ByFocus(Some(cx.weak_entity())));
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
    let el = el.children((hooks().tooltip_mark)(&text));
    tip_if(el, text, Rc::new(Cell::new(true)))
}

// Shows `text` as long as it is drawn, in place of the tooltip that `el` has from [`tip`].
pub(crate) fn tip_now(el: Stateful<Div>, text: SharedString) -> Stateful<Div> {
    let el = el.children((hooks().tooltip_mark)(&text));
    let shown = text.clone();
    let draw = canvas(
        move |bounds, window, cx| draw_tip(shown, bounds, window, cx),
        |_, (), _, _| {},
    );
    // The usual one stays off, but goes on following the focus, so that it doesn't show by itself afterwards.
    tip_if(el, text, Rc::new(Cell::new(false))).child(draw.absolute().top_0().left_0().size_full())
}

/// [`tip`] with the whole text of a name in `el`, only while the name is `cut`. Call it after `el` has the name.
pub(crate) fn tip_if(el: Stateful<Div>, text: SharedString, cut: Cut) -> Stateful<Div> {
    let slot = Slot::default();
    let el = pointed(el, text.clone(), cut.clone(), slot.clone());
    by_keys(el, "tip", text, cut, slot)
}

/// [`tip_if`] for the focus only, where the app can give `el` a tooltip of its own for the pointer.
pub(crate) fn tip_keys(el: Stateful<Div>, text: SharedString, cut: Cut) -> Stateful<Div> {
    by_keys(el, "tip of name", text, cut, Slot::default())
}

fn by_keys(el: Stateful<Div>, id: &'static str, text: SharedString, cut: Cut, slot: Slot) -> Stateful<Div> {
    let (asked, is_cut) = (slot.clone(), cut.clone());
    el.on_action(move |_: &FindTip, window, cx| {
        let Some(state) = asked.get().filter(|_| is_cut.get()) else {
            cx.propagate();
            return;
        };
        state.update(cx, |state, cx| {
            // Else the focus is on something else in the control.
            if state.at.as_ref().is_some_and(|at| at.is_focused(window)) {
                state.show(cx);
            }
        });
    })
    .child(Follow {
        id,
        slot,
        text,
        cut,
        list: None,
    })
}

/// [`tip_if`] for a row of a list that has the focus itself. `list` is that focus, for the row the keys are on.
pub(crate) fn tip_row<E>(row: E, text: SharedString, cut: Cut, list: Option<FocusHandle>) -> E
where
    E: StatefulInteractiveElement + ParentElement,
{
    let slot = Slot::default();
    let row = pointed(row, text.clone(), cut.clone(), slot.clone());
    match list {
        Some(_) => row.child(Follow {
            id: "tip",
            slot,
            text,
            cut,
            list,
        }),
        None => row,
    }
}

fn pointed<E: StatefulInteractiveElement>(el: E, text: SharedString, cut: Cut, slot: Slot) -> E {
    el.tooltip(move |window, cx| {
        // One is enough.
        let other = slot.get().map(|state| state.read(cx)).is_some_and(|s| s.shown || s.off);
        if other || !cut.get() {
            cx.new(|_| EmptyView).into()
        } else {
            Tooltip::new(text.clone()).build(window, cx)
        }
    })
}

#[derive(IntoElement)]
struct Follow {
    // Another one for the name of a control, which the app can give a tooltip too.
    id: &'static str,
    slot: Slot,
    text: SharedString,
    cut: Cut,
    list: Option<FocusHandle>,
}

impl RenderOnce for Follow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Another row can take this place in a list, and then its name shows.
        let id = match &self.list {
            Some(_) => ElementId::Name(format!("tip {}", self.text).into()),
            None => self.id.into(),
        };
        let state = window.use_keyed_state(id, cx, |_, cx| Tipped::new(cx));
        self.slot.get_or_init(|| state.clone());
        follow_if(state, self.list, self.text, self.cut)
    }
}

// A part over a control that shows its tooltip. `control` is the focus of the control where the caller knows it.
pub(crate) fn follow(state: Entity<Tipped>, control: Option<FocusHandle>, text: SharedString) -> impl IntoElement {
    follow_if(state, control, text, Rc::new(Cell::new(true)))
}

pub(crate) fn follow_if(
    state: Entity<Tipped>,
    control: Option<FocusHandle>,
    text: SharedString,
    cut: Cut,
) -> impl IntoElement {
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
            state.update(cx, |state, _| {
                state.bounds = bounds;
                state.off = !cut.get();
                state.at.clone_from(&at);
            });
            let active = window.is_window_active();
            if state.read(cx).shown && (moved || !active || !cut.get()) {
                state.update(cx, |state, cx| state.hide(cx));
            }
            if let Some(at) = at.filter(|_| moved && active && window.last_input_was_keyboard()) {
                window.defer(cx, move |window, cx| match control {
                    Some(_) if cut.get() && at.is_focused(window) => state.update(cx, |state, cx| state.show(cx)),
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
    let button = pressed_here(button).when(!off || handle.is_focused(window), |d| {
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

#[cfg(test)]
mod tests {
    use gpui_kit::accesskit::Node;
    use gpui_kit::prelude::*;
    use gpui_kit::{App, Context, Element, IntoElement, Render, Role, TestAppContext, Window, div};

    use crate::{Checkbox, FilePicker, Link, Switch};

    // GPUI's print of the accessibility tree leaves out what is disabled.
    #[derive(Default)]
    struct Page(Vec<bool>);

    fn told(control: impl RenderOnce, window: &mut Window, cx: &mut App) -> bool {
        let mut node = Node::new(Role::Unknown);
        control.render(window, cx).into_element().write_a11y_info(&mut node);
        node.is_disabled()
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.clear();
            for off in [false, true] {
                self.0.extend([
                    told(Link::new("link", "Help").disabled(off), window, cx),
                    told(Checkbox::new("check", "Terms", false).disabled(off), window, cx),
                    told(Switch::new("switch", "Sync", false).disabled(off), window, cx),
                    told(FilePicker::new("files", "Tickets").disabled(off), window, cx),
                ]);
            }
            div()
        }
    }

    #[gpui_kit::test]
    fn a_screen_reader_is_told_that_a_control_is_disabled(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, _| Page::default());
        assert_eq!(page.read_with(cx, |p, _| p.0.clone()), [[false; 4], [true; 4]].concat());
    }
}
