// Keeps the row the keys act on in view: a page asks after it moves its cursor, and the marked row scrolls the page the
// next time it is laid out.
use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::{App, Bounds, ParentElement, Pixels, ScrollHandle, Window, point, px};

const EDGE: Pixels = px(8.);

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
