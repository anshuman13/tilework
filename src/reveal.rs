// Keeps the row the keys act on in view: a page asks after it moves its cursor, and the marked row scrolls the page the
// next time it is laid out.
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarAxis, ScrollbarHandle};
use gpui_kit::prelude::*;
use gpui_kit::{
    Action, AnyElement, App, Bounds, Div, FocusHandle, Pixels, Point, ScrollHandle, SharedString, Size, Stateful,
    Window, canvas, div, fill, linear_color_stop, linear_gradient, point, px,
};

use crate::colours::Colors;
use crate::held::pressed_here;
use crate::{kit, tokens};

const EDGE: Pixels = px(8.);
// What shows of the tab beside the chosen one, so that a press on it goes on.
const BESIDE: Pixels = tokens::SPACE_24;
// The shade at a side where more tabs are.
const SHADE_W: Pixels = tokens::SPACE_16;
const SHADE: f32 = 0.14;

/// Scrolls a page to its marked row. Keep one in the state of the page.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(reveal: &in_view::Reveal, cursor: usize) -> impl IntoElement {
/// let rows = (0..100).map(|i| {
///     let row = div().child(format!("Row {i}"));
///     if i == cursor { reveal.mark(row) } else { row }
/// });
/// kit::page("page", kit::column().children(rows)).track_scroll(&reveal.scroll)
/// # }
/// ```
#[derive(Default)]
pub struct Reveal {
    /// The scroll of the page, for `track_scroll`.
    pub scroll: ScrollHandle,
    due: Rc<Cell<bool>>,
}

impl fmt::Debug for Reveal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reveal")
            .field("offset", &self.scroll.offset())
            .field("due", &self.due.get())
            .finish_non_exhaustive()
    }
}

// How far to move the content along one axis so that `lo..hi` lies inside `from..to`; the start wins when it is longer.
fn shift(lo: Pixels, hi: Pixels, from: Pixels, to: Pixels) -> Pixels {
    if hi > to {
        (to - hi - EDGE).max(from - lo)
    } else if lo < from {
        from - lo + EDGE
    } else {
        px(0.)
    }
}

/// Scrolls so that `b`, a row as laid out in this frame, is in view.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(scroll: &ScrollHandle, row: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
/// in_view::into_view(scroll, row, window, cx);
/// # }
/// ```
pub fn into_view(scroll: &ScrollHandle, b: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let (view, at) = (scroll.bounds(), scroll.offset());
    let next = point(
        at.x + shift(b.left(), b.right(), view.left(), view.right()),
        at.y + shift(b.top(), b.bottom(), view.top(), view.bottom()),
    );
    if next != at {
        scroll.set_offset(next);
        window.defer(cx, |w, _| w.refresh());
    }
}

// Where a control stands, and what shows of the area around it.
#[derive(Clone, Copy, PartialEq)]
struct Spot {
    control: Bounds<Pixels>,
    clip: Bounds<Pixels>,
}

// Sent from the focused control up when a key moved the focus. The control answers where it is, and then each area around
// it scrolls.
#[derive(Clone, Default, PartialEq, Action)]
#[action(namespace = tilework, no_json, no_register)]
pub(crate) struct Show(Cell<Option<Spot>>);

pub(crate) fn init(cx: &mut App) {
    cx.intercept_keystrokes(|event, window, cx| {
        let held = event.keystroke.modifiers;
        let moves = [
            "tab", "up", "down", "left", "right", "home", "end", "pageup", "pagedown",
        ];
        if held.control || held.alt || held.platform || !moves.contains(&event.keystroke.key.as_str()) {
            return;
        }
        let before = window.focused(cx);
        // Once the key has done its work.
        window.defer(cx, move |window, cx| {
            if let Some(now) = window.focused(cx).filter(|now| Some(now) != before.as_ref()) {
                now.dispatch_action(&Show::default(), window, cx);
            }
        });
    })
    .detach();
}

// Has a control tell the areas around it where it is. The controls of gpui-kit, and ours that end in `a11y_disabled`, tell
// it in gpui-kit's own way, which a `Stateful<Div>` cannot use. `own` is the focus of a part that has other controls in it.
pub(crate) fn placed<E: ParentElement + InteractiveElement>(control: E, own: Option<FocusHandle>) -> E {
    let spot = Rc::new(Cell::new(None));
    let seen = spot.clone();
    pressed_here(control)
        .on_prepaint(move |control, window, _| {
            let clip = window.content_mask().bounds;
            seen.set(Some(Spot { control, clip }));
        })
        .on_action(move |show: &Show, window, cx| {
            if show.0.get().is_none() && own.as_ref().is_none_or(|own| own.is_focused(window)) {
                show.0.set(spot.get());
            }
            cx.propagate();
        })
}

// gpui-kit scrolls a control just to the edge, where the outline of a field is cut. This goes on by `EDGE`.
struct WithRoom<H>(H);

impl<H: ScrollbarHandle> ScrollbarHandle for WithRoom<H> {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.viewport_bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        self.0.offset()
    }

    fn set_offset(&self, to: Point<Pixels>) {
        let room = if to.y < self.offset().y { -EDGE } else { EDGE };
        let end = (self.viewport_bounds().size.height - self.content_size().height).min(px(0.));
        self.0.set_offset(point(to.x, (to.y + room).clamp(end, px(0.))));
    }

    fn content_size(&self) -> Size<Pixels> {
        self.0.content_size()
    }
}

/// Has a scroll area of your own scroll to a control in it that Tab or an arrow key reaches. A click never scrolls it.
/// It finds the controls of this library and of gpui-kit, but no `div` with a `tab_index` of its own.
/// [`kit::page`](crate::kit::page), [`LongList`](crate::in_view::LongList) and [`Modal`](crate::Modal) do this by
/// themselves.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(scroll: &ScrollHandle) -> impl IntoElement {
/// let area = div().id("stops").h(px(200.)).overflow_y_scroll().track_scroll(scroll);
/// in_view::follow_focus(area, scroll).child(Button::new("add", "Add a stop"))
/// # }
/// ```
pub fn follow_focus<E: InteractiveElement>(area: E, scroll: &(impl ScrollbarHandle + Clone)) -> E {
    let kits = Rc::new(WithRoom(scroll.clone()));
    let scroll = scroll.clone();
    Scrollbar::bind_scroll_parent(area, kits, ScrollbarAxis::Vertical).on_action(move |show: &Show, window, cx| {
        cx.propagate();
        let view = scroll.viewport_bounds();
        // What opens over the area, such as a dialog, is not in it.
        let Some(mut spot) = show.0.get().filter(|s| s.clip.intersect(&view) == s.clip) else {
            return;
        };
        let by = shift(spot.control.top(), spot.control.bottom(), view.top(), view.bottom());
        if by != px(0.) {
            let at = scroll.offset();
            let end = (view.size.height - scroll.content_size().height).min(px(0.));
            let to = (at.y + by).clamp(end, px(0.));
            scroll.set_offset(point(at.x, to));
            spot.control.origin.y += to - at.y;
            window.refresh();
        }
        // An area around this one shows what this one shows of it.
        spot.control = spot.control.intersect(&view);
        show.0.set(Some(spot));
    })
}

// `follow_focus` along the other axis. What is wider than the area, such as a row of it, stays where it is.
pub(crate) fn follow_focus_sideways<E: InteractiveElement>(area: E, scroll: &ScrollHandle) -> E {
    let kits = Rc::new(scroll.clone());
    let scroll = scroll.clone();
    Scrollbar::bind_scroll_parent(area, kits, ScrollbarAxis::Horizontal).on_action(move |show: &Show, window, cx| {
        cx.propagate();
        let view = scroll.bounds();
        let Some(mut spot) = show.0.get().filter(|s| s.clip.intersect(&view) == s.clip) else {
            return;
        };
        let by = shift(spot.control.left(), spot.control.right(), view.left(), view.right());
        if by != px(0.) && spot.control.size.width <= view.size.width {
            let at = scroll.offset();
            let to = (at.x + by).clamp(-scroll.max_offset().x, px(0.));
            scroll.set_offset(point(to, at.y));
            spot.control.origin.x += to - at.x;
            window.refresh();
        }
        spot.control = spot.control.intersect(&view);
        show.0.set(Some(spot));
    })
}

#[derive(PartialEq)]
struct Tabs {
    at: usize,
    names: Vec<SharedString>,
    wide: Pixels,
}

// A row of tabs that scrolls sideways. It keeps the chosen one in view until the user scrolls it away, and goes back to it
// when another is chosen or the tabs or the width change.
#[derive(Clone, Default)]
pub(crate) struct TabRow {
    scroll: ScrollHandle,
    seen: Rc<RefCell<Option<Tabs>>>,
}

impl TabRow {
    // The tab at `i` of `n`. The chosen one is as wide as what has to be in view, which moves no other tab.
    pub(crate) fn tab(&self, i: usize, n: usize, on: bool, tab: impl IntoElement) -> AnyElement {
        if !on {
            return tab.into_any_element();
        }
        div()
            .flex()
            .flex_none()
            .when(i > 0, |d| d.ml(-BESIDE).pl(BESIDE))
            .when(i + 1 < n, |d| d.mr(-BESIDE).pr(BESIDE))
            .child(tab)
            .into_any_element()
    }

    // For the element whose first children are the tabs.
    pub(crate) fn scrolls(&self, row: Stateful<Div>) -> Stateful<Div> {
        kit::sideways(row, &self.scroll)
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
    }

    // Puts what keeps the chosen tab in view and the shades around `row`, which `scrolls`.
    pub(crate) fn draw(&self, row: impl IntoElement, at: Option<usize>, names: Vec<SharedString>, c: &Colors) -> Div {
        let Self { scroll, seen } = self.clone();
        // Laid out before the row, which then scrolls in the same frame.
        let watch = canvas(
            move |area, _, _| {
                let wide = area.size.width;
                let now = at.filter(|at| *at < names.len()).map(|at| Tabs { at, names, wide });
                if let Some(now) = &now
                    && (seen.borrow().as_ref() != Some(now) || shows(&scroll, now.at))
                {
                    scroll.scroll_to_item(now.at);
                }
                seen.replace(now);
            },
            |_, (), _, _| {},
        );
        let (scroll, color) = (self.scroll.clone(), c.fg);
        let shades = canvas(
            |_, _, _| (),
            move |area, (), window, _| {
                let (x, end) = (scroll.offset().x, -scroll.max_offset().x);
                let mut side = area;
                side.size.width = SHADE_W.min(area.size.width / 2.);
                let mut shade = |side, angle| {
                    let (from, to) = (color.opacity(SHADE), color.opacity(0.));
                    let shade = linear_gradient(angle, linear_color_stop(from, 0.), linear_color_stop(to, 1.));
                    window.paint_quad(fill(side, shade));
                };
                if x < px(-0.5) {
                    shade(side, 90.);
                }
                if x > end + px(0.5) {
                    side.origin.x = area.right() - side.size.width;
                    shade(side, 270.);
                }
            },
        );
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(watch.absolute().inset_0())
            .child(row)
            .child(shades.absolute().inset_0().bottom(tokens::LINE))
    }

    // Has a plain wheel move the tabs too. At their end the wheel goes on to what is around them.
    pub(crate) fn wheel(&self, row: Stateful<Div>) -> Stateful<Div> {
        let scroll = self.scroll.clone();
        row.on_scroll(move |event, window, cx| {
            let by = event.delta.pixel_delta(window.line_height());
            let at = scroll.offset();
            let to = (at.x + by.y).clamp(-scroll.max_offset().x, px(0.));
            if by.y.abs() > by.x.abs() && to != at.x {
                scroll.set_offset(point(to, at.y));
                cx.stop_propagation();
                window.refresh();
            }
        })
    }
}

// Whether the child at `i` was in view in the last frame and has not been scrolled away since.
fn shows(scroll: &ScrollHandle, i: usize) -> bool {
    let (view, x) = (scroll.bounds(), scroll.offset().x);
    scroll
        .bounds_for_item(i)
        .is_some_and(|b| b.left() + x >= view.left() - px(0.5) && b.right() + x <= view.right() + px(0.5))
}

impl Reveal {
    /// Asks for the marked row to be in view at the next frame.
    pub fn ask(&self) {
        self.due.set(true);
    }

    /// Back to the start, where a page's add and search fields are.
    pub fn top(&self) {
        self.due.set(false);
        self.scroll.set_offset(point(px(0.), px(0.)));
    }

    /// Marks the row the keys act on.
    pub fn mark<E: ParentElement>(&self, el: E) -> E {
        let (scroll, due) = (self.scroll.clone(), self.due.clone());
        el.on_prepaint(move |b, window, cx| {
            if !due.take() {
                return;
            }
            into_view(&scroll, b, window, cx);
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_only_what_is_out_of_view() {
        let at = |lo: f32, hi: f32| shift(px(lo), px(hi), px(100.), px(500.));
        assert_eq!(at(120., 160.), px(0.));
        assert_eq!(at(480., 520.), px(-28.));
        assert_eq!(at(60., 100.), px(48.));
        assert_eq!(at(120., 900.), px(-20.));
    }
}
