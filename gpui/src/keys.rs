//! The arrow keys over the rows of a page that keeps no cursor of its own. A page calls [`over`] on its root and
//! [`kit::stop`](crate::kit::stop) on each row that opens something: ↑ and ↓ move the focus between the rows on screen,
//! Home and End go to the first and the last, Enter clicks the focused one, and it scrolls into view. Tab enters the rows
//! at one of them, goes on to the buttons inside it and then leaves. When the row with the focus goes, the row that took
//! its place gets it.

use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::mem;
use std::panic::Location;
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

// One call of `over`. It is new each time the page is drawn.
struct Own {
    context: &'static str,
    scroll: Option<ScrollHandle>,
}

type Token = Rc<Own>;

// gpui does not say whether two handles are of one area, so this moves one and looks at the other.
fn same_scroll(a: &ScrollHandle, b: &ScrollHandle) -> bool {
    let (was, other) = (a.offset(), b.offset());
    a.set_offset(was + point(px(1.), px(0.)));
    let same = b.offset() != other;
    a.set_offset(was);
    same
}

// The ids are the same but for those of the views, which are new when an app makes its page anew.
fn same_place(a: &[ElementId], b: &[ElementId]) -> bool {
    let ids = |path: &'_ [ElementId]| -> Vec<ElementId> {
        let ids = path.iter().filter(|id| !matches!(id, ElementId::View(_)));
        ids.cloned().collect()
    };
    a.last() == b.last() && ids(a) == ids(b)
}

#[derive(Clone)]
struct Row {
    focus: FocusHandle,
    // When it last had the focus, by `Rows::clock`. 0 is never.
    last: Rc<Cell<u64>>,
    // The page context of the list it was in last.
    page: Rc<Cell<Option<&'static str>>>,
    // The frame that laid it out last, by `Shown::frame`.
    seen: Rc<Cell<u64>>,
}

impl Row {
    fn new(is_stop: bool, cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(is_stop),
            last: Rc::default(),
            page: Rc::default(),
            seen: Rc::default(),
        }
    }
}

// A row by its window and its own id. Those of two lists can be the same, so `Kept` has the ids around it too.
type Key = (WindowId, ElementId);

// A row to come back to, with its own id.
type Left = (ElementId, Row);

struct Kept {
    path: GlobalElementId,
    row: Row,
}

impl Kept {
    // What `leave` remembers of it.
    fn left(&self) -> Option<Left> {
        Some((self.path.last()?.clone(), self.row.clone()))
    }
}

// Where the row is that `go` or `again` looks for.
#[derive(Clone)]
enum Place {
    In(ScrollHandle),
    On(&'static str),
}

// A row that is to get the focus once it is drawn. Until then `row` has it.
#[derive(Clone)]
struct Wanted {
    id: ElementId,
    row: Row,
    place: Place,
}

impl Wanted {
    fn find(&self, lists: &[List]) -> Option<FocusHandle> {
        let has = |l: &List| l.rows.iter().find(|r| *r.id() == self.id).map(|r| r.row.focus.clone());
        match &self.place {
            Place::In(scroll) => {
                let is_own = |l: &&List| l.own.scroll.as_ref().is_some_and(|own| same_scroll(own, scroll));
                let own: Vec<_> = lists.iter().filter(is_own).collect();
                if !own.is_empty() {
                    return own.into_iter().find_map(has);
                }
                let mut all = lists.iter().flat_map(|l| &l.rows).filter(|r| *r.id() == self.id);
                let only = all.next()?;
                all.next().is_none().then(|| only.row.focus.clone())
            }
            Place::On(context) => {
                let mut all = lists.iter().flat_map(|l| &l.rows);
                all.find(|r| r.row.focus == self.row.focus)
                    .map(|r| r.row.focus.clone())
                    .or_else(|| lists.iter().filter(|l| l.own.context == *context).find_map(has))
            }
        }
    }
}

// Where a row is in a `RowsInView` or a `LongList`, which draw only some of their rows.
#[derive(Clone)]
pub(crate) struct Part {
    // One for all the rows it draws in a frame.
    pub(crate) own: Rc<()>,
    pub(crate) i: usize,
    pub(crate) n: usize,
    // Drawn although it is out of view, so the rows between it and the others may be missing.
    pub(crate) apart: bool,
    // Whether the first and the last row are drawn, with all from there to the ones in view.
    pub(crate) first: bool,
    pub(crate) last: bool,
}

// A `LongList` cannot answer while it lays its rows out, so this is called after the frame.
type AskPart = Rc<dyn Fn() -> Part>;

// Has the rows inside `area` know their place in a list that draws only some.
pub(crate) fn in_part<E: InteractiveElement>(area: E, part: impl Fn() -> Part + 'static) -> E {
    let part: AskPart = Rc::new(part);
    area.on_action(move |_: &Where, _, cx| {
        let mut found = cx.global::<Rows>().found.borrow_mut();
        if found.list.is_none() {
            found.parts.push(part.clone());
        }
        drop(found);
        cx.propagate();
    })
}

#[derive(Clone)]
struct Drawn {
    path: GlobalElementId,
    row: Row,
    // The chosen row of its list, such as the open page.
    on: bool,
    at: Point<Pixels>,
    // From an earlier frame, in a part of the page that was not drawn anew.
    kept: bool,
    // The innermost first.
    parts: Vec<Part>,
}

impl Drawn {
    fn id(&self) -> &ElementId {
        self.path.last().expect("a row has an id")
    }
}

#[derive(Clone)]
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
    // What had the focus in the frame before, and the row it was in.
    had: Option<(FocusHandle, FocusHandle)>,
    frame: u64,
}

#[derive(Clone, Default)]
struct Found {
    row: Option<FocusHandle>,
    list: Option<Token>,
    parts: Vec<AskPart>,
}

// A row that had the focus and is not in the last frame.
struct Missing {
    // Its list as it was, and its place there.
    list: List,
    at: usize,
    // Which of the lists with the same page context it was, and how many there were.
    nth: usize,
    of: usize,
}

impl Missing {
    fn find(row: &FocusHandle, lists: &[List]) -> Option<Self> {
        let place = |l: &List| l.rows.iter().position(|r| r.row.focus == *row);
        let (i, at) = lists.iter().enumerate().find_map(|(i, l)| Some((i, place(l)?)))?;
        let same = |l: &&List| l.own.context == lists[i].own.context;
        Some(Self {
            list: lists[i].clone(),
            at,
            nth: lists[..i].iter().filter(same).count(),
            of: lists.iter().filter(same).count(),
        })
    }

    // The row that took its place, or the last one. None when its list no longer shows, or when the row may only have
    // scrolled out of view.
    fn next(&self, lists: &[List]) -> Option<FocusHandle> {
        let old: HashSet<_> = self.list.rows.iter().map(|r| &r.path).collect();
        let same: Vec<_> = lists
            .iter()
            .filter(|l| l.own.context == self.list.own.context)
            .collect();
        let shares = |l: &&&List| l.rows.iter().any(|r| old.contains(&r.path));
        let alike = || same.get(self.nth).filter(|_| same.len() == self.of);
        let rows = &same.iter().find(shares).or_else(alike)?.rows;
        let now: HashMap<_, _> = rows.iter().enumerate().map(|(i, r)| (&r.path, i)).collect();
        let gone = &self.list.rows[self.at];
        // It stands in a view that was made anew.
        if let Some(row) = rows.iter().find(|r| same_place(&r.path, &gone.path)) {
            return Some(row.row.focus.clone());
        }
        let (before, after) = (&self.list.rows[..self.at], &self.list.rows[self.at + 1..]);
        if !self.has_gone(rows, &now) {
            return None;
        }
        // It moved to another part of its list.
        let mut moved = rows.iter().filter(|r| r.id() == gone.id() && !old.contains(&r.path));
        if let (Some(row), None) = (moved.next(), moved.next()) {
            return Some(row.row.focus.clone());
        }
        let place = |r: &Drawn| now.get(&r.path).copied();
        let to = match before.iter().rev().find_map(place) {
            Some(i) => i + 1,
            None if after.iter().any(|r| now.contains_key(&r.path)) => 0,
            None => self.at,
        };
        rows.get(to).or(rows.last()).map(|r| r.row.focus.clone())
    }

    // A list that draws only some rows leaves out the ones out of view too. There the row has gone when the list got
    // shorter and draws all that is now between the rows that were around it.
    fn has_gone(&self, rows: &[Drawn], now: &HashMap<&GlobalElementId, usize>) -> bool {
        let Some(part) = self.list.rows[self.at].parts.first() else {
            return true;
        };
        if rows.iter().flat_map(|r| &r.parts).all(|p| p.first && p.last) {
            return true;
        }
        let beside = |r: &Drawn| {
            r.parts.first().filter(|p| Rc::ptr_eq(&p.own, &part.own))?;
            let p = rows[*now.get(&r.path)?].parts.first()?;
            (!p.apart && p.n < part.n).then_some(p)
        };
        let before = self.list.rows[..self.at].iter().rev().find_map(beside);
        let after = self.list.rows[self.at + 1..].iter().find_map(beside);
        match (before, after) {
            (Some(b), Some(a)) => Rc::ptr_eq(&b.own, &a.own) && b.i <= a.i,
            (Some(b), None) => b.last,
            (None, Some(a)) => a.first,
            (None, None) => false,
        }
    }
}

// Home or End was pressed on the row `from` in the page `context`.
struct ToEnd {
    window: WindowId,
    last: bool,
    from: FocusHandle,
    context: &'static str,
    scroll: Option<ScrollHandle>,
}

#[derive(Default)]
struct Rows {
    // A row keeps its focus over a redraw, and while it is not drawn.
    kept: RefCell<HashMap<Key, Vec<Kept>>>,
    shown: RefCell<HashMap<WindowId, Shown>>,
    clock: Cell<u64>,
    found: RefCell<Found>,
    // What had the focus as Tab was pressed, and its row.
    from: RefCell<Option<(FocusHandle, Option<FocusHandle>)>>,
    // The focused row of this window is to scroll into view at the next frame, in this page.
    due: Cell<Option<WindowId>>,
    scroll: RefCell<Option<ScrollHandle>>,
    // Goes on in `settle`, once a frame has drawn the row at that end.
    to_end: RefCell<Option<ToEnd>>,
    // The end whose row is drawn too, until it has scrolled into view: true for the last.
    end: Cell<Option<bool>>,
    // The row the arrows stood on last, by page context.
    left: RefCell<HashMap<(WindowId, &'static str), Left>>,
    wanted: RefCell<HashMap<WindowId, Wanted>>,
}

impl Global for Rows {}

impl Rows {
    // The row that is laid out with these ids.
    fn row(&self, path: &GlobalElementId, window: &Window, cx: &App) -> Option<Row> {
        let own = window.window_handle().window_id();
        let id = path.last()?;
        let (frame, is_first) = match self.shown.borrow().get(&own) {
            Some(shown) => (shown.frame, shown.lists.is_empty()),
            None => (0, true),
        };
        let mut kept = self.kept.borrow_mut();
        let same = kept.entry((own, id.clone())).or_default();
        let is_away = |k: &Kept| k.row.seen.get() != frame + 1 && !k.row.focus.is_rendered(window);
        let at = same
            .iter()
            .position(|k| k.path == *path)
            .or_else(|| same.iter().position(|k| is_away(k) && same_place(&k.path, path)));
        let at = at.unwrap_or_else(|| {
            // `settle` moves the focus when it is another row that `go` meant.
            let wanted = self
                .wanted
                .borrow()
                .get(&own)
                .filter(|w| w.id == *id)
                .map(|w| w.row.clone());
            let wanted = wanted.filter(|row| same.iter().all(|k| k.row.focus != row.focus));
            same.push(Kept {
                path: path.clone(),
                // A guess that is right for most rows, and spares a long list a second frame. `settle` has the last word.
                row: wanted.unwrap_or_else(|| Row::new(is_first, cx)),
            });
            same.len() - 1
        });
        same[at].path = path.clone();
        same[at].row.seen.set(frame + 1);
        Some(same[at].row.clone())
    }

    fn count(&self) -> usize {
        self.kept.borrow().values().map(Vec::len).sum()
    }

    fn has_too_many(&self) -> bool {
        let shown = self.shown.borrow();
        let drawn: usize = shown.values().flat_map(|s| &s.lists).map(|l| l.rows.len()).sum();
        self.count() > MAX_KEPT + drawn
    }

    // Leaves the rows whose focus is held outside of `kept` too, as by the last frame, `left` or a dialog, and those that
    // had the focus last: some of all, and one of each page for its stop of Tab.
    fn forget(&self) {
        let mut kept = self.kept.borrow_mut();
        let all = kept
            .drain()
            .flat_map(|(key, same)| same.into_iter().map(move |k| (key.clone(), k)));
        let mut all: Vec<_> = all.collect();
        all.sort_by_key(|(_, k)| Reverse(k.row.last.get()));
        let mut pages = HashSet::new();
        for (n, (key, Kept { path, row })) in all.into_iter().enumerate() {
            let is_newest = pages.insert((key.0, row.page.get()));
            let Row {
                focus,
                last,
                page,
                seen,
            } = row;
            let focus = if last.get() > 0 && (is_newest || n < MAX_KEPT / 2) {
                Some(focus)
            } else {
                let weak = focus.downgrade();
                drop(focus);
                weak.upgrade()
            };
            if let Some(focus) = focus {
                let row = Row {
                    focus,
                    last,
                    page,
                    seen,
                };
                kept.entry(key).or_default().push(Kept { path, row });
            }
        }
    }

    // Drops what is left of windows that closed.
    fn forget_windows(&self, open: &[WindowId]) {
        self.shown.borrow_mut().retain(|id, _| open.contains(id));
        self.kept.borrow_mut().retain(|(id, _), _| open.contains(id));
        self.left.borrow_mut().retain(|(id, _), _| open.contains(id));
        self.wanted.borrow_mut().retain(|id, _| open.contains(id));
    }

    // The row of this window whose own focus `handle` is, with its ids.
    fn find<T>(&self, handle: &FocusHandle, window: &Window, get: impl Fn(&Kept) -> T) -> Option<T> {
        let own = window.window_handle().window_id();
        let kept = self.kept.borrow();
        let mut all = kept.iter().filter(|((id, _), _)| *id == own).flat_map(|(_, same)| same);
        all.find(|k| k.row.focus == *handle).map(get)
    }
}

// Keeps a row that is drawn in this frame for `settle`.
fn draw(drawn: Drawn, window: &mut Window, cx: &mut App) {
    let id = window.window_handle().window_id();
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let first = rows.shown.borrow().get(&id).is_none_or(|shown| shown.fresh.is_empty());
    // The window still has the frame before.
    let part = window.focused(cx).filter(|part| first && part.is_rendered(window));
    let had = part.map(|part| (around(&part, window, cx).row, part));
    let rows = cx.global::<Rows>();
    if !rows.shown.borrow().contains_key(&id) {
        let open = cx.windows();
        let open: Vec<_> = open.iter().map(AnyWindowHandle::window_id).chain([id]).collect();
        rows.forget_windows(&open);
    }
    let mut shown = rows.shown.borrow_mut();
    let here = shown.entry(id).or_default();
    if let Some((row, part)) = had {
        here.had = row.map(|row| (part, row));
    }
    here.fresh.push(drawn);
    drop(shown);
    if first {
        window.defer(cx, settle);
    }
}

// Forgets rows that nothing needs, once there are many.
fn forget(window: &Window, cx: &mut App) {
    if !cx.global::<Rows>().has_too_many() {
        return;
    }
    // A window does not hold what has its focus, so these do until the end.
    let mut focused = vec![];
    for other in cx.windows() {
        if other.window_id() == window.window_handle().window_id() {
            focused.push(window.focused(cx));
        } else if let Ok(part) = other.update(cx, |_, window, cx| window.focused(cx)) {
            focused.push(part);
        } else {
            // It is in use. The next frame tries again.
            return;
        }
    }
    cx.global::<Rows>().forget();
    drop(focused);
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
// else the chosen one, else the first. When the row with the focus has gone, the one in its place gets it.
fn settle(window: &mut Window, cx: &mut App) {
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let id = window.window_handle().window_id();
    let (fresh, old, had) = match rows.shown.borrow_mut().get_mut(&id) {
        Some(shown) if !shown.fresh.is_empty() => {
            shown.frame += 1;
            (
                mem::take(&mut shown.fresh),
                mem::take(&mut shown.lists),
                shown.had.clone(),
            )
        }
        _ => return,
    };
    let lost = window.focused(cx).filter(|part| !part.is_rendered(window));
    let missing = lost.and_then(|part| {
        let row = had.filter(|(had, _)| *had == part).map_or(part, |(_, row)| row);
        Missing::find(&row, &old)
    });
    // A list can lay a row out twice in one frame, and the last time counts.
    let mut ids = HashSet::new();
    let mut is_new = |row: &Drawn, window: &Window| row.row.focus.is_rendered(window) && ids.insert(row.path.clone());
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
    for mut row in drawn {
        let found = around(&row.row.focus, window, cx);
        let Some(own) = found.list else {
            changed |= set_stop(&row.row.focus, true);
            continue;
        };
        row.parts = found.parts.iter().map(|part| part()).collect();
        row.row.page.set(Some(own.context));
        match lists.iter_mut().find(|l| Rc::ptr_eq(&l.own, &own)) {
            Some(list) => list.rows.push(row),
            None => lists.push(List { own, rows: vec![row] }),
        }
    }
    for list in &mut lists {
        if list.rows.iter().any(|r| r.kept) && list.rows.iter().any(|r| !r.kept) {
            let place = |r: &Drawn| (f32::from(r.at.y), f32::from(r.at.x));
            list.rows.sort_by(|a, b| {
                let ((top, left), (y, x)) = (place(a), place(b));
                top.total_cmp(&y).then(left.total_cmp(&x))
            });
        }
    }
    let next = wanted(&lists, window, cx).or_else(|| missing.and_then(|row| row.next(&lists)));
    let here = next
        .clone()
        .or_else(|| window.focused(cx).and_then(|part| around(&part, window, cx).row));
    let rows = cx.global::<Rows>();
    for list in &lists {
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
    let asked = rows.to_end.borrow_mut().take_if(|asked| asked.window == id);
    if let Some(row) = next {
        row.focus(window, cx);
    }
    if let Some(asked) = asked {
        go_to_end(asked, window, cx);
    }
    forget(window, cx);
}

// The row that `go` or `again` looks for, when it is in the last frame.
fn wanted(lists: &[List], window: &Window, cx: &App) -> Option<FocusHandle> {
    let rows = cx.global::<Rows>();
    let id = window.window_handle().window_id();
    let wanted = rows.wanted.borrow().get(&id).cloned()?;
    let now = window.focused(cx);
    let is_due = now.as_ref() == Some(&wanted.row.focus);
    let to = wanted.find(lists).filter(|_| is_due);
    // A row in no list has the focus already.
    let is_alone = wanted.row.page.get().is_none() && wanted.row.focus.is_rendered(window);
    if to.is_some() || !is_due || is_alone {
        rows.wanted.borrow_mut().remove(&id);
    }
    let to = to.filter(|to| Some(to) != now.as_ref())?;
    if let Place::In(scroll) = wanted.place {
        rows.due.set(Some(id));
        rows.scroll.replace(Some(scroll));
    }
    Some(to)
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
            None => l.own.context == asked.context,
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
    let (page, path) = rows.find(gone, window, |k| (k.row.page.get(), k.path.clone()))?;
    let page = page?;
    let shown = rows.shown.borrow();
    let lists = &shown.get(&window.window_handle().window_id())?.lists;
    let around = |path: &GlobalElementId| path.split_last().map(|(_, around)| around.to_vec());
    let beside = |l: &&List| l.rows.iter().any(|r| around(&r.path) == around(&path));
    let same = || lists.iter().filter(|l| l.own.context == page);
    let list = same().find(beside).or_else(|| same().next())?;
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
    let id = window.window_handle().window_id();
    rows.due.set(Some(id));
    rows.scroll.replace(scroll);
    if let Some(left) = rows.find(row, window, Kept::left).flatten() {
        rows.left.borrow_mut().insert((id, context), left);
    }
    row.focus(window, cx);
}

/// The page's root: its key context, the arrows, Home and End. `scroll` is what its rows scroll in; without one they are
/// in a [`LongList`](crate::in_view::LongList). Tab stops at one row: the one the user left, else the chosen one, else the
/// first.
///
/// When the row with the focus goes, the one that took its place gets it, or the last one. In a long table or list a row
/// can also be missing because it scrolled away. If that is not clear, the focus stays, and [`go`] moves it. A list of your
/// own that builds only the rows in view does not tell: its row loses the focus when it scrolls away.
///
/// Rows of two lists can have the same ids, as long as each `page` has an id of its own. One without an id gets the
/// `context` as its id.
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

fn arrows<E: InteractiveElement>(mut page: E, context: &'static str, scroll: Option<&ScrollHandle>) -> E {
    let mut keys = KeyContext::default();
    keys.add(context);
    keys.add(CONTEXT);
    let (next, prev, end) = (scroll.cloned(), scroll.cloned(), scroll.cloned());
    page.interactivity().element_id.get_or_insert_with(|| context.into());
    let own = Token::new(Own {
        context,
        scroll: scroll.cloned(),
    });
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
                window: window.window_handle().window_id(),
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
    let row = window
        .focused(cx)
        .and_then(|part| rows.find(&part, window, Kept::left))
        .flatten();
    let page = (window.window_handle().window_id(), context);
    let mut left = rows.left.borrow_mut();
    match row {
        Some(row) => left.insert(page, row),
        None => left.remove(&page),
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
    let id = window.window_handle().window_id();
    let Some(rows) = cx.try_global::<Rows>() else { return };
    let Some((own, row)) = rows.left.borrow().get(&(id, context)).cloned() else {
        return;
    };
    let focus = row.focus.clone();
    let place = Place::On(context);
    rows.wanted.borrow_mut().insert(id, Wanted { id: own, row, place });
    focus.focus(window, cx);
}

/// Gives the focus to the row `id`, which shows from the next frame on, such as the first one behind "Show all". It is the
/// row in the list with this `scroll`, or when no list on screen has this scroll, the only one with this id.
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
    let own = window.window_handle().window_id();
    let mut wanted = Wanted {
        id: id.into(),
        row: Row::new(false, cx),
        place: Place::In(scroll.clone()),
    };
    let shown = rows.shown.borrow();
    let drawn = shown.get(&own).and_then(|shown| wanted.find(&shown.lists));
    let drawn = drawn.and_then(|focus| rows.find(&focus, window, |k| k.row.clone()));
    drop(shown);
    let again = || {
        let before = rows
            .wanted
            .borrow()
            .get(&own)
            .filter(|w| w.id == wanted.id)?
            .row
            .clone();
        before.focus.is_focused(window).then_some(before)
    };
    // One that is out of view, or in no list.
    let away = || {
        let kept = rows.kept.borrow();
        let same = kept.get(&(own, wanted.id.clone()))?;
        let mut same = same
            .iter()
            .filter(|k| k.row.page.get().is_none() || !k.row.focus.is_rendered(window));
        let only = same.next()?;
        same.next().is_none().then(|| only.row.clone())
    };
    if let Some(row) = drawn.or_else(again).or_else(away) {
        wanted.row = row;
    }
    let row = wanted.row.focus.clone();
    rows.wanted.borrow_mut().insert(own, wanted);
    rows.due.set(Some(own));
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
    let key = (window.window_handle().window_id(), id.clone());
    let kept = rows.kept.borrow();
    kept.get(&key)
        .is_some_and(|same| same.iter().any(|k| k.row.focus.is_focused(window)))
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

/// A row that the arrows stop at, made with [`stop`] or [`stop_on`]. You style it
/// and add to it as to the row it was made from. Also as `kit::Stop`.
pub struct Stop {
    row: Stateful<Div>,
    // Whether it is the chosen one. None for a row that is no stop.
    on: Option<bool>,
    // Its focus, once it is laid out.
    focus: Rc<OnceCell<FocusHandle>>,
}

impl fmt::Debug for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Stop")
            .field("id", &Element::id(&self.row))
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

// A row of a table that the arrows pass.
impl From<Stateful<Div>> for Stop {
    fn from(row: Stateful<Div>) -> Self {
        Self {
            row,
            on: None,
            focus: Rc::default(),
        }
    }
}

// The row in `el`, for a card that changes its style.
pub(crate) fn as_row(el: &mut AnyElement) -> Option<&mut Stateful<Div>> {
    if el.downcast_mut::<Stop>().is_some() {
        return el.downcast_mut::<Stop>().map(|stop| &mut stop.row);
    }
    el.downcast_mut()
}

impl Stop {
    pub(crate) fn map_row(mut self, f: impl FnOnce(Stateful<Div>) -> Stateful<Div>) -> Self {
        self.row = f(self.row);
        self
    }

    // Gives the row its focus. Only here are the ids around it known.
    fn find_focus(&mut self, path: &GlobalElementId, window: &Window, cx: &App) {
        let Some(on) = self.on else { return };
        let Some(this) = cx.try_global::<Rows>().and_then(|rows| rows.row(path, window, cx)) else {
            return;
        };
        let _ = self.focus.set(this.focus.clone());
        let (path, told) = (path.clone(), this.focus.clone());
        let row = mem::replace(&mut self.row, div().id("row"));
        self.row = placed(row, Some(this.focus.clone()))
            .track_focus(&this.focus)
            .on_action(move |_: &Where, _, cx| {
                let mut found = cx.global::<Rows>().found.borrow_mut();
                if found.list.is_none() {
                    found.row.get_or_insert_with(|| told.clone());
                }
                drop(found);
                cx.propagate();
            })
            .on_prepaint(move |b, window, cx| {
                let focused = this.focus.is_focused(window);
                let drawn = Drawn {
                    path,
                    row: this,
                    on,
                    at: b.origin,
                    kept: false,
                    parts: vec![],
                };
                draw(drawn, window, cx);
                let own = window.window_handle().window_id();
                if !focused {
                    return;
                }
                let Some(rows) = cx.try_global::<Rows>().filter(|r| r.due.get() == Some(own)) else {
                    return;
                };
                rows.due.set(None);
                rows.end.set(None);
                let scroll = rows.scroll.borrow().clone();
                match scroll {
                    Some(scroll) => into_view(&scroll, b, window, cx),
                    None => window.request_autoscroll(b),
                }
            });
    }
}

impl Styled for Stop {
    fn style(&mut self) -> &mut StyleRefinement {
        self.row.style()
    }
}

impl InteractiveElement for Stop {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.row.interactivity()
    }
}

impl StatefulInteractiveElement for Stop {}

impl ParentElement for Stop {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.row.extend(elements);
    }
}

impl Element for Stop {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.row)
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.row.source_location()
    }

    fn a11y_role(&self) -> Option<Role> {
        self.row.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.row.write_a11y_info(node);
    }

    fn a11y_synthetic_children(&mut self, prepaint: &mut Self::PrepaintState, builder: &mut A11ySubtreeBuilder) {
        Element::a11y_synthetic_children(&mut self.row, prepaint, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        if let Some(id) = id {
            self.find_focus(id, window, cx);
        }
        self.row.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.row.prepaint(id, inspector, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.row.paint(id, inspector, bounds, layout, prepaint, window, cx);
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
pub fn stop(row: Stateful<Div>, c: &Colors, cx: &App) -> Stop {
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
pub fn stop_on(row: Stateful<Div>, on: bool, c: &Colors, cx: &App) -> Stop {
    if !cx.has_global::<Rows>() {
        return row.into();
    }
    let bg = c.list_focus_selected;
    let focus: Rc<OnceCell<FocusHandle>> = Rc::default();
    let here = focus.clone();
    let row = row
        .tab_group()
        .tab_index(ORDER)
        .focus_visible(move |d| d.bg(bg))
        .child(mark(c, move |window, _| {
            here.get().is_some_and(|f| f.is_focused(window))
        }));
    Stop {
        row,
        on: Some(on),
        focus,
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::prelude::*;
    use gpui_kit::{
        Context, FocusHandle, IntoElement, KeyUpEvent, Keystroke, Render, ScrollHandle, SharedString, TestAppContext,
        VisualTestContext, Window, div,
    };

    use super::{MAX_KEPT, Rows, again, go, leave, over, over_own, stop};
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

    struct Passing {
        from: usize,
    }

    impl Render for Passing {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = Theme::of(cx).c;
            let rows: Vec<_> = (self.from..self.from + 100)
                .map(|i| stop(kit::row(("row", i), &c), &c, cx))
                .collect();
            over(div().id("page"), "Passing", None).children(rows)
        }
    }

    #[gpui_kit::test]
    fn the_number_of_kept_rows_stays_bounded(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, _| Passing { from: 0 });
        cx.run_until_parked();
        let mut most = 0;
        // With no focus, and then with the focus on one row after the other.
        for keys in ["", "tab down down"] {
            for _ in 0..200 {
                page.update(cx, |p, cx| {
                    p.from += 100;
                    cx.notify();
                });
                cx.run_until_parked();
                cx.simulate_keystrokes(keys);
                let kept = cx.update(|_, cx| cx.global::<Rows>().count());
                assert!(kept <= MAX_KEPT + 100, "{kept}");
                most = most.max(kept);
            }
        }
        assert!(most > MAX_KEPT / 2);
    }

    #[gpui_kit::test]
    fn a_row_keeps_the_focus_of_another_window(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let other = cx.add_window(|_, _| Passing { from: 0 });
        cx.run_until_parked();
        // It is not drawn, so only the window knows of it.
        let focused = other.update(cx, |_, window, cx| {
            go("away", &ScrollHandle::new(), window, cx);
            window.focused(cx).map(|row| row.downgrade())
        });
        let focused = focused.unwrap();
        assert!(focused.is_some());
        let (page, cx) = cx.add_window_view(|_, _| Passing { from: 0 });
        for _ in 0..100 {
            page.update(cx, |p, cx| {
                p.from += 100;
                cx.notify();
            });
            cx.run_until_parked();
        }
        let now = other.update(cx, |_, window, cx| {
            go("away", &ScrollHandle::new(), window, cx);
            window.focused(cx).map(|row| row.downgrade())
        });
        assert!(now.unwrap() == focused);
    }
}
