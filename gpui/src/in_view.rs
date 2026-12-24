//! A card of many rows of one height inside a page that scrolls: it takes the height of all its rows and builds only
//! the ones in view. [`blocks_in_view`] does the same for groups of known heights. A page that is one long list of unlike rows uses [`LongList`].

use std::fmt;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
pub use crate::long::{LongList, Top, card_row, in_column};
pub use crate::reveal::{Reveal, follow_focus, into_view};
use crate::{keys, kit, tokens};

type Tops = Box<dyn Fn(usize) -> Pixels>;
type Draw = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// The rows of [`rows_in_view`] or [`card_rows`], to draw as a child.
pub struct RowsInView {
    n: usize,
    // Where a row starts below the first; at `n` the height of all.
    top: Tops,
    // Built out of view too: a row with a field, so the keys still reach it.
    keep: Option<usize>,
    draw: Draw,
}

impl fmt::Debug for RowsInView {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RowsInView")
            .field("rows", &self.n)
            .field("height", &(self.top)(self.n))
            .field("keep", &self.keep)
            .finish_non_exhaustive()
    }
}

/// Many rows of one height that draw their own card or have none: only the ones in view are built. `pitch` is the
/// height of a row. `draw` runs while the page is painted, so it gets its data from the closure or through
/// `cx.processor`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// in_view::rows_in_view(10_000, px(44.), |i, _, _| div().h(px(44.)).child(format!("Row {i}")).into_any_element())
/// # }
/// ```
pub fn rows_in_view(
    n: usize,
    pitch: Pixels,
    draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> RowsInView {
    RowsInView {
        n,
        top: Box::new(move |i| pitch * i as f32),
        keep: None,
        draw: Box::new(draw),
    }
}

/// [`rows_in_view`] for blocks of unlike `heights`, such as the groups of a page, `gap` apart.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: Colors) -> impl IntoElement {
/// let (days, head) = ([3, 1, 2], px(32.));
/// let heights = days.map(|n| head + in_view::list_height(n, px(44.)));
/// in_view::blocks_in_view(heights, tokens::SPACE_24, move |day, _, _| {
///     let rows = in_view::list_in_view(days[day], px(44.), kit::ROW_PAD, None, &c, |i, _, _| {
///         div().h(px(44.)).child(format!("Row {i}")).into_any_element()
///     });
///     kit::group(kit::section(format!("Day {day}"), &c), rows).into_any_element()
/// })
/// # }
/// ```
pub fn blocks_in_view(
    heights: impl IntoIterator<Item = Pixels>,
    gap: Pixels,
    draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> RowsInView {
    let mut tops = vec![px(0.)];
    let mut next = px(0.);
    for h in heights {
        next += h + gap;
        tops.push(next);
    }
    let n = tops.len() - 1;
    if n > 0 {
        tops[n] -= gap;
    }
    RowsInView {
        n,
        top: Box::new(move |i| tops[i]),
        keep: None,
        draw: Box::new(draw),
    }
}

/// The height of a [`list_in_view`]: its rows with their separators, and the card's border.
///
/// ```
/// # use tilework_gpui::{gpui_kit::px, in_view};
/// assert_eq!(in_view::list_height(2, px(44.)), px(92.));
/// ```
pub fn list_height(n: usize, row_h: Pixels) -> Pixels {
    (row_h + tokens::LINE) * n as f32 + tokens::LINE * 2.
}

/// [`kit::list`] for many rows of the height `row_h`: the card, and the separators from `inset`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// in_view::list_in_view(10_000, px(44.), kit::ROW_PAD, None, c, |i, _, _| {
///     div().h(px(44.)).child(format!("Row {i}")).into_any_element()
/// })
/// # }
/// ```
pub fn list_in_view(
    n: usize,
    row_h: Pixels,
    inset: Pixels,
    keep: Option<usize>,
    c: &Colors,
    draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> Div {
    let rows = card_rows(n, row_h, inset, true, c, draw);
    kit::card(c).child(RowsInView { keep, ..rows })
}

/// The rows of [`list_in_view`] for a card that also has other children; `first` when no child is above them.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let rows = in_view::card_rows(10_000, px(44.), kit::ROW_PAD, true, c, |i, _, _| {
///     div().h(px(44.)).child(format!("Row {i}")).into_any_element()
/// });
/// kit::card(c).child(rows).child(kit::show_all("all", 20_000, c))
/// # }
/// ```
pub fn card_rows(
    n: usize,
    row_h: Pixels,
    inset: Pixels,
    first: bool,
    c: &Colors,
    draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> RowsInView {
    card_part(0..n, n, row_h, inset, first, c, draw)
}

/// The rows `part` of the `n` in a card that has something between them, such as the text of an open one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let rows = |part| {
///     in_view::card_part(part, 100, px(44.), kit::ROW_PAD, true, c, |i, _, _| {
///         div().h(px(44.)).child(format!("Row {i}")).into_any_element()
///     })
/// };
/// kit::card(c).child(rows(0..8)).child("The text of row 7").child(rows(8..100))
/// # }
/// ```
pub fn card_part(
    part: Range<usize>,
    n: usize,
    row_h: Pixels,
    inset: Pixels,
    first: bool,
    c: &Colors,
    draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
) -> RowsInView {
    let (line, from) = (c.border, part.start);
    rows_in_view(part.len(), row_h + px(1.), move |i, window, cx| {
        let i = from + i;
        let mut row = draw(i, window, cx);
        kit::round_row(&mut row, first && i == 0, i + 1 == n);
        div()
            .flex()
            .flex_col()
            .size_full()
            .when(i > 0, |d| d.child(div().flex_none().ml(inset).h(px(1.)).bg(line)))
            .child(div().flex().flex_col().flex_1().child(row))
            .into_any_element()
    })
}

// The first of `n` that does not pass `before`, which the ones from the start do.
fn first_not(n: usize, before: impl Fn(usize) -> bool) -> usize {
    let (mut low, mut high) = (0, n);
    while low < high {
        let mid = low.midpoint(high);
        if before(mid) {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}

// The rows of `n` that show between `from` and `to`, both measured from the first row's top.
fn shown(top: &dyn Fn(usize) -> Pixels, n: usize, from: Pixels, to: Pixels) -> Range<usize> {
    let end = first_not(n, |i| top(i) < to);
    first_not(end, |i| top(i + 1) <= from)..end
}

impl Element for RowsInView {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style {
            flex_shrink: 0.,
            ..Default::default()
        };
        style.size.width = relative(1.).into();
        style.size.height = (self.top)(self.n).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mask = window.content_mask().bounds;
        let range = shown(
            &self.top,
            self.n,
            mask.top() - bounds.top(),
            mask.bottom() - bounds.top(),
        );
        // One more at each end, for the arrow keys to move to (`keys`).
        let range = range.start.saturating_sub(1)..(range.end + 1).min(self.n);
        let keep = self.keep.filter(|i| *i < self.n && !range.contains(i));
        // Home and End go to a row that is far away.
        let end = keys::end_to_draw(cx).filter(|_| self.n > 0);
        let end = end.map(|last| if last { self.n - 1 } else { 0 });
        let end = end.filter(|i| !range.contains(i) && Some(*i) != keep);
        let (first, last) = (end.filter(|i| *i < range.start), end.filter(|i| *i >= range.end));
        let own = Rc::new(());
        let part = |i| keys::Part {
            own: own.clone(),
            i,
            n: self.n,
            apart: !range.contains(&i),
            first: range.start == 0,
            last: range.end == self.n,
        };
        first
            .into_iter()
            .chain(range.clone())
            .chain(keep)
            .chain(last)
            .map(|i| {
                let row = (self.draw)(i, window, cx);
                let top = (self.top)(i);
                let (w, h) = (bounds.size.width, (self.top)(i + 1) - top);
                let row = div().flex().flex_col().w(w).h(h).child(row);
                let part = part(i);
                let mut row = keys::in_part(row, move || part.clone()).into_any_element();
                let at = point(bounds.left(), bounds.top() + top);
                row.prepaint_as_root(at, size(w.into(), h.into()), window, cx);
                row
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        rows: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in rows {
            row.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{IntoElement, blocks_in_view, div, px, shown};

    #[test]
    fn only_the_rows_in_view_are_built() {
        let at = |top: f32, n, from: f32, to: f32| shown(&|i| px(10.) * i as f32, n, px(from - top), px(to - top));
        assert_eq!(at(0., 100, 0., 50.), 0..5);
        assert_eq!(at(-25., 100, 0., 50.), 2..8);
        assert_eq!(at(30., 100, 0., 50.), 0..2);
        assert_eq!(at(60., 100, 0., 50.), 0..0);
        assert_eq!(at(-2000., 100, 0., 50.), 100..100);
        assert_eq!(at(-980., 100, 0., 50.), 98..100);
        assert_eq!(at(0., 0, 0., 50.), 0..0);
        let blocks = blocks_in_view([px(30.), px(100.), px(20.)], px(10.), |_, _, _| {
            div().into_any_element()
        });
        let at = |from: f32, to: f32| shown(&blocks.top, blocks.n, px(from), px(to));
        assert_eq!((blocks.top)(3), px(170.));
        assert_eq!(at(0., 40.), 0..1);
        assert_eq!(at(40., 160.), 1..3);
        assert_eq!(at(140., 160.), 1..3);
    }
}
