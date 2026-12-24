//! The arrow keys over the rows of a page that keeps no cursor of its own. A page calls [`over`] on its root and
//! [`kit::stop`](crate::kit::stop) on each row that opens something: ↑ and ↓ move the focus between the rows on screen,
//! Home and End go to the first and the last, Enter clicks the focused one, and it scrolls into view. Tab enters the rows
//! at one of them, goes on to the buttons inside it and then leaves.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::mem;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::days;
use crate::reveal::{Show, into_view, placed};
use crate::toolbar::is_over;

actions!(
    tilework,
    [
        /// Moves the focus to the next row.
        NextRow,
        /// Moves the focus to the row before.
        PrevRow
    ]
);

/// The key context of a page with rows, for an app that binds other keys to [`NextRow`] and [`PrevRow`].
pub const CONTEXT: &str = "Rows";
/// The key context of a focused control inside a page that binds Enter or Space to something of its own: the control gets
/// them.
pub const CONTROL: &str = "Control";
// The line of a `split` and the handle of a slider, which take the arrows also in a page with rows.
pub(crate) const ARROWS: &str = "Arrows";
// The rows come after the page's controls in the order of Tab, each with the buttons inside it.
const ORDER: isize = 1;
const MAX_KEPT: usize = 4000;
const MARK_W: Pixels = px(2.);

// Asks a focused part which row and which list it is in. They answer into `Rows::found`.
#[derive(Clone, PartialEq, Action)]
#[action(namespace = tilework, no_json, no_register)]
struct Where;

// Tells one call of `over` from another, with its page context. It is new each time the page is drawn.
type Token = Rc<&'static str>;

#[derive(Clone)]
struct Row {
    focus: FocusHandle,
    // When it last had the focus, by `Rows::clock`. 0 is never.
    last: Rc<Cell<u64>>,
    // The page context of the list it was in last.
    page: Rc<Cell<Option<&'static str>>>,
}

struct Drawn {
    id: ElementId,
    row: Row,
    // The chosen row of its list, such as the open page.
    on: bool,
    at: Point<Pixels>,
    // From an earlier frame, in a part of the page that was not drawn anew.
    kept: bool,
}

struct List {
    own: Token,
    rows: Vec<Drawn>,
}

impl List {
    // Makes `to` the stop of Tab now, so that `settle` has nothing to change after the next frame.
    fn stop_at(&self, to: &FocusHandle) -> FocusHandle {
        for row in &self.rows {
            set_stop(&row.row.focus, row.row.focus == *to);
        }
        to.clone()
    }
}

#[derive(Default)]
struct Shown {
    // The rows of the last frame that `settle` has not put in lists yet.
    fresh: Vec<Drawn>,
    lists: Vec<List>,
}

#[derive(Clone, Default)]
struct Found {
    row: Option<FocusHandle>,
    list: Option<Token>,
}

// Home or End was pressed on the row `from` in the page `context`.
struct ToEnd {
    last: bool,
    from: FocusHandle,
    context: &'static str,
    scroll: Option<ScrollHandle>,
}

#[derive(Default)]
struct Rows {
    // By the row's element id, so a row keeps the focus over a redraw.
    kept: RefCell<HashMap<ElementId, Row>>,
    shown: RefCell<HashMap<WindowId, Shown>>,
    clock: Cell<u64>,
    found: RefCell<Found>,
    // What had the focus as Tab was pressed, and its row.
    from: RefCell<Option<(FocusHandle, Option<FocusHandle>)>>,
    // The focused row is to scroll into view at the next frame, in this page.
    due: Cell<bool>,
    scroll: RefCell<Option<ScrollHandle>>,
    // Goes on in `settle`, once a frame has drawn the row at that end.
    to_end: RefCell<Option<ToEnd>>,
    // The end whose row is drawn too, until it has scrolled into view: true for the last.
    end: Cell<Option<bool>>,
    // The row the arrows stood on last, by page context.
    left: RefCell<HashMap<&'static str, FocusHandle>>,
}

impl Global for Rows {}

impl Rows {
    fn row(&self, id: ElementId, cx: &App) -> Row {
        let mut kept = self.kept.borrow_mut();
        if kept.len() > MAX_KEPT {
            kept.clear();
        }
        // A guess that is right for most rows, and spares a long list a second frame. `settle` has the last word.
        let alone = || self.shown.borrow().values().all(|shown| shown.lists.is_empty());
        let new = || Row {
            focus: cx.focus_handle().tab_stop(alone()),
            last: Rc::default(),
            page: Rc::default(),
        };
        kept.entry(id).or_insert_with(new).clone()
    }

    fn is_row(&self, handle: &FocusHandle) -> bool {
        self.kept.borrow().values().any(|row| row.focus == *handle)
    }
}

// Keeps a row that is drawn in this frame for `settle`.
fn draw(drawn: Drawn, window: &Window, cx: &mut App) {
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let mut shown = rows.shown.borrow_mut();
    let id = window.window_handle().window_id();
    if !shown.contains_key(&id) {
        let open: Vec<_> = cx.windows().iter().map(AnyWindowHandle::window_id).collect();
        shown.retain(|id, _| open.contains(id));
    }
    let fresh = &mut shown.entry(id).or_default().fresh;
    let first = fresh.is_empty();
    fresh.push(drawn);
    drop(shown);
    if first {
        window.defer(cx, settle);
    }
}

// Sets whether Tab stops at a row from the next frame on, and says whether the last frame has it otherwise. A handle keeps
// the value it was cloned with, and the one in `Drawn` was cloned as its row was built.
fn set_stop(row: &FocusHandle, on: bool) -> bool {
    let _ = row.clone().tab_stop(on);
    row.tab_stop != on
}

// The row and the list around a part of the last frame.
fn around(part: &FocusHandle, window: &mut Window, cx: &mut App) -> Found {
    if !cx.has_global::<Rows>() {
        return Found::default();
    }
    part.dispatch_action(&Where, window, cx);
    cx.global::<Rows>().found.take()
}

// Both are in the same row, or in none.
pub(crate) fn same_row(a: &FocusHandle, b: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    around(a, window, cx).row == around(b, window, cx).row
}

// Puts the rows of the last frame in their lists, and leaves each list one stop of Tab: the row that had the focus last,
// else the chosen one, else the first.
fn settle(window: &mut Window, cx: &mut App) {
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let id = window.window_handle().window_id();
    let (fresh, old) = match rows.shown.borrow_mut().get_mut(&id) {
        Some(shown) if !shown.fresh.is_empty() => (mem::take(&mut shown.fresh), mem::take(&mut shown.lists)),
        _ => return,
    };
    // A list can lay a row out twice in one frame, and the last time counts.
    let mut ids = HashSet::new();
    let mut is_new = |row: &Drawn, window: &Window| row.row.focus.is_rendered(window) && ids.insert(row.id.clone());
    let mut drawn: Vec<_> = fresh.into_iter().rev().filter(|row| is_new(row, window)).collect();
    drawn.reverse();
    for mut row in old.into_iter().flat_map(|l| l.rows) {
        if is_new(&row, window) {
            row.kept = true;
            drawn.push(row);
        }
    }

    let mut changed = false;
    let mut lists: Vec<List> = vec![];
    for row in drawn {
        let Some(own) = around(&row.row.focus, window, cx).list else {
            changed |= set_stop(&row.row.focus, true);
            continue;
        };
        row.row.page.set(Some(*own));
        match lists.iter_mut().find(|l| Rc::ptr_eq(&l.own, &own)) {
            Some(list) => list.rows.push(row),
            None => lists.push(List { own, rows: vec![row] }),
        }
    }
    let here = window.focused(cx).and_then(|part| around(&part, window, cx).row);
    let rows = cx.global::<Rows>();
    for list in &mut lists {
        if list.rows.iter().any(|r| r.kept) && list.rows.iter().any(|r| !r.kept) {
            let place = |r: &Drawn| (f32::from(r.at.y), f32::from(r.at.x));
            list.rows.sort_by(|a, b| {
                let ((top, left), (y, x)) = (place(a), place(b));
                top.total_cmp(&y).then(left.total_cmp(&x))
            });
        }
        if let Some(row) = list.rows.iter().find(|r| Some(&r.row.focus) == here.as_ref()) {
            rows.clock.set(rows.clock.get() + 1);
            row.row.last.set(rows.clock.get());
        }
        let last = list
            .rows
            .iter()
            .filter(|r| r.row.last.get() > 0)
            .max_by_key(|r| r.row.last.get());
        let stop = last.or_else(|| list.rows.iter().find(|r| r.on)).or(list.rows.first());
        let stop = stop.map(|r| r.row.focus.clone());
        for row in &list.rows {
            changed |= set_stop(&row.row.focus, Some(&row.row.focus) == stop.as_ref());
        }
    }
    rows.shown.borrow_mut().entry(id).or_default().lists = lists;
    if changed {
        window.refresh();
    }
    let asked = rows.to_end.take();
    if let Some(asked) = asked {
        go_to_end(asked, window, cx);
    }
}

fn go_to_end(asked: ToEnd, window: &mut Window, cx: &mut App) {
    let there = asked.from.is_rendered(window);
    let own = there.then(|| around(&asked.from, window, cx).list).flatten();
    let rows = cx.global::<Rows>();
    let to = {
        let shown = rows.shown.borrow();
        let lists = shown.get(&window.window_handle().window_id()).map(|s| &s.lists[..]);
        // A `LongList` that has scrolled no longer draws the row it came from.
        let list = lists.unwrap_or_default().iter().find(|l| match &own {
            Some(own) => Rc::ptr_eq(&l.own, own),
            None => *l.own == asked.context,
        });
        list.filter(|_| !there || asked.from.contains_focused(window, cx))
            .and_then(|l| {
                let to = if asked.last { l.rows.last() } else { l.rows.first() };
                to.map(|r| l.stop_at(&r.row.focus))
            })
    };
    let Some(to) = to else { return rows.end.set(None) };
    focus_row(&to, asked.context, asked.scroll, window, cx);
    // As `reveal` does after a key, which looked before this.
    to.dispatch_action(&Show::default(), window, cx);
}

// The end whose row a list is to draw, also when it is out of view.
pub(crate) fn end_to_draw(cx: &App) -> Option<bool> {
    cx.try_global::<Rows>()?.end.get()
}

// Whether Home or End goes to an end of the list with the focus, true for the last row. What is in a row and uses these
// keys hears them first.
pub(crate) fn end_of_rows(event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> Option<bool> {
    let last = match event.keystroke.key.as_str() {
        "home" => false,
        "end" => true,
        _ => return None,
    };
    let in_calendar = || window.context_stack().last().is_some_and(|c| c.contains(days::CONTEXT));
    if event.keystroke.modifiers.modified() || is_over(CONTEXT, window) || in_calendar() {
        return None;
    }
    let part = window.focused(cx)?;
    let found = around(&part, window, cx);
    (found.row.is_some() && found.list.is_some()).then_some(last)
}

// The stop of the list that a row was in, when the row has the focus and is no longer drawn.
fn instead(gone: &FocusHandle, window: &Window, cx: &App) -> Option<FocusHandle> {
    let rows = cx.global::<Rows>();
    let page = rows.kept.borrow().values().find(|r| r.focus == *gone)?.page.get()?;
    let shown = rows.shown.borrow();
    let lists = &shown.get(&window.window_handle().window_id())?.lists;
    let list = lists.iter().find(|l| *l.own == page)?;
    // A clone has the value of now.
    let mut stops = list.rows.iter().map(|r| r.row.focus.clone());
    stops.find(|row| row.tab_stop && row.is_rendered(window))
}

// Before Tab moves the focus: where it goes from.
fn before_tab(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    let held = event.keystroke.modifiers;
    if event.keystroke.key != "tab" || held.control || held.alt || held.platform || !cx.has_global::<Rows>() {
        return;
    }
    settle(window, cx);
    let Some(part) = window.focused(cx) else { return };
    if !part.is_rendered(window) {
        // Without a place in the window its key would reach nothing.
        match instead(&part, window, cx) {
            Some(row) => {
                row.focus(window, cx);
                cx.stop_propagation();
            }
            None => window.blur(cx),
        }
        return;
    }
    tab_from(&part, window, cx);
}

// Tab goes on from `part`, also when what had the focus as it was pressed has closed.
pub(crate) fn tab_from(part: &FocusHandle, window: &mut Window, cx: &mut App) {
    let row = around(part, window, cx).row;
    if let Some(rows) = cx.try_global::<Rows>() {
        rows.from.replace(Some((part.clone(), row)));
    }
}

// After it: goes on past the buttons in rows other than the one it came from.
fn after_tab(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    let Some((from, from_row)) = cx.try_global::<Rows>().and_then(|rows| rows.from.take()) else {
        return;
    };
    let (Some(action), Some(mut now)) = (&event.action, window.focused(cx)) else {
        return;
    };
    if now == from {
        return;
    }
    // One stop on the way, taken anew after 1, 2, 4, 8 and so on: to meet it again is to have gone round.
    let mut seen = now.clone();
    for n in 1_usize.. {
        let found = around(&now, window, cx);
        let passes = found.list.is_some()
            && found
                .row
                .is_some_and(|row| row != now && Some(&row) != from_row.as_ref());
        if !passes {
            break;
        }
        // The same key again, so that it stays inside a dialog.
        now.dispatch_action(action.as_ref(), window, cx);
        match window.focused(cx) {
            Some(next) if next != seen => now = next,
            _ => {
                from.focus(window, cx);
                break;
            }
        }
        if n.is_power_of_two() {
            seen = now.clone();
        }
    }
    // The key was used.
    cx.stop_propagation();
}

// A focus for each of `names`: the one it had in `before`, also in another place, or a new one.
pub(crate) fn kept_focus<N: Clone + PartialEq>(
    before: Vec<(N, FocusHandle)>,
    names: &[N],
    cx: &App,
) -> Vec<(N, FocusHandle)> {
    let mut before: Vec<_> = before.into_iter().map(Some).collect();
    let same = |old: &mut Option<(N, FocusHandle)>, name: &N| old.take_if(|(old, _)| old == name);
    // Two can have one name, so those that did not move come first.
    let still: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, name)| before.get_mut(i).and_then(|old| same(old, name)))
        .collect();
    let all = still.into_iter().zip(names);
    all.map(|(still, name)| {
        still
            .or_else(|| before.iter_mut().find_map(|old| same(old, name)))
            .unwrap_or_else(|| (name.clone(), cx.focus_handle()))
    })
    .collect()
}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Rows::default());
    cx.intercept_keystrokes(before_tab).detach();
    cx.observe_keystrokes(after_tab).detach();
    cx.bind_keys([
        KeyBinding::new("down", NextRow, Some(CONTEXT)),
        KeyBinding::new("up", PrevRow, Some(CONTEXT)),
        KeyBinding::new("enter", NoAction {}, Some(CONTROL)),
        KeyBinding::new("space", NoAction {}, Some(CONTROL)),
        KeyBinding::new("down", NoAction {}, Some(ARROWS)),
        KeyBinding::new("up", NoAction {}, Some(ARROWS)),
    ]);
}

fn step(
    down: bool,
    context: &'static str,
    scroll: Option<&ScrollHandle>,
    own: &Token,
    window: &mut Window,
    cx: &mut App,
) {
    settle(window, cx);
    let from = window.focused(cx).and_then(|part| around(&part, window, cx).row);
    let id = window.window_handle().window_id();
    let mut on_row = false;
    let next = cx.try_global::<Rows>().and_then(|rows| {
        let shown = rows.shown.borrow();
        let list = shown.get(&id)?.lists.iter().find(|l| Rc::ptr_eq(&l.own, own))?;
        let at = list.rows.iter().position(|r| Some(&r.row.focus) == from.as_ref());
        on_row = at.is_some();
        let to = match (at, down) {
            (Some(at), true) => at + 1,
            (Some(at), false) => at.checked_sub(1)?,
            (None, _) => 0,
        };
        Some(list.stop_at(&list.rows.get(to)?.row.focus))
    });
    // Up in the search field or on the page itself leads nowhere.
    if !down && !on_row {
        return cx.propagate();
    }
    if let Some(row) = next {
        focus_row(&row, context, scroll.cloned(), window, cx);
    }
    cx.stop_propagation();
}

fn focus_row(
    row: &FocusHandle,
    context: &'static str,
    scroll: Option<ScrollHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let rows = cx.global::<Rows>();
    rows.due.set(true);
    rows.scroll.replace(scroll);
    rows.left.borrow_mut().insert(context, row.clone());
    row.focus(window, cx);
}

/// The page's root: its key context, the arrows, Home and End. `scroll` is what its rows scroll in; without one they are
/// in a [`LongList`](crate::in_view::LongList). Tab stops at one row: the one the user left, else the chosen one, else the
/// first.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(scroll: &ScrollHandle, c: &Colors, cx: &App) -> impl IntoElement {
/// let row = |id, name| kit::stop(kit::row(id, c).child(name), c, cx).on_click(|_, _, _| println!("opened"));
/// let page = kit::page("page", kit::column().child(row("oslo", "Oslo")).child(row("bergen", "Bergen")));
/// keys::over(page.track_scroll(scroll), "Trips", Some(scroll))
/// # }
/// ```
pub fn over<E: InteractiveElement>(page: E, context: &'static str, scroll: Option<&ScrollHandle>) -> E {
    arrows(page, context, scroll)
}

/// [`over`] for one of two lists that show together: the keys stay in this one, which has the focus `own`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(rows: Div, scroll: &ScrollHandle, own: &FocusHandle) -> impl IntoElement {
/// keys::over_own(kit::page("trips", rows).track_scroll(scroll), "Trips", scroll, own)
/// # }
/// ```
pub fn over_own<E: InteractiveElement>(page: E, context: &'static str, scroll: &ScrollHandle, own: &FocusHandle) -> E {
    arrows(page.track_focus(own), context, Some(scroll))
}

fn arrows<E: InteractiveElement>(page: E, context: &'static str, scroll: Option<&ScrollHandle>) -> E {
    let mut keys = KeyContext::default();
    keys.add(context);
    keys.add(CONTEXT);
    let (next, prev, end) = (scroll.cloned(), scroll.cloned(), scroll.cloned());
    let own = Token::new(context);
    let (same, told) = (own.clone(), own.clone());
    page.key_context(keys)
        .on_action(move |_: &NextRow, window, cx| step(true, context, next.as_ref(), &own, window, cx))
        .on_action(move |_: &PrevRow, window, cx| step(false, context, prev.as_ref(), &same, window, cx))
        .on_key_down(move |e, window, cx| {
            let Some(last) = end_of_rows(e, window, cx) else { return };
            settle(window, cx);
            let Some(from) = window.focused(cx) else { return };
            let rows = cx.global::<Rows>();
            rows.end.set(Some(last));
            rows.to_end.replace(Some(ToEnd {
                last,
                from,
                context,
                scroll: end.clone(),
            }));
            window.refresh();
            cx.stop_propagation();
        })
        .on_action(move |_: &Where, _, cx| {
            cx.global::<Rows>()
                .found
                .borrow_mut()
                .list
                .get_or_insert_with(|| told.clone());
            cx.propagate();
        })
}

/// Remembers the focused row of the page `context`. Call it as the page opens an item, and [`again`] when the user comes
/// back.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(window: &mut Window, cx: &mut App) {
/// keys::leave("Trips", window, cx);
/// # }
/// ```
pub fn leave(context: &'static str, window: &Window, cx: &App) {
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let mut left = rows.left.borrow_mut();
    match window.focused(cx).filter(|part| rows.is_row(part)) {
        Some(row) => left.insert(context, row),
        None => left.remove(context),
    };
}

/// Gives the focus back to the row the user left on the page `context`: the one [`leave`] saw, or the last one the arrows
/// stood on.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(window: &mut Window, cx: &mut App) {
/// keys::again("Trips", window, cx);
/// # }
/// ```
pub fn again(context: &'static str, window: &mut Window, cx: &mut App) {
    let row = cx
        .try_global::<Rows>()
        .and_then(|r| r.left.borrow().get(context).cloned());
    if let Some(row) = row {
        row.focus(window, cx);
    }
}

/// Gives the focus to the row `id`, which shows from the next frame on, such as the first one behind "Show all".
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(scroll: &ScrollHandle, window: &mut Window, cx: &mut App) {
/// keys::go("bergen", scroll, window, cx);
/// # }
/// ```
pub fn go(id: impl Into<ElementId>, scroll: &ScrollHandle, window: &mut Window, cx: &mut App) {
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let row = rows.row(id.into(), cx).focus;
    rows.due.set(true);
    rows.scroll.replace(Some(scroll.clone()));
    row.focus(window, cx);
}

/// Puts the focus in a page's search field, when the page shows it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::input::InputState;
/// # fn example(words: &Entity<InputState>, window: &mut Window, cx: &mut App) -> bool {
/// keys::find(words, window, cx)
/// # }
/// ```
pub fn find(input: &Entity<InputState>, window: &mut Window, cx: &mut App) -> bool {
    let shown = input.focus_handle(cx).is_rendered(window);
    if shown {
        input.update(cx, |i, cx| i.focus(window, cx));
    }
    shown
}

// The line at the left edge of the row that has the keys, over its padding. It goes with the first move of the mouse.
pub(crate) fn mark<F: Fn(&Window, &App) -> bool + 'static>(c: &Colors, has_keys: F) -> impl IntoElement + use<F> {
    let color = c.focus;
    canvas(
        |_, _, _| (),
        move |b, (), window, cx| {
            if window.last_input_was_keyboard() && has_keys(window, cx) {
                // Clear of the corners, which may be round.
                let inset = (b.size.height * 0.2).min(px(12.));
                let line = Bounds::from_corners(point(b.left(), b.top() + inset), point(b.right(), b.bottom() - inset));
                window.paint_quad(fill(line, color).corner_radii(MARK_W / 2.));
            }
        },
    )
    .absolute()
    .top_0()
    .bottom_0()
    .left_0()
    .w(MARK_W)
}

// Whether the row of a `stop` with this id has the focus from the keyboard, for a part of it that shows only then.
pub(crate) fn on_row(id: &ElementId, window: &Window, cx: &App) -> bool {
    let Some(rows) = cx.try_global::<Rows>().filter(|_| window.last_input_was_keyboard()) else {
        return false;
    };
    rows.kept
        .borrow()
        .get(id)
        .is_some_and(|row| row.focus.is_focused(window))
}

/// Marks the row that a list's own cursor is on: filled, with a line at its left while the keys are in use. `focus` is what
/// holds the keys of the list; without one the list has them as long as it shows, as a menu does. Also as `kit::at`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(focus: &FocusHandle, c: &Colors) -> impl IntoElement {
/// kit::at(kit::row("oslo", c).child("Oslo"), Some(focus), c)
/// # }
/// ```
pub fn at<E: Styled + ParentElement>(row: E, focus: Option<&FocusHandle>, c: &Colors) -> E {
    let focus = focus.cloned();
    row.bg(c.list_focus_selected).child(mark(c, move |window, cx| {
        focus.as_ref().is_none_or(|f| f.contains_focused(window, cx))
    }))
}

/// Marks the open row of a list that the arrows move through: as [`at`] while the list has the `keys`, else only filled.
/// Also as `kit::picked`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(list_has_keys: bool, c: &Colors) -> impl IntoElement {
/// kit::picked(kit::row("oslo", c).child("Oslo"), list_has_keys, c)
/// # }
/// ```
pub fn picked<E: Styled + ParentElement>(row: E, keys: bool, c: &Colors) -> E {
    if keys {
        at(row, None, c)
    } else {
        row.bg(c.list_selected)
    }
}

/// Makes `row` one the arrows stop at. Tab goes from it to the buttons inside it. Also as `kit::stop`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors, cx: &App) -> impl IntoElement {
/// kit::stop(kit::row("oslo", c).child("Oslo"), c, cx).on_click(|_, _, _| println!("opened"))
/// # }
/// ```
pub fn stop(row: Stateful<Div>, c: &Colors, cx: &App) -> Stateful<Div> {
    stop_on(row, false, c, cx)
}

/// [`stop`] for a list with a chosen row, such as the open item: Tab enters the list at the row that is `on`, until the
/// user leaves it at another. Also as `kit::stop_on`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(open: bool, c: &Colors, cx: &App) -> impl IntoElement {
/// kit::stop_on(kit::row("oslo", c).child("Oslo"), open, c, cx).on_click(|_, _, _| println!("opened"))
/// # }
/// ```
pub fn stop_on(mut row: Stateful<Div>, on: bool, c: &Colors, cx: &App) -> Stateful<Div> {
    let Some(id) = row.interactivity().element_id.clone() else {
        return row;
    };
    let Some(rows) = cx.try_global::<Rows>() else {
        return row;
    };
    let this = rows.row(id.clone(), cx);
    let bg = c.list_focus_selected;
    let (here, told) = (this.focus.clone(), this.focus.clone());
    placed(row, Some(this.focus.clone()))
        .track_focus(&this.focus)
        .tab_group()
        .tab_index(ORDER)
        .on_action(move |_: &Where, _, cx| {
            let mut found = cx.global::<Rows>().found.borrow_mut();
            if found.list.is_none() {
                found.row.get_or_insert_with(|| told.clone());
            }
            drop(found);
            cx.propagate();
        })
        .focus_visible(move |d| d.bg(bg))
        .child(mark(c, move |window, _| here.is_focused(window)))
        .on_prepaint(move |b, window, cx| {
            let focused = this.focus.is_focused(window);
            let drawn = Drawn {
                id,
                row: this,
                on,
                at: b.origin,
                kept: false,
            };
            draw(drawn, window, cx);
            if !focused {
                return;
            }
            let Some(rows) = cx.try_global::<Rows>().filter(|r| r.due.take()) else {
                return;
            };
            rows.end.set(None);
            let scroll = rows.scroll.borrow().clone();
            match scroll {
                Some(scroll) => into_view(&scroll, b, window, cx),
                None => window.request_autoscroll(b),
            }
        })
}

#[cfg(test)]
mod tests {
    use gpui_kit::prelude::*;
    use gpui_kit::{
        Context, FocusHandle, IntoElement, KeyUpEvent, Keystroke, Render, ScrollHandle, SharedString, TestAppContext,
        VisualTestContext, Window, div,
    };

    use super::{again, go, leave, over, over_own, stop};
    use crate::{Theme, kit};

    struct Page {
        focus: FocusHandle,
        opened: Vec<usize>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = Theme::of(cx).c;
            let rows: Vec<_> = (0..3)
                .map(|i| {
                    let row = kit::row(("row", i), &c).on_click(cx.listener(move |p, _, _, _| p.opened.push(i)));
                    stop(row, &c, cx)
                })
                .collect();
            over(div().id("page").track_focus(&self.focus), "Test", None)
                .child(kit::button("add", "Add", &c))
                .children(rows)
        }
    }

    #[gpui_kit::test]
    fn the_arrows_step_through_the_rows_and_stay_at_the_ends(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        for (keys, row) in [
            ("down enter", 0),
            ("down down enter", 1),
            ("down down up enter", 0),
            ("down down down down enter", 2),
            ("down up enter", 0),
        ] {
            let (page, cx) = cx.add_window_view(|window, cx| {
                let focus = cx.focus_handle();
                focus.focus(window, cx);
                Page { focus, opened: vec![] }
            });
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            // Enter clicks when it is let go.
            let keystroke = Keystroke::parse("enter").unwrap();
            cx.simulate_event(KeyUpEvent { keystroke });
            cx.run_until_parked();
            page.read_with(cx, |p, _| assert_eq!(p.opened, [row], "{keys}"));
        }
    }

    struct Pair {
        own: [FocusHandle; 2],
        opened: Vec<String>,
    }

    impl Render for Pair {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = Theme::of(cx).c;
            let lists: Vec<_> = ["a", "b"]
                .into_iter()
                .zip(&self.own)
                .map(|(name, own)| {
                    let rows: Vec<_> = (0..2)
                        .map(|i| {
                            let id = SharedString::from(format!("{name}{i}"));
                            let open = id.to_string();
                            let row =
                                kit::row(id, &c).on_click(cx.listener(move |p, _, _, _| p.opened.push(open.clone())));
                            stop(row, &c, cx)
                        })
                        .collect();
                    let list = div().id(name).children(rows);
                    over_own(list, name, &ScrollHandle::new(), own)
                })
                .collect();
            div().children(lists)
        }
    }

    #[gpui_kit::test]
    fn two_lists_keep_their_arrows_and_a_page_finds_its_row_again(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (pair, cx) = cx.add_window_view(|window, cx| {
            let own = [cx.focus_handle(), cx.focus_handle()];
            own[0].focus(window, cx);
            Pair { own, opened: vec![] }
        });
        cx.run_until_parked();
        let enter = |cx: &mut VisualTestContext| {
            cx.simulate_keystrokes("enter");
            let keystroke = Keystroke::parse("enter").unwrap();
            cx.simulate_event(KeyUpEvent { keystroke });
            cx.run_until_parked();
        };
        // The third press would be the first row of the other list.
        cx.simulate_keystrokes("down down down");
        enter(cx);
        cx.update(|window, cx| {
            leave("a", window, cx);
            go("b0", &ScrollHandle::new(), window, cx);
        });
        cx.run_until_parked();
        enter(cx);
        cx.update(|window, cx| again("a", window, cx));
        cx.run_until_parked();
        enter(cx);
        pair.read_with(cx, |p, _| assert_eq!(p.opened, ["a1", "b0", "a1"]));
    }
}
