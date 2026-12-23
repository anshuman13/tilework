// What stands over a page: dialogs with content, side panels, popovers and hover cards.
use std::fmt;
use std::rc::Rc;

use gpui_kit::base::FocusTrapElement;
use gpui_kit::component::Selectable;
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::popover::Popover;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::dialog::Dismiss;
use crate::hooks::hooks;
use crate::reveal::follow_focus;
use crate::theme::Theme;
use crate::tokens;

const CONTEXT: &str = "Modal";
// Under a question and under what opens from a field in it, which gpui-kit draws at 100.
const LAYER: usize = 1;

type Close = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", Dismiss, Some(CONTEXT))]);
}

/// Content over the whole window, in the middle or as a panel at the `side`. Tab stays in it, and Escape, its close
/// button or a click beside it closes it. Draw it for as long as it is open; the focus goes back when it is gone. A
/// question with two answers is [`kit::dialog`](crate::kit::dialog).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Modal::new("trip", "New trip", |_, _, _| println!("closed"))
///     .text("You can change all of it later.")
///     .child("The form")
///     .button(Button::new("make", "Make it").primary())
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Modal {
    id: SharedString,
    title: SharedString,
    text: Option<SharedString>,
    width: Pixels,
    side: bool,
    held: bool,
    first: Option<FocusHandle>,
    body: Vec<AnyElement>,
    foot: Vec<Button>,
    close: Close,
}

impl fmt::Debug for Modal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Modal")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("side", &self.side)
            .finish_non_exhaustive()
    }
}

impl Modal {
    /// A dialog with this title. `close` runs when the user closes it: stop drawing it then. Escape and a click beside
    /// it come as an empty `ClickEvent`.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            text: None,
            width: tokens::W_DIALOG,
            side: false,
            held: false,
            first: None,
            body: vec![],
            foot: vec![],
            close: Rc::new(close),
        }
    }

    /// A line under the title that says what this is for.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// A panel over the full height at the right of the window.
    pub fn side(mut self) -> Self {
        self.side = true;
        self
    }

    /// Wider or narrower than a question. It is at most as wide as the window.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// A click beside it does not close it, for a form that would lose what was typed.
    pub fn held(mut self) -> Self {
        self.held = true;
        self
    }

    /// Puts the focus here when it opens, such as in its first field: `.focus(&name.focus_handle(cx))`. The focus goes
    /// back all the same when it closes, which it does not when the app moves it itself.
    pub fn focus(mut self, field: &FocusHandle) -> Self {
        self.first = Some(field.clone());
        self
    }

    /// A button at its foot. The main one comes last.
    pub fn button(mut self, button: Button) -> Self {
        self.foot.push(button);
        self
    }
}

impl ParentElement for Modal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let first = self.first;
        let focus = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let back = window.focused(cx);
            let focus = cx.focus_handle();
            let own = focus.clone();
            // After the first frame, which tells whether the app put the focus in a field of the dialog.
            window.defer(cx, move |window, cx| {
                if !own.contains_focused(window, cx) {
                    first.unwrap_or(own).focus(window, cx);
                }
            });
            cx.on_release_in(window, move |_, window, cx| {
                // Not when closing it put the focus somewhere else.
                let elsewhere = window.focused(cx).is_some_and(|now| now.is_rendered(window));
                if let Some(back) = back.filter(|_| !elsewhere) {
                    back.focus(window, cx);
                }
            })
            .detach();
            focus
        });
        let focus = focus.read(cx).clone();
        let scroll = window.use_keyed_state(
            ElementId::from((ElementId::from(self.id.clone()), "scroll")),
            cx,
            |_, _| ScrollHandle::new(),
        );
        let scroll = scroll.read(cx).clone();
        let size = window.viewport_size();
        let side = self.side;
        let close = self.close;
        let head = div()
            .flex()
            .items_start()
            .gap(tokens::SPACE_8)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(tokens::SPACE_4)
                    .child(
                        div()
                            .text_size(tokens::TEXT_TITLE)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.fg_strong)
                            .child(self.title.clone()),
                    )
                    .children(self.text.clone().map(|t| div().text_color(c.fg_muted).child(t))),
            )
            .child(IconButton::new("close", hooks().strings.close, "close").on_click({
                let close = close.clone();
                move |event, window, cx| close(event, window, cx)
            }));
        let body = div()
            .id("body")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(tokens::SPACE_12)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(self.body);
        let body = follow_focus(body, &scroll);
        let foot = (!self.foot.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .flex_none()
                .justify_end()
                .gap(tokens::SPACE_8)
                .children(self.foot)
        });
        let beside = (!self.held).then(|| close.clone());
        let card = div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .w(self.width)
            .max_w(size.width)
            .p(tokens::SPACE_16)
            .border_color(c.border_strong)
            .bg(c.surf_overlay)
            .shadow_lg()
            .map(|d| {
                if side {
                    d.h_full().border_l_1()
                } else {
                    d.max_h(size.height - tokens::SPACE_24 * 2.)
                        .rounded(tokens::R_DIALOG)
                        .border_1()
                }
            })
            .occlude()
            .child(head)
            .child(body)
            .children(foot);
        let layer = div()
            .id(self.id.clone())
            .role(Role::Dialog)
            .aria_label(self.title)
            .when_some(self.text, |d, t| d.aria_description(t))
            .key_context(CONTEXT)
            .on_action(move |_: &Dismiss, window, cx| close(&ClickEvent::default(), window, cx))
            .occlude()
            // The card stops its own clicks, and so does what opens from a field in it.
            .when_some(beside, |d, close| {
                d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    close(&ClickEvent::default(), window, cx)
                })
            })
            .flex()
            .map(|d| {
                if side {
                    d.justify_end()
                } else {
                    d.items_center().justify_center()
                }
            })
            .w(size.width)
            .h(size.height)
            .text_size(tokens::TEXT_BODY)
            .text_color(c.fg)
            .font_weight(FontWeight::NORMAL)
            .whitespace_normal()
            .bg(c.surf_bg.opacity(0.6))
            .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .focus_trap(self.id, &focus);
        deferred(anchored().position(point(Pixels::ZERO, Pixels::ZERO)).child(layer)).with_priority(LAYER)
    }
}

/// Content that opens at a button and stays until a click beside it or Escape. What it returns is gpui-kit's builder,
/// for its `anchor`, `open` and `on_open_change`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// popover("filters", Button::new("open", "Filters"), |_, _| "What to show")
/// # }
/// ```
pub fn popover<E: IntoElement + 'static>(
    id: impl Into<ElementId>,
    trigger: impl Selectable + IntoElement + 'static,
    content: impl Fn(&mut Window, &mut App) -> E + 'static,
) -> Popover {
    Popover::new(id)
        .trigger(trigger)
        .rounded(tokens::R_MENU)
        .p(tokens::SPACE_12)
        .text_size(tokens::TEXT_SMALL)
        .content(move |_, window, cx| content(window, cx))
}

/// More about something while the pointer rests on it. Say nothing here that is not said elsewhere: the keyboard does
/// not reach it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// hover_card("who", Avatar::new("Ada Example"), |_, _| "Wrote three notes")
/// # }
/// ```
pub fn hover_card<E: IntoElement + 'static>(
    id: impl Into<ElementId>,
    trigger: impl IntoElement + 'static,
    content: impl Fn(&mut Window, &mut App) -> E + 'static,
) -> HoverCard {
    HoverCard::new(id)
        .trigger(trigger)
        .rounded(tokens::R_MENU)
        .p(tokens::SPACE_12)
        .text_size(tokens::TEXT_SMALL)
        .content(move |_, window, cx| content(window, cx))
}
