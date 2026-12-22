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
// The rows come after the page's controls in the order of Tab, and tell themselves from them by it.
const ORDER: isize = 1;
// Controls stepped over on the way from the page to its first row.
const MAX_CONTROLS: usize = 200;
const MAX_KEPT: usize = 4000;

#[derive(Default)]
struct Rows {
    // By the row's element id, so a row keeps the focus over a redraw.
    handles: RefCell<HashMap<ElementId, FocusHandle>>,
    // The focused row is to scroll into view at the next frame, in this page.
    due: Cell<bool>,
    scroll: RefCell<Option<ScrollHandle>>,
}

impl Global for Rows {}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(Rows::default());
    cx.bind_keys([
        KeyBinding::new("down", NextRow, Some(CONTEXT)),
        KeyBinding::new("up", PrevRow, Some(CONTEXT)),
    ]);
}

fn is_row(handle: &FocusHandle) -> bool {
    handle.tab_index == ORDER && handle.tab_stop
}

fn step(down: bool, scroll: Option<&ScrollHandle>, window: &mut Window, cx: &mut App) {
    let from = window.focused(cx);
    let on_row = from.as_ref().is_some_and(is_row);
    // Up in the search field or on the page itself leads nowhere.
    if !down && !on_row {
        return cx.propagate();
    }
    for _ in 0..MAX_CONTROLS {
        if down {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        let now = window.focused(cx);
        if now.as_ref().is_some_and(is_row) {
            if let Some(rows) = cx.try_global::<Rows>() {
                rows.due.set(true);
                rows.scroll.replace(scroll.cloned());
            }
            return;
        }
        // Past the first or last row, or no rows at all.
        if on_row || now == from {
            break;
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
    let mut keys = KeyContext::default();
    keys.add(context);
    keys.add(CONTEXT);
    let (next, prev) = (scroll.cloned(), scroll.cloned());
    page.key_context(keys)
        .on_action(move |_: &NextRow, window, cx| step(true, next.as_ref(), window, cx))
        .on_action(move |_: &PrevRow, window, cx| step(false, prev.as_ref(), window, cx))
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
    let focus = {
        let mut handles = rows.handles.borrow_mut();
        if handles.len() > MAX_KEPT {
            handles.clear();
        }
        let new = || cx.focus_handle().tab_index(ORDER).tab_stop(true);
        handles.entry(id).or_insert_with(new).clone()
    };
    let bg = c.list_focus_selected;
    row.track_focus(&focus)
        .focus_visible(move |d| d.bg(bg))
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
    use gpui_kit::{Context, FocusHandle, IntoElement, KeyUpEvent, Keystroke, Render, TestAppContext, Window, div};

    use super::{over, stop};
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
                .child(kit::button("add", "Add", &c).tab_index(0))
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
}
