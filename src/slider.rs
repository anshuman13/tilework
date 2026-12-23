// The track and the handles of a slider. gpui-kit's own slider gives the keys, the name and the value to its last handle
// only, so this puts its parts together with a Tab stop for each. The state, dragging and the events stay gpui-kit's.
use gpui_kit::accesskit::ActionData;
use gpui_kit::base::{LayoutDirection, LogicalStyledExt, SliderIndicator, SliderThumb, SliderTrack};
use gpui_kit::component::slider::{SliderState, SliderValue};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::keys;
use crate::theme::Theme;
use crate::tokens;

const BAR: Pixels = tokens::SPACE_6;
const HANDLE: Pixels = tokens::SPACE_16;
// How many steps Page Up and Page Down go.
const PAGE: f32 = 10.;

// The focus of the only or lower handle, and of the upper one.
#[derive(Clone)]
pub(crate) struct Stops([FocusHandle; 2]);

impl Stops {
    // The same ones for each call in the same part of the window.
    pub(crate) fn of(state: &Entity<SliderState>, window: &mut Window, cx: &mut App) -> Self {
        let stops = window.use_keyed_state(("slider-stops", state.entity_id()), cx, |_, cx| {
            Self([cx.focus_handle(), cx.focus_handle()])
        });
        stops.read(cx).clone()
    }

    pub(crate) fn first(&self) -> FocusHandle {
        self.0[0].clone()
    }
}

// How far a key moves a handle, which stops at the ends by itself.
fn moved(key: &Keystroke, state: &SliderState, cx: &App) -> Option<f32> {
    if key.modifiers.modified() {
        return None;
    }
    let step = state.accessibility_step();
    let all = state.max_value() - state.min_value();
    let right = if LayoutDirection::global(cx).is_rtl() {
        -step
    } else {
        step
    };
    Some(match key.key.as_str() {
        "right" => right,
        "left" => -right,
        "up" => step,
        "down" => -step,
        "pageup" => step * PAGE,
        "pagedown" => -step * PAGE,
        "home" => -all,
        "end" => all,
        _ => return None,
    })
}

// Whether a press on the track moves the lower handle, as gpui-kit decides it.
fn nearer_lower(state: &SliderState, at: Point<Pixels>, cx: &App) -> bool {
    let (bar, on) = (state.bounds(), state.percentage());
    let along = if LayoutDirection::global(cx).is_rtl() {
        bar.right() - at.x
    } else {
        at.x - bar.left()
    };
    along < bar.size.width * ((on.start + on.end) / 2.)
}

fn handle(
    state: &Entity<SliderState>,
    name: SharedString,
    lower: bool,
    focus: &FocusHandle,
    disabled: bool,
    window: &Window,
    cx: &App,
) -> impl IntoElement + use<> {
    let c = Theme::of(cx).c;
    let now = state.read(cx);
    let (value, on) = (now.value(), now.percentage());
    let (at, place) = if lower {
        (value.start(), on.start)
    } else {
        (value.end(), on.end)
    };
    let least = if value.is_range() && !lower {
        value.start()
    } else {
        now.min_value()
    };
    let most = if lower { value.end() } else { now.max_value() };
    let step = now.accessibility_step();
    let go = {
        let state = state.clone();
        move |by: f32, window: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| state.step_thumb(lower, by, window, cx));
        }
    };
    let shows = focus.is_focused(window) && window.last_input_was_keyboard();
    let group = SharedString::from(format!("slider {} {lower}", state.entity_id()));
    let near = c.focus.opacity(0.5);
    // GPUI knows no hover or press during a drag, and a handle that is dragged has the focus.
    let dragged = focus.is_focused(window) && cx.has_active_drag();
    let line = match (shows, dragged) {
        (true, _) => c.focus,
        (_, true) => near,
        _ => transparent_black(),
    };
    // A part of its own, because the shadow of a circle has corners.
    let ring = div()
        .id("ring")
        .absolute()
        .top(-tokens::SPACE_2)
        .left(-tokens::SPACE_2)
        .size(HANDLE + tokens::SPACE_2 * 2.)
        .rounded_full()
        .border(tokens::SPACE_2)
        .border_color(line)
        .when(!disabled && !shows, |d| {
            d.group_hover(group.clone(), move |d| d.border_color(near))
                .group_active(group.clone(), move |d| d.border_color(near))
        });
    SliderThumb::new(state)
        .start(lower)
        .disabled(disabled)
        .role(Role::Slider)
        .aria_label(name)
        .aria_orientation(Orientation::Horizontal)
        .aria_numeric_value(f64::from(at))
        .aria_min_numeric_value(f64::from(least))
        .aria_max_numeric_value(f64::from(most))
        .aria_numeric_value_step(f64::from(step))
        .absolute()
        .top((BAR - HANDLE) / 2.)
        .inset_s(relative(place), cx)
        .ms(-HANDLE / 2., cx)
        .size(HANDLE)
        .p(tokens::LINE)
        .rounded_full()
        .bg(c.primary.opacity(0.5))
        .group(group)
        .child(ring)
        .child(div().size_full().rounded_full().bg(c.knob))
        // One that is disabled while it has the focus keeps it, so that Tab goes on from there.
        .when(!disabled || focus.is_focused(window), |d| {
            d.track_focus(&focus.clone().tab_index(0).tab_stop(!disabled))
        })
        .when(!disabled, |d| {
            let (focus, state) = (focus.clone(), state.clone());
            let (more, less, set, key) = (go.clone(), go.clone(), go.clone(), go);
            d.key_context(keys::ARROWS)
                // gpui-kit ends a press here before the focus would move.
                .capture_any_mouse_down(move |e, window, cx| {
                    if e.button == MouseButton::Left {
                        focus.focus(window, cx);
                    }
                })
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| more(step, window, cx))
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    less(-step, window, cx)
                })
                .on_a11y_action(AccessibleAction::SetValue, move |to, window, cx| {
                    if let Some(ActionData::NumericValue(to)) = to {
                        set(*to as f32 - at, window, cx);
                    }
                })
                .on_key_down(move |e, window, cx| {
                    let by = moved(&e.keystroke, state.read(cx), cx);
                    if let Some(by) = by {
                        cx.stop_propagation();
                        key(by, window, cx);
                    }
                })
        })
}

pub(crate) fn slider(
    state: &Entity<SliderState>,
    name: SharedString,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let c = Theme::of(cx).c;
    let stops = Stops::of(state, window, cx);
    let now = state.read(cx);
    let (value, on) = (now.value(), now.percentage());
    let handles = match value {
        SliderValue::Single(_) => vec![(name, false)],
        SliderValue::Range(..) => {
            let words = hooks().strings;
            vec![
                ((words.lower)(&name).into(), true),
                ((words.upper)(&name).into(), false),
            ]
        }
    };
    let handles: Vec<_> = handles
        .into_iter()
        .zip(&stops.0)
        .map(|((name, lower), focus)| handle(state, name, lower, focus, disabled, window, cx))
        .collect();
    let fill = div()
        .absolute()
        .h_full()
        .inset_s(relative(on.start), cx)
        .inset_e(relative(1. - on.end), cx)
        .rounded_full()
        .bg(c.primary);
    let bar = SliderIndicator::new(state)
        .relative()
        .w_full()
        .h(BAR)
        .rounded_full()
        .bg(c.primary.opacity(0.2))
        .active(|d| d.bg(c.primary.opacity(0.4)))
        .child(fill)
        .children(handles);
    let pressed = state.clone();
    let track = SliderTrack::new(state)
        .disabled(disabled)
        .flex()
        .flex_shrink_0()
        .items_center()
        .w_full()
        .h(tokens::SPACE_24)
        .child(bar)
        .when(!disabled, |d| {
            // The handle that goes to the pointer takes the focus, before it moves. A press on a handle comes after this.
            d.capture_any_mouse_down(move |e, window, cx| {
                if e.button == MouseButton::Left {
                    let state = pressed.read(cx);
                    let upper = state.value().is_range() && !nearer_lower(state, e.position, cx);
                    stops.0[usize::from(upper)].focus(window, cx);
                }
            })
            // What is around the slider leaves the focus there.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        });
    let release = |state: &Entity<SliderState>| {
        let state = state.clone();
        move |_: &MouseUpEvent, _: &mut Window, cx: &mut App| {
            state.update(cx, |state, cx| state.handle_release(cx));
        }
    };
    div()
        .flex()
        .flex_1()
        .items_center()
        .w_full()
        .child(track)
        .when(!disabled, |d| {
            d.on_mouse_up(MouseButton::Left, release(state))
                .on_mouse_up_out(MouseButton::Left, release(state))
        })
}
