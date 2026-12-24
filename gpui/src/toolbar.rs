// A row of tools that is one stop of Tab, with the arrow keys inside.
use std::fmt;

use gpui_kit::accesskit::Orientation;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::tokens;

actions!(
    tilework,
    [
        /// Tab in a toolbar: goes to what comes after it.
        LeaveTools,
        /// Shift and Tab in a toolbar: goes to what comes before it.
        LeaveToolsBack
    ]
);

const CONTEXT: &str = "Toolbar";
// What opens from a tool or a row and keeps its own keys, by the key contexts of gpui-kit and of our dialogs.
const OVER: [&str; 4] = ["PopoverContent", "PopupMenu", "Modal", "Question"];

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", LeaveTools, Some(CONTEXT)),
        KeyBinding::new("shift-tab", LeaveToolsBack, Some(CONTEXT)),
    ]);
}

/// Tools in a row, made with [`toolbar`].
#[derive(IntoElement)]
#[must_use]
pub struct Toolbar {
    id: ElementId,
    row: Stateful<Div>,
}

impl fmt::Debug for Toolbar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toolbar").field("id", &self.id).finish_non_exhaustive()
    }
}

/// A row of tools over what they work on. Part them with [`Divider::upright`](crate::Divider::upright), and push the
/// last ones to the right with `div().flex_1()`. Tools without room go on another line. Tab goes in and out of it, and ←, →, Home and End move between its tools.
/// `label` is what a screen reader calls it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// toolbar("tools", "Map tools", c)
///     .child(IconButton::new("undo", "Undo", "discard"))
///     .child(Divider::new().upright())
///     .child(IconButton::new("pin", "Pin", "pinned").on(true))
/// # }
/// ```
pub fn toolbar(id: impl Into<ElementId>, label: impl Into<SharedString>, c: &Colors) -> Toolbar {
    let id = id.into();
    let row = div()
        .id(id.clone())
        .role(Role::Toolbar)
        .aria_label(label.into())
        .aria_orientation(Orientation::Horizontal)
        .flex()
        .flex_none()
        .flex_wrap()
        .max_w_full()
        .items_center()
        // Lines as high as their tools, so that a divider is too.
        .content_center()
        .gap(tokens::SPACE_4)
        .min_h(tokens::H_HEADER + tokens::SPACE_6)
        .px(tokens::SPACE_8)
        .py(tokens::SPACE_4)
        .bg(c.surf_bg)
        .border_b_1()
        .border_color(c.border);
    Toolbar { id, row }
}

impl Styled for Toolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        self.row.style()
    }
}

impl ParentElement for Toolbar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.row.extend(elements);
    }
}

impl InteractiveElement for Toolbar {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.row.interactivity()
    }
}

impl StatefulInteractiveElement for Toolbar {}

// Whether the keys are in something that opened from a part of what has this key context, such as a tool.
pub(crate) fn is_over(context: &str, window: &Window) -> bool {
    let contexts = window.context_stack();
    let inside = contexts.iter().rev().take_while(|c| !c.contains(context));
    inside.into_iter().any(|c| OVER.iter().any(|over| c.contains(over)))
}

// Goes to the next tool or the one before, and stays at the ends.
fn step(tools: &FocusHandle, on: bool, window: &mut Window, cx: &mut App) -> bool {
    let from = window.focused(cx);
    if on {
        window.focus_next(cx);
    } else {
        window.focus_prev(cx);
    }
    let moved = window.focused(cx) != from && tools.contains_focused(window, cx);
    if let Some(from) = from.filter(|_| !moved) {
        from.focus(window, cx);
    }
    moved
}

// Goes to the last tool, or the first.
fn to_end(tools: &FocusHandle, last: bool, window: &mut Window, cx: &mut App) {
    let from = window.focused(cx);
    // In a window with nothing but these tools Tab comes round to where it started.
    while step(tools, last, window, cx) && window.focused(cx) != from {}
}

impl RenderOnce for Toolbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tools = window.use_keyed_state(self.id, cx, |_, cx| cx.focus_handle());
        let tools = tools.read(cx).clone();
        let (next, back, keys) = (tools.clone(), tools.clone(), tools.clone());
        // From the tool at the end, the window's own Tab leads out.
        let leave = |tools: FocusHandle, on: bool| {
            move |window: &mut Window, cx: &mut App| {
                if !is_over(CONTEXT, window) {
                    to_end(&tools, on, window, cx);
                }
                cx.propagate();
            }
        };
        let (next, back) = (leave(next, true), leave(back, false));
        self.row
            .track_focus(&tools)
            .key_context(CONTEXT)
            .on_action(move |_: &LeaveTools, window, cx| next(window, cx))
            .on_action(move |_: &LeaveToolsBack, window, cx| back(window, cx))
            .on_key_down(move |e, window, cx| {
                if e.keystroke.modifiers.modified() || is_over(CONTEXT, window) {
                    return;
                }
                match e.keystroke.key.as_str() {
                    "right" => _ = step(&keys, true, window, cx),
                    "left" => _ = step(&keys, false, window, cx),
                    "home" => to_end(&keys, false, window, cx),
                    "end" => to_end(&keys, true, window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            })
            // A press between the tools leaves the focus where it is.
            .on_any_mouse_down(|_, window, _| window.prevent_default())
    }
}
