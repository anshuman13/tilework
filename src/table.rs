//! A table whose headings sort it: the first column takes the room that is left, the others have a fixed width, so that
//! every row lines up with the headings. In a table under 700 px the `wide_only` columns go. One that is still too narrow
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
use crate::kit::tab_stop;
use crate::menu::{Entry, on_right_click};
use crate::reveal::follow_focus_sideways;
use crate::said::{said, say_plain};
use crate::theme::Theme;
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

    /// Compares two texts in this order, without regard to capitals.
    pub fn words(self, a: &str, b: &str) -> Ordering {
        let order = a.to_lowercase().cmp(&b.to_lowercase());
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
    /// The first column, with text at the left, which takes the room that is left and at least 96px.
    pub const fn first(label: &'static str, key: &'static str) -> Self {
        Self {
            label: SharedString::new_static(label),
            key,
            width: None,
            wide_only: false,
        }
    }

    /// A column of a fixed width, with its values at the right and digits of one width.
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

    fn cell(&self) -> Div {
        let cell = div().flex().items_center().min_w_0();
        match self.width {
            Some(w) => cell.flex_none().w(w).justify_end(),
            None => cell.flex_1(),
        }
    }

    fn least(&self) -> Pixels {
        self.width.unwrap_or(FIRST_W)
    }
}

/// A row: its frame with an id and what a click does, and a cell for every column, also those a narrow table leaves
/// out.
pub struct Row {
    /// The row, such as a `div` with an id and `on_click`; the table adds the cells and the height.
    pub frame: Stateful<Div>,
    /// One for each column, in their order.
    pub cells: Vec<AnyElement>,
}

impl fmt::Debug for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Row")
            .field("cells", &self.cells.len())
            .finish_non_exhaustive()
    }
}

/// A number at the right of its column, with a muted one under it.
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
type Draw = Box<dyn Fn(usize, &mut Window, &mut App) -> Row>;
type Menu = Box<dyn Fn(usize) -> Option<(String, Vec<Entry>)>>;

/// A table with headings that sort, made with `table`. Tab reaches those headings, and Enter or Space presses one. It
/// scrolls sideways when its columns do not fit.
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
pub fn table(
    id: impl Into<ElementId>,
    columns: impl Into<Rc<[Column]>>,
    sort: Sort,
    pick: impl Fn(&Sort, &mut Window, &mut App) + 'static,
    n: usize,
    draw: impl Fn(usize, &mut Window, &mut App) -> Row + 'static,
) -> Table {
    Table {
        id: id.into(),
        label: None,
        columns: columns.into(),
        sort,
        pick: Rc::new(pick),
        n,
        draw: Box::new(draw),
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

fn heading(i: usize, col: &Column, sort: Sort, pick: &Pick, c: &Colors) -> Stateful<Div> {
    let cell = col
        .cell()
        .id(("heading", i))
        .role(Role::ColumnHeader)
        .aria_label(col.label.clone())
        .aria_column_index(i);
    let text = div().id(col.label.clone()).flex().items_center().gap(tokens::SPACE_2);
    if col.key.is_empty() {
        return cell.child(text.child(col.label.clone()));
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
    let button = text
        .role(Role::Button)
        .aria_label(col.label.clone())
        .py(tokens::SPACE_4 - px(1.))
        // Room for the ring, which stands outside the column so that the label keeps its edge.
        .px(tokens::SPACE_4)
        .mx(-(tokens::SPACE_4 + px(1.)))
        .rounded(tokens::R_ROW)
        .border_1()
        .border_color(transparent_black())
        .cursor_pointer()
        .hover(move |d| d.text_color(strong))
        .when(sort.by == col.key, |d| d.text_color(strong).aria_description(order))
        .on_click(move |_, window, cx| pick(&next, window, cx))
        .children(before)
        .child(col.label.clone())
        .children(after);
    cell.child(tab_stop(button, c))
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let wide = window.use_keyed_state(self.id.clone(), cx, |_, _| true);
        let is_wide = *wide.read(cx);
        let scroll = window.use_keyed_state((self.id.clone(), "sideways"), cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let (columns, draw, menu, n) = (self.columns, self.draw, self.menu, self.n);
        let shown = columns.clone();
        let widths = shown.iter().filter(|col| is_wide || !col.wide_only).map(Column::least);
        // The gaps between them, the rows' padding and the card's border.
        let least = widths.fold(px(0.), |sum, w| sum + w + GAP) - GAP + (kit::ROW_PAD + tokens::LINE) * 2.;
        let head = shown
            .iter()
            .filter(|col| is_wide || !col.wide_only)
            .enumerate()
            .map(|(i, col)| heading(i, col, self.sort, &self.pick, &c));
        let rows = card_rows(self.n, ROW_H, kit::ROW_PAD, true, &c, move |i, window, cx| {
            let row = draw(i, window, cx);
            let cells = columns
                .iter()
                .zip(row.cells)
                .filter(|(col, _)| is_wide || !col.wide_only)
                .enumerate()
                .map(|(at, (col, cell))| {
                    let role = if col.width.is_none() {
                        Role::RowHeader
                    } else {
                        Role::Cell
                    };
                    let place = col.cell().id(("cell", at)).role(role).aria_column_index(at);
                    place
                        .when(col.width.is_some(), |d| d.font_features(tokens::even_digits()))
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
            .aria_column_count(shown.iter().filter(|col| is_wide || !col.wide_only).count())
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
        assert_eq!(Sort::up("x").words("apple", "Beta"), Ordering::Less);
    }
}
