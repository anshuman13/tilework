//! A table whose headings sort it: the first column takes the room that is left, the others have a fixed width, so that
//! every row lines up with the headings. A value that is wider widens its column. In a table under 700 px the `wide_only` columns go. One that is still too narrow
//! for its columns scrolls sideways, so that the first keeps room for its text.

use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::in_view::card_rows;
use crate::keys::{Stop, kept_focus};
use crate::kit::tab_stop;
use crate::menu::{Entry, on_right_click};
use crate::reveal::follow_focus_sideways;
use crate::said::{said, say_plain};
use crate::theme::Theme;
use crate::tip::{Cut, tip_if};
use crate::{kit, tokens};

const WIDE: Pixels = px(700.);
const ROW_H: Pixels = px(52.);
// The least room for the text of the first column.
const FIRST_W: Pixels = px(96.);
const GAP: Pixels = tokens::SPACE_16;

/// The order of a table: the page keeps it and sorts its rows by it.
///
/// ```
/// use tilework_gpui::table::Sort;
/// let sort = Sort::down("price");
/// let mut prices = [Some(3.), None, Some(5.)];
/// prices.sort_by(|a, b| sort.numbers(*a, *b));
/// assert_eq!(prices, [Some(5.), Some(3.), None]);
///
/// let sort = Sort::up("name");
/// let mut names = ["Day 10", "Oslo", "Day 2"];
/// names.sort_by(|a, b| sort.words(a, b));
/// assert_eq!(names, ["Day 2", "Day 10", "Oslo"]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sort {
    /// The key of the column that sorts.
    pub by: &'static str,
    /// Smallest or A first.
    pub up: bool,
}

impl Sort {
    /// Starts at the largest number, or at Z.
    pub const fn down(by: &'static str) -> Self {
        Self { by, up: false }
    }

    /// Starts at the smallest number, or at A.
    pub const fn up(by: &'static str) -> Self {
        Self { by, up: true }
    }

    // A click on the active heading turns the order around; another one starts at its largest number or at A.
    fn click(self, col: &Column) -> Self {
        Self {
            by: col.key,
            up: if self.by == col.key {
                !self.up
            } else {
                col.width.is_none()
            },
        }
    }

    /// Compares two numbers in this order. Unknown numbers come last in both orders.
    pub fn numbers(self, a: Option<f64>, b: Option<f64>) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) if self.up => a.total_cmp(&b),
            (Some(a), Some(b)) => b.total_cmp(&a),
            _ => a.is_none().cmp(&b.is_none()),
        }
    }

    /// Compares two texts in this order, as `Hooks::word_order` does: "Day 2" is before "Day 10", and capitals count only
    /// between texts that are otherwise the same.
    pub fn words(self, a: &str, b: &str) -> Ordering {
        let order = (hooks().word_order)(a, b).then_with(|| a.cmp(b));
        if self.up { order } else { order.reverse() }
    }
}

/// A column of a table. A key that is empty makes a heading that does not sort.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::table::Column;
/// let heading = String::from("Nights"); // known only when the app runs
/// let columns = [
///     Column::first("Trip", "name"),
///     Column::new("", "nights", px(80.)).label(heading).wide_only(),
/// ];
/// ```
#[derive(Debug, Clone)]
pub struct Column {
    label: SharedString,
    // Empty for a column that does not sort.
    key: &'static str,
    // None for the first column, whose text stands at the left.
    width: Option<Pixels>,
    wide_only: bool,
}

impl Column {
    /// The first column, with text at the left, which takes the room that is left and at least 96px. A heading that is too
    /// long for its column ends in an ellipsis and shows in full in a tooltip.
    pub const fn first(label: &'static str, key: &'static str) -> Self {
        Self {
            label: SharedString::new_static(label),
            key,
            width: None,
            wide_only: false,
        }
    }

    /// A column of this width, with its values at the right and digits of one width. It gets wider for a value that does not
    /// fit, so that a number is never cut.
    pub const fn new(label: &'static str, key: &'static str, width: Pixels) -> Self {
        Self {
            label: SharedString::new_static(label),
            key,
            width: Some(width),
            wide_only: false,
        }
    }

    /// Another heading, for one that is known only when the app runs, such as a translated one.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = text.into();
        self
    }

    /// Left out of a narrow table.
    pub const fn wide_only(mut self) -> Self {
        self.wide_only = true;
        self
    }

    // `needs` is the width of its widest value so far.
    fn cell(&self, needs: Pixels) -> Div {
        let cell = div().flex().items_center().min_w_0();
        match self.width {
            Some(w) => cell.flex_none().w(w.max(needs)).justify_end(),
            None => cell.flex_1(),
        }
    }

    fn least(&self, needs: Pixels) -> Pixels {
        self.width.map_or(FIRST_W, |w| w.max(needs))
    }
}

// What a column was found to need when it was laid out.
#[derive(Clone, Copy, Default)]
struct Fit {
    // The widest value that did not fit. It never gets less, so that the columns stay still while the rows scroll.
    needs: Pixels,
    // Whether its heading is cut.
    cut: bool,
}

// Keeps what `change` finds about the column `at`, and draws the table again if that is new.
fn refit(fits: &Entity<Vec<Fit>>, at: usize, cx: &mut App, change: impl Fn(&mut Fit) -> bool + 'static) {
    let mut fit = fits.read(cx).get(at).copied().unwrap_or_default();
    if change(&mut fit) {
        let fits = fits.clone();
        cx.defer(move |cx| {
            fits.update(cx, |fits, cx| {
                if fits.get_mut(at).is_some_and(change) {
                    cx.notify();
                }
            });
        });
    }
}

/// A row: its frame with an id and what a click does, and a cell for every column, also those a narrow table leaves
/// out.
pub struct Row<F = Stateful<Div>> {
    /// The row, such as a `div` with an id and `on_click`, or a [`kit::stop`]; the table adds the cells and the height.
    pub frame: F,
    /// One for each column, in their order.
    pub cells: Vec<AnyElement>,
}

impl<F> fmt::Debug for Row<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Row")
            .field("cells", &self.cells.len())
            .finish_non_exhaustive()
    }
}

/// A number at the right of its column, with a muted one under it. The column gets wider when one of them does not fit.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::table;
/// # fn example(c: &Colors) -> impl IntoElement {
/// table::number("4,200", c.fg_strong, Some("+1.5%".into()), c)
/// # }
/// ```
pub fn number(text: impl Into<SharedString>, color: Hsla, under: Option<String>, c: &Colors) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_end()
        .whitespace_nowrap()
        .font_features(tokens::even_digits())
        .child(div().text_color(color).child(said(text)))
        .children(under.map(|u| {
            div()
                .text_size(tokens::TEXT_SMALL)
                .text_color(c.fg_muted)
                .child(said(u))
        }))
        .into_any_element()
}

type Pick = Rc<dyn Fn(&Sort, &mut Window, &mut App)>;
type Draw = Box<dyn Fn(usize, &mut Window, &mut App) -> Row<Stop>>;
type Menu = Box<dyn Fn(usize) -> Option<(String, Vec<Entry>)>>;

/// A table with headings that sort, made with `table`. Tab reaches those headings, and Enter or Space presses one. It
/// scrolls sideways when its columns do not fit. When a column with the focus goes, the nearest heading gets it. A
/// heading that is cut shows in full in a tooltip, under the pointer and on the focus from the keyboard.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    label: Option<SharedString>,
    columns: Rc<[Column]>,
    sort: Sort,
    pick: Pick,
    n: usize,
    draw: Draw,
    menu: Option<Menu>,
    foot: Option<AnyElement>,
}

impl fmt::Debug for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Table")
            .field("id", &self.id)
            .field("columns", &self.columns)
            .field("sort", &self.sort)
            .field("rows", &self.n)
            .finish_non_exhaustive()
    }
}

/// `n` rows that are in the order of `sort` already; `pick` keeps the new order after a click on a heading. `draw` runs
/// for the rows in view only: both get at the page through `cx.processor`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::table::{self, Column, Row, Sort};
/// # fn example(sort: Sort, c: &Colors) -> impl IntoElement {
/// const COLUMNS: &[Column] = &[
///     Column::first("Trip", "name"),
///     Column::new("Price", "price", px(110.)),
/// ];
/// let c = *c;
/// let mut trips = [("Oslo", 4200.), ("Bergen", 7950.)];
/// trips.sort_by(|a, b| match sort.by {
///     "name" => sort.words(a.0, b.0),
///     _ => sort.numbers(Some(a.1), Some(b.1)),
/// });
/// table::table(
///     "trips",
///     COLUMNS,
///     sort,
///     |sort, _, _| println!("sort by {}", sort.by),
///     trips.len(),
///     move |i, _, _| Row {
///         frame: kit::row(i, &c),
///         cells: vec![
///             kit::cut(trips[i].0).into_any_element(),
///             table::number(trips[i].1.to_string(), c.fg, None, &c),
///         ],
///     },
/// )
/// # }
/// ```
pub fn table<F: Into<Stop>>(
    id: impl Into<ElementId>,
    columns: impl Into<Rc<[Column]>>,
    sort: Sort,
    pick: impl Fn(&Sort, &mut Window, &mut App) + 'static,
    n: usize,
    draw: impl Fn(usize, &mut Window, &mut App) -> Row<F> + 'static,
) -> Table {
    Table {
        id: id.into(),
        label: None,
        columns: columns.into(),
        sort,
        pick: Rc::new(pick),
        n,
        draw: Box::new(move |i, window, cx| {
            let Row { frame, cells } = draw(i, window, cx);
            let frame = frame.into();
            Row { frame, cells }
        }),
        menu: None,
        foot: None,
    }
}

impl Table {
    /// What a screen reader calls it, such as the title over it.
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }

    /// What a right click on a row offers, with a key of its own for each row.
    pub fn menu(mut self, of: impl Fn(usize) -> Option<(String, Vec<Entry>)> + 'static) -> Self {
        self.menu = Some(Box::new(of));
        self
    }

    /// A last line in the card, such as "Show all 40".
    pub fn foot(mut self, el: Option<impl IntoElement>) -> Self {
        self.foot = el.map(IntoElement::into_any_element);
        self
    }
}

// The key of a column, or its heading when it does not sort.
type Name = (&'static str, SharedString);

fn name(col: &Column) -> Name {
    let label = if col.key.is_empty() {
        col.label.clone()
    } else {
        "".into()
    };
    (col.key, label)
}

// The focus of each column. When the one that has it no longer shows, the nearest heading that `takes` it gets it.
fn heading_focus(
    id: &ElementId,
    columns: &[Column],
    takes: impl Fn(usize) -> bool,
    shows: impl Fn(usize) -> bool,
    window: &mut Window,
    cx: &mut App,
) -> Vec<FocusHandle> {
    let kept = window.use_keyed_state((id.clone(), "focus"), cx, |_, _| Vec::<(Name, FocusHandle)>::new());
    let before = kept.read(cx).clone();
    let names: Vec<_> = columns.iter().map(name).collect();
    let now = kept_focus(before.clone(), &names, cx);
    let place = |focus: &FocusHandle| now.iter().position(|(_, at)| at == focus);
    let had = before.iter().position(|(_, focus)| focus.is_focused(window));
    if let Some(had) = had.filter(|had| !place(&before[*had].1).is_some_and(&shows)) {
        let mut near: Vec<_> = (0..before.len()).collect();
        // Of two that are as near, the one after it.
        near.sort_by_key(|at| (at.abs_diff(had), at < &had));
        let near = near.into_iter().filter_map(|at| place(&before[at].1));
        if let Some(to) = near.chain(0..now.len()).find(|at| takes(*at)) {
            // Before the headings are drawn, so that no frame is without the focus.
            now[to].1.focus(window, cx);
        }
    }
    let all = now.iter().map(|(_, focus)| focus.clone()).collect();
    kept.update(cx, |kept, _| *kept = now);
    all
}

// The heading at the place `i` among those that show, of the column `at`, with its focus if it can have it.
fn heading(
    (i, at): (usize, usize),
    col: &Column,
    sort: Sort,
    pick: &Pick,
    fits: &Entity<Vec<Fit>>,
    focus: Option<FocusHandle>,
    cx: &App,
) -> Stateful<Div> {
    let c = &Theme::of(cx).c;
    let fit = fits.read(cx).get(at).copied().unwrap_or_default();
    let cut = Cut::default();
    let (seen, fits) = (cut.clone(), fits.clone());
    let cell = col
        .cell(fit.needs)
        .on_children_prepainted(move |_, _, cx| {
            let now = seen.get();
            refit(&fits, at, cx, move |fit| std::mem::replace(&mut fit.cut, now) != now);
        })
        .id(("heading", i))
        .role(Role::ColumnHeader)
        .aria_label(col.label.clone())
        .aria_column_index(i);
    // A cut one ends where the numbers do.
    let label = kit::name_in(col.label.clone(), &cut).when(fit.cut && col.width.is_some(), |d| d.text_right());
    let text = div()
        .id(col.label.clone())
        .flex()
        .items_center()
        .min_w_0()
        .gap(tokens::SPACE_2);
    // Room for the ring, which stands outside the column so that the label keeps its edge.
    let ringed = |text: Stateful<Div>| {
        text.py(tokens::SPACE_4 - px(1.))
            .px(tokens::SPACE_4)
            .mx(-(tokens::SPACE_4 + px(1.)))
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(transparent_black())
    };
    if col.key.is_empty() {
        let text = tip_if(text.child(label), col.label.clone(), cut);
        // The keys come to it only to read the rest.
        let text = match focus {
            Some(focus) => {
                let text = ringed(text).role(Role::Label).aria_value(col.label.clone());
                tab_stop(text, c).track_focus(&focus)
            }
            None => text,
        };
        return cell.child(text);
    }
    let arrow = (sort.by == col.key).then(|| {
        let name = if sort.up { "arrow-up" } else { "arrow-down" };
        kit::icon(name, px(12.), c.fg_strong)
    });
    // The arrow stands on the side away from the numbers, so the label keeps their edge.
    let (before, after) = if col.width.is_some() {
        (arrow, None)
    } else {
        (None, arrow)
    };
    let (next, pick, strong) = (sort.click(col), pick.clone(), c.fg_strong);
    let words = hooks().strings;
    let order = if sort.up { words.sorted_up } else { words.sorted_down };
    let button = ringed(text)
        .role(Role::Button)
        .aria_label(col.label.clone())
        .cursor_pointer()
        .hover(move |d| d.text_color(strong))
        .when(sort.by == col.key, |d| d.text_color(strong).aria_description(order))
        .on_click(move |_, window, cx| pick(&next, window, cx))
        .children(before)
        .child(label)
        .children(after);
    let button = tab_stop(tip_if(button, col.label.clone(), cut), c);
    cell.child(button.when_some(focus, |d, focus| d.track_focus(&focus)))
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let wide = window.use_keyed_state(self.id.clone(), cx, |_, _| true);
        let is_wide = *wide.read(cx);
        let scroll = window.use_keyed_state((self.id.clone(), "sideways"), cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let (columns, draw, menu, n) = (self.columns, self.draw, self.menu, self.n);
        let fits = window.use_keyed_state((self.id.clone(), "fits"), cx, |_, _| vec![]);
        if fits.read(cx).len() != columns.len() {
            fits.update(cx, |fits, _| *fits = vec![Fit::default(); columns.len()]);
        }
        let needs: Vec<_> = fits.read(cx).iter().map(|fit| fit.needs).collect();
        let shows = |at: usize| is_wide || !columns[at].wide_only;
        let shown: Vec<_> = (0..columns.len()).filter(|at| shows(*at)).collect();
        let stops = columns.iter().zip(fits.read(cx));
        let stops: Vec<_> = stops.map(|(col, fit)| !col.key.is_empty() || fit.cut).collect();
        let focus = heading_focus(&self.id, &columns, |at| shows(at) && stops[at], shows, window, cx);
        let count = shown.len();
        let widths = shown.iter().map(|at| columns[*at].least(needs[*at]));
        // The gaps between them, the rows' padding and the card's border.
        let least = widths.fold(px(0.), |sum, w| sum + w + GAP) - GAP + (kit::ROW_PAD + tokens::LINE) * 2.;
        let places = shown.into_iter().enumerate();
        let head: Vec<_> = places
            .map(|(i, at)| {
                let (stop, focus) = (stops[at], focus[at].clone());
                // One that is no longer cut keeps the focus until the user moves it.
                let focus = (stop || focus.is_focused(window)).then(|| focus.tab_index(0).tab_stop(stop));
                heading((i, at), &columns[at], self.sort, &self.pick, &fits, focus, cx)
            })
            .collect();
        let rows = card_rows(self.n, ROW_H, kit::ROW_PAD, true, &c, move |i, window, cx| {
            let row = draw(i, window, cx);
            let cells = columns
                .iter()
                .zip(row.cells)
                .enumerate()
                .filter(|(_, (col, _))| is_wide || !col.wide_only)
                .enumerate()
                .map(|(i, (at, (col, cell)))| {
                    let role = if col.width.is_none() {
                        Role::RowHeader
                    } else {
                        Role::Cell
                    };
                    let (fits, least) = (fits.clone(), col.least(needs[at]));
                    let place = col.cell(needs[at]).when(col.width.is_some(), |d| {
                        d.font_features(tokens::even_digits())
                            .on_children_prepainted(move |parts, _, cx| {
                                let wide = parts.iter().fold(px(0.), |most, part| most.max(part.size.width)).ceil();
                                if wide > least {
                                    refit(&fits, at, cx, move |fit| {
                                        let more = wide > fit.needs;
                                        fit.needs = fit.needs.max(wide);
                                        more
                                    });
                                }
                            })
                    });
                    place
                        .id(("cell", i))
                        .role(role)
                        .aria_column_index(i)
                        .child(say_plain(cell))
                });
            let row = row
                .frame
                .role(Role::Row)
                // After the headings.
                .aria_row_index(i + 1)
                .flex()
                .items_center()
                .gap(GAP)
                .h(ROW_H)
                .px(kit::ROW_PAD)
                .children(cells);
            match menu.as_ref().and_then(|of| of(i)) {
                // The card rounds only a row that stands in it by itself.
                Some((key, entries)) => {
                    on_right_click(&key, kit::round_ends(row, i == 0, i + 1 == n), Rc::new(entries))
                }
                None => row.into_any_element(),
            }
        });
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w(least)
            .gap(tokens::SPACE_4)
            .child(
                div()
                    .id("headings")
                    .role(Role::Row)
                    .aria_row_index(0)
                    .flex()
                    .items_center()
                    .gap(GAP)
                    // The rows' padding and the card's border.
                    .px(kit::ROW_PAD + px(1.))
                    .whitespace_nowrap()
                    .text_size(tokens::TEXT_SMALL)
                    .text_color(c.fg_muted)
                    .children(head),
            )
            .child(kit::card(&c).child(rows).children(self.foot.map(|foot| {
                div()
                    .flex()
                    .flex_col()
                    .when(self.n > 0, |d| d.child(div().ml(kit::ROW_PAD).h(px(1.)).bg(c.border)))
                    .child(foot)
            })));
        let area = div()
            .id("sideways")
            .w_full()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .child(body);
        div()
            .id(self.id)
            .role(Role::Table)
            .when_some(self.label, |d, label| d.aria_label(label))
            .aria_row_count(self.n + 1)
            .aria_column_count(count)
            .child(follow_focus_sideways(kit::sideways(area, &scroll), &scroll))
            .on_prepaint(move |b, _, cx| {
                let now = b.size.width >= WIDE;
                if *wide.read(cx) != now {
                    cx.defer(move |cx| {
                        wide.update(cx, |wide, cx| {
                            *wide = now;
                            cx.notify();
                        });
                    });
                }
            })
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;
    use crate::hooks::{Hooks, set};

    const NAME: Column = Column::first("Name", "name");
    const DAY: Column = Column::new("Today", "day", px(72.));

    #[test]
    fn a_heading_turns_its_own_order_and_starts_another() {
        let value = Sort::down("value");
        assert_eq!(value.click(&DAY), Sort::down("day"));
        assert_eq!(value.click(&DAY).click(&DAY), Sort::up("day"));
        assert_eq!(value.click(&NAME), Sort::up("name"));
        assert_eq!(value.click(&NAME).click(&NAME), Sort::down("name"));
    }

    #[test]
    fn unknown_numbers_are_last_in_both_orders() {
        let sorted = |sort: Sort| {
            let mut v = [None, Some(1.), Some(3.), None, Some(-2.)];
            v.sort_by(|a, b| sort.numbers(*a, *b));
            v
        };
        assert_eq!(sorted(Sort::down("x")), [Some(3.), Some(1.), Some(-2.), None, None]);
        assert_eq!(sorted(Sort::up("x")), [Some(-2.), Some(1.), Some(3.), None, None]);
    }

    // Sorts the names from both ends, and in both orders.
    fn assert_order(names: &[&str]) {
        let back: Vec<_> = names.iter().rev().copied().collect();
        for (sort, expected) in [(Sort::up("x"), names), (Sort::down("x"), &back)] {
            for start in [names, &back] {
                let mut sorted = start.to_vec();
                sorted.sort_by(|a, b| sort.words(a, b));
                assert_eq!(sorted, expected);
            }
        }
    }

    #[test]
    fn digits_in_a_name_sort_by_their_value() {
        assert_order(&["", "2 nights", "10 nights", "apple", "Beta"]);
        assert_order(&["Day", "Day 1", "Day 2", "Day 10", "Days 1"]);
        assert_order(&["Room 2 east", "Room 2 west", "Room 10 east"]);
        assert_order(&["1.2.10", "1.10.2", "1.10.11"]);
        assert_order(&["#1", "1", "a#1", "a1", "aa"]);
    }

    #[test]
    fn digits_too_long_for_a_number_sort_by_their_value() {
        let nines = "9".repeat(400);
        let one_more = format!("1{}", "0".repeat(400));
        let zeros = format!("{}8", "0".repeat(500));
        assert_order(&[
            &zeros,
            "9",
            "18446744073709551615",
            "18446744073709551616",
            &nines,
            &one_more,
        ]);
    }

    #[test]
    fn names_that_differ_in_capitals_or_zeros_keep_one_order() {
        assert_order(&[
            "Day 0", "Day 01", "Day 1", "day 1", "Day 002", "Day 02", "Day 2", "Day 010",
        ]);
        assert_order(&["OSLO", "Oslo", "oslo", "Oslo 1", "oslo 2"]);
        assert_eq!(Sort::up("x").words("Oslo", "Oslo"), Ordering::Equal);
    }

    #[test]
    fn the_order_holds_between_any_three_names() {
        let parts = [
            "",
            "0",
            "00",
            "2",
            "02",
            "10",
            "a",
            "A",
            "É",
            "å",
            " ",
            "-",
            "٣",
            "99999999999999999999999",
        ];
        let mut names: Vec<String> = Vec::new();
        for a in parts {
            for b in parts {
                names.extend(["", "b", "7"].map(|c| format!("{a}{b}{c}")));
            }
        }
        names.sort();
        names.dedup();
        for sort in [Sort::up("x"), Sort::down("x")] {
            let table: Vec<Vec<_>> = names
                .iter()
                .map(|a| names.iter().map(|b| sort.words(a, b)).collect())
                .collect();
            for a in 0..names.len() {
                for b in 0..names.len() {
                    assert_eq!(table[a][b], table[b][a].reverse(), "{:?} {:?}", names[a], names[b]);
                    assert_eq!(table[a][b].is_eq(), a == b, "{:?} {:?}", names[a], names[b]);
                    if table[a][b].is_lt() {
                        for c in 0..names.len() {
                            assert!(
                                !table[b][c].is_lt() || table[a][c].is_lt(),
                                "{:?} {:?} {:?}",
                                names[a],
                                names[b],
                                names[c]
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn an_app_can_give_the_order_of_its_language() {
        assert_order(&["Oslo", "Zoo", "Ålesund"]);
        assert_order(&["Zoo", "Ålesund", "Ærø"]);
        set(Hooks {
            word_order: |a, b| {
                let key = |s: &str| s.replace('Æ', "{").replace('Ø', "|").replace('Å', "}");
                key(a).cmp(&key(b))
            },
            ..Hooks::default()
        });
        assert_order(&["Zoo", "Ærø", "Ålesund"]);
        set(Hooks {
            word_order: |_, _| Ordering::Equal,
            ..Hooks::default()
        });
        assert_order(&["Oslo", "oslo"]);
        set(Hooks::default());
    }
}
