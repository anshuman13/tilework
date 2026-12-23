//! The arrow keys over the rows of a page that keeps no cursor of its own. A page calls [`over`] on its root and
//! [`kit::stop`](crate::kit::stop) on each row that opens something: ↑ and ↓ move the focus between the rows on screen,
//! Enter clicks the focused one, and it scrolls into view.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use gpui_kit::component::ElementExt;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::reveal::into_view;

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
// The line of a `split`, which takes the arrows also in a page with rows.
pub(crate) const LINE: &str = "SplitLine";
// The rows come after the page's controls in the order of Tab, and tell themselves from them by it.
const ORDER: isize = 1;
const MAX_KEPT: usize = 4000;
const MARK_W: Pixels = px(2.);

#[derive(Default)]
struct Rows {
    // By the row's element id, so a row keeps the focus over a redraw.
    handles: RefCell<HashMap<ElementId, FocusHandle>>,
    // The focused row is to scroll into view at the next frame, in this page.
    due: Cell<bool>,
    scroll: RefCell<Option<ScrollHandle>>,
    // The row the arrows stood on last, by page context.
    left: RefCell<HashMap<&'static str, FocusHandle>>,
}

impl Global for Rows {}

impl Rows {
    fn handle(&self, id: ElementId, cx: &App) -> FocusHandle {
        let mut handles = self.handles.borrow_mut();
        if handles.len() > MAX_KEPT {
            handles.clear();
        }
        let new = || cx.focus_handle().tab_index(ORDER).tab_stop(true);
        handles.entry(id).or_insert_with(new).clone()
    }
}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Rows::default());
    cx.bind_keys([
        KeyBinding::new("down", NextRow, Some(CONTEXT)),
        KeyBinding::new("up", PrevRow, Some(CONTEXT)),
        KeyBinding::new("enter", NoAction {}, Some(CONTROL)),
        KeyBinding::new("space", NoAction {}, Some(CONTROL)),
        KeyBinding::new("down", NoAction {}, Some(LINE)),
        KeyBinding::new("up", NoAction {}, Some(LINE)),
    ]);
}

fn is_row(handle: &FocusHandle) -> bool {
    handle.tab_index == ORDER && handle.tab_stop
}

// `within` keeps to the rows inside it, on a page with another list beside it.
fn step(
    down: bool,
    context: &'static str,
    scroll: Option<&ScrollHandle>,
    within: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) {
    let from = window.focused(cx);
    let on_row = from.as_ref().is_some_and(is_row);
    // Up in the search field or on the page itself leads nowhere.
    if !down && !on_row {
        return cx.propagate();
    }
    // One stop on the way, taken anew after 1, 2, 4, 8 and so on: to meet it again is to have gone round.
    let mut seen = None;
    for n in 1_usize.. {
        if down {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        let now = window.focused(cx);
        let inside = |row: &FocusHandle| within.is_none_or(|w| w.contains(row, window));
        if now.as_ref().is_some_and(|row| is_row(row) && inside(row)) {
            if let Some(rows) = cx.try_global::<Rows>() {
                rows.due.set(true);
                rows.scroll.replace(scroll.cloned());
                rows.left.borrow_mut().extend(now.map(|row| (context, row)));
            }
            return;
        }
        // Past the first or last row, or no rows at all.
        if on_row || now == from || now == seen {
            break;
        }
        if n.is_power_of_two() {
            seen = now;
        }
    }
    if let Some(from) = from {
        from.focus(window, cx);
    }
}

/// The page's root: its key context and the arrows. `scroll` is what its rows scroll in; without one they are in a
/// [`LongList`](crate::in_view::LongList).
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
    arrows(page, context, scroll, None)
}

/// [`over`] for one of two lists that show together: the arrows stay in this one, which has the focus `own`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(rows: Div, scroll: &ScrollHandle, own: &FocusHandle) -> impl IntoElement {
/// keys::over_own(kit::page("trips", rows).track_scroll(scroll), "Trips", scroll, own)
/// # }
/// ```
pub fn over_own<E: InteractiveElement>(page: E, context: &'static str, scroll: &ScrollHandle, own: &FocusHandle) -> E {
    arrows(page.track_focus(own), context, Some(scroll), Some(own))
}

fn arrows<E: InteractiveElement>(
    page: E,
    context: &'static str,
    scroll: Option<&ScrollHandle>,
    within: Option<&FocusHandle>,
) -> E {
    let mut keys = KeyContext::default();
    keys.add(context);
    keys.add(CONTEXT);
    let (next, prev) = (scroll.cloned(), scroll.cloned());
    let (own, same) = (within.cloned(), within.cloned());
    page.key_context(keys)
        .on_action(move |_: &NextRow, window, cx| step(true, context, next.as_ref(), own.as_ref(), window, cx))
        .on_action(move |_: &PrevRow, window, cx| step(false, context, prev.as_ref(), same.as_ref(), window, cx))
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
    match window.focused(cx).filter(is_row) {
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
    let row = rows.handle(id.into(), cx);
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
fn mark(c: &Colors, has_keys: impl Fn(&Window, &App) -> bool + 'static) -> impl IntoElement {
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

/// Makes `row` one the arrows stop at. Also as `kit::stop`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors, cx: &App) -> impl IntoElement {
/// kit::stop(kit::row("oslo", c).child("Oslo"), c, cx).on_click(|_, _, _| println!("opened"))
/// # }
/// ```
pub fn stop(mut row: Stateful<Div>, c: &Colors, cx: &App) -> Stateful<Div> {
    let Some(id) = row.interactivity().element_id.clone() else {
        return row;
    };
    let Some(rows) = cx.try_global::<Rows>() else {
        return row;
    };
    let focus = rows.handle(id, cx);
    let bg = c.list_focus_selected;
    let here = focus.clone();
    row.track_focus(&focus)
        .focus_visible(move |d| d.bg(bg))
        .child(mark(c, move |window, _| here.is_focused(window)))
        .on_prepaint(move |b, window, cx| {
            if !focus.is_focused(window) {
                return;
            }
            let Some(rows) = cx.try_global::<Rows>().filter(|r| r.due.take()) else {
                return;
            };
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
