// What stands over a page: dialogs with content, side panels, popovers and hover cards.
use std::any::Any;
use std::fmt;
use std::rc::Rc;

use gpui_kit::base::actions::{Cancel, Confirm};
use gpui_kit::base::{FocusTrapElement, PopoverState, Popup, StyledExt, v_flex};
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::{Selectable, ThemeStyled};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::dialog::{Dismiss, more_below, scroll_on_keys};
use crate::held::{once, pressed_here};
use crate::hooks::hooks;
use crate::keys::as_row;
use crate::layer::Layer;
use crate::reveal::follow_focus;
use crate::theme::Theme;
use crate::tokens;

pub(crate) const CONTEXT: &str = "Modal";
// Under a question and under what opens from a field in it, which gpui-kit draws at 100.
const LAYER: usize = 1;
// The part of the window's height that the title and the text of a dialog take at most without scrolling.
const HEAD_MOST: f32 = 0.2;

// What gpui-kit keeps between the window and what opens at a button.
const MARGIN: Pixels = tokens::SPACE_8;

type Close = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn init(cx: &mut App) {
    // No binding of the page around takes Escape, and what is in the dialog hears it before the dialog does.
    cx.bind_keys([KeyBinding::new("escape", NoAction {}, Some(CONTEXT))]);
}

/// Content over the whole window, in the middle or as a panel at the `side`. Tab stays in it, and Escape, its close
/// button or a click beside it closes it. What does not fit in the window scrolls, and the buttons stay. Draw it for as
/// long as it is open; the focus goes back when it is gone. A question with two answers is
/// [`kit::dialog`](crate::kit::dialog).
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

// Keeps a part that cuts what does not fit, such as a list, at its full height, so that the area around it scrolls.
fn whole(mut part: AnyElement) -> AnyElement {
    let keep = |style: &mut StyleRefinement| {
        if style.overflow.y == Some(Overflow::Hidden) && style.flex_shrink.is_none() {
            style.flex_shrink = Some(0.);
        }
    };
    if let Some(part) = part.downcast_mut::<Div>() {
        keep(part.style());
    } else if let Some(part) = as_row(&mut part) {
        keep(part.style());
    }
    part
}

// How high this text gets in this width.
fn height(text: &SharedString, size: Pixels, weight: FontWeight, room: Pixels, window: &Window) -> Pixels {
    let mut style = window.text_style();
    style.font_size = size.into();
    style.font_weight = weight;
    let line = style.line_height_in_pixels(window.rem_size());
    let run = style.to_run(text.len());
    let shaped = window
        .text_system()
        .shape_text(text.clone(), size, &[run], Some(room), None);
    shaped.map_or(line, |lines| lines.iter().map(|l| l.size(line).height).sum())
}

impl RenderOnce for Modal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let first = self.first;
        let layer = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            let focus = cx.focus_handle();
            let own = focus.clone();
            // After the first frame, which tells whether the app put the focus in a field of the dialog.
            window.defer(cx, move |window, cx| {
                if !own.contains_focused(window, cx) {
                    first.unwrap_or(own).focus(window, cx);
                }
            });
            Layer::opened(focus, window, cx)
        });
        let focus = layer.read(cx).focus.clone();
        let rest_of_click = layer.read(cx).rest_of_click();
        let scroll = window.use_keyed_state(
            ElementId::from((ElementId::from(self.id.clone()), "scroll")),
            cx,
            |_, _| ScrollHandle::new(),
        );
        let scroll = scroll.read(cx).clone();
        let size = window.viewport_size();
        let side = self.side;
        let close = self.close;
        let room = self.width.min(size.width) - tokens::SPACE_16 * 2. - tokens::H_CONTROL - tokens::SPACE_8;
        let words = height(&self.title, tokens::TEXT_TITLE, FontWeight::MEDIUM, room, window)
            + self.text.as_ref().map_or(Pixels::ZERO, |t| {
                tokens::SPACE_4 + height(t, tokens::TEXT_BODY, FontWeight::NORMAL, room, window)
            });
        // Longer ones scroll with the content, or they leave it no room.
        let stays = words <= size.height * HEAD_MOST;
        let title = div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(tokens::SPACE_4)
            .child(
                div()
                    .text_size(tokens::TEXT_TITLE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(self.title.clone()),
            )
            .children(self.text.clone().map(|t| div().text_color(c.fg_muted).child(t)));
        let cross = IconButton::new("close", hooks().strings.close, "close").on_click({
            let close = close.clone();
            move |event, window, cx| close(event, window, cx)
        });
        let cross = scroll_on_keys(div().flex_none(), &scroll, |_| true).child(cross);
        let (above, inside) = if stays {
            (Some(title), None)
        } else {
            (None, Some(title))
        };
        let body = div()
            .id("body")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .gap(tokens::SPACE_12)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(inside.map(|d| d.flex_none()))
            .children(self.body.into_iter().map(whole));
        let body = follow_focus(body, &scroll);
        // The cross comes first for Tab and stands at the right.
        let row = div().flex().flex_row_reverse().gap(tokens::SPACE_8).child(cross);
        let content = match above {
            Some(title) => vec![row.child(title.flex_1()).into_any_element(), body.into_any_element()],
            None => vec![row.flex_1().min_h_0().child(body).into_any_element()],
        };
        let foot = (!self.foot.is_empty()).then(|| {
            scroll_on_keys(div(), &scroll, |_| true)
                .relative()
                .child(more_below(&scroll, tokens::SPACE_16, &c))
                .flex()
                .flex_wrap()
                .flex_none()
                .justify_end()
                .gap(tokens::SPACE_8)
                .children(self.foot)
        });
        let beside = (!self.held).then(|| close.clone());
        let escape = close.clone();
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
            .children(content)
            .children(foot);
        let own = focus.clone();
        let layer = scroll_on_keys(pressed_here(div()), &scroll, move |window| own.is_focused(window))
            .id(self.id.clone())
            .role(Role::Dialog)
            .aria_label(self.title)
            .when_some(self.text, |d, t| d.aria_description(t))
            .key_context(CONTEXT)
            .on_action(move |_: &Dismiss, window, cx| close(&ClickEvent::default(), window, cx))
            .on_key_down(move |e, window, cx| {
                if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() {
                    cx.stop_propagation();
                    // A held one closed what was over it.
                    if !e.is_held {
                        escape(&ClickEvent::default(), window, cx);
                    }
                }
            })
            .occlude()
            // The card stops its own clicks, and so does what opens from a field in it.
            .when_some(beside, |d, close| {
                d.on_mouse_down(MouseButton::Left, move |e, window, cx| {
                    // A double click closes one of two.
                    if e.click_count < 2 {
                        close(&ClickEvent::default(), window, cx);
                    }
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
            .child(rest_of_click)
            .child(card.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .focus_trap(self.id, &focus);
        deferred(anchored().position(point(Pixels::ZERO, Pixels::ZERO)).child(layer)).with_priority(LAYER)
    }
}

/// Content that opens at a button and stays until Escape, a click beside it or another press of the button. The focus goes
/// into it, Tab stays in it, and the focus goes back when it closes. It scrolls when it is higher than the window.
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
    let any: &dyn Any = &trigger;
    let label = any
        .downcast_ref::<Button>()
        .map(|b| b.label.clone())
        .or_else(|| any.downcast_ref::<IconButton>().map(|b| b.label.clone()));
    Popover {
        id: id.into(),
        label,
        trigger: Box::new(|open| {
            let open = open || trigger.is_open();
            trigger.open(open).into_any_element()
        }),
        content: Box::new(move |window, cx| content(window, cx).into_any_element()),
        anchor: Anchor::TopLeft,
        open: None,
        change: None,
        style: StyleRefinement::default(),
    }
}

type Content = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;
type Change = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// What [`popover`] returns. Its style is that of the card.
#[derive(IntoElement)]
#[must_use]
pub struct Popover {
    id: ElementId,
    label: Option<SharedString>,
    trigger: Box<dyn FnOnce(bool) -> AnyElement>,
    content: Content,
    anchor: Anchor,
    open: Option<bool>,
    change: Option<Change>,
    style: StyleRefinement,
}

impl fmt::Debug for Popover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Popover")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

impl Popover {
    /// What a screen reader calls it. Without this it has the name of its [`Button`] or [`IconButton`]; give one to a
    /// popover at any other button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The corner of the card that stands at the button. At first it is the top left, so the card opens under the button.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Opens and closes it from the app, such as from a button inside it. Keep the value up to date with `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Runs when the user opens or closes it, with whether it is open now.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// gpui-kit's own popover gives no way to name its dialog or to keep Tab in it. The state, the place and the look are
// gpui-kit's, and so are the keys, which it binds in these two contexts.
impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx| PopoverState::new(false, cx));
        let layer = window.use_keyed_state(ElementId::from((self.id.clone(), "layer")), cx, |window, cx| {
            Layer::new(state.read(cx).focus_handle(cx), window, cx)
        });
        let was = state.read(cx).is_open();
        let open = self.open.unwrap_or(was);
        if open && !was {
            layer.update(cx, |layer, cx| layer.open(window, cx));
            state.update(cx, |state, cx| state.sync_open(true, window, cx));
        } else if was && !open {
            state.update(cx, |state, cx| state.set_open(false, cx));
            // Something that opens in this frame may take the focus.
            let layer = layer.clone();
            window.defer(cx, move |window, cx| {
                layer.update(cx, |layer, cx| layer.closed(window, cx))
            });
        }
        let rest_of_click = layer.read(cx).rest_of_click();
        let view = window.current_view();
        let toggle = {
            let (state, change) = (state.clone(), self.change);
            move |window: &mut Window, cx: &mut App| {
                let open = !state.read(cx).is_open();
                if open {
                    layer.update(cx, |layer, cx| layer.open(window, cx));
                    state.update(cx, |state, cx| state.show(window, cx));
                } else {
                    state.update(cx, |state, cx| state.set_open(false, cx));
                    if layer.read(cx).focus.contains_focused(window, cx) {
                        layer.update(cx, |layer, cx| layer.give_back(window, cx));
                    }
                }
                if let Some(change) = &change {
                    change(&open, window, cx);
                }
                cx.notify(view);
            }
        };
        // Not when it is closed by then.
        let dismiss = {
            let (state, toggle) = (state.clone(), toggle.clone());
            move |window: &mut Window, cx: &mut App| {
                if state.read(cx).is_open() {
                    toggle(window, cx);
                }
            }
        };
        let popup = once(Popup::new(self.id.clone(), (self.trigger)(open)), "Popover")
            .anchor(self.anchor)
            .offset(window.rem_size() * 0.25)
            .on_action({
                let toggle = toggle.clone();
                move |_: &Confirm, window, cx| toggle(window, cx)
            })
            .on_mouse_down(MouseButton::Left, {
                let state = state.clone();
                move |e, window, cx| {
                    cx.stop_propagation();
                    // Once for a double click, and not twice before it is drawn again.
                    if e.click_count < 2 && state.read(cx).is_open() == open {
                        toggle(window, cx);
                    }
                }
            });
        if !open {
            return popup;
        }
        let focus = state.read(cx).focus_handle(cx);
        let content = (self.content)(window, cx);
        let scroll = window.use_keyed_state(ElementId::from((self.id.clone(), "scroll")), cx, |_, _| {
            ScrollHandle::new()
        });
        let scroll = scroll.read(cx).clone();
        let area = v_flex()
            .id("area")
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .popover_style(cx)
            .rounded(tokens::R_MENU)
            .p(tokens::SPACE_12)
            .text_size(tokens::TEXT_SMALL)
            .child(whole(content))
            .refine_style(&self.style);
        let own = focus.clone();
        let card = scroll_on_keys(v_flex(), &scroll, move |window| own.is_focused(window))
            .id("content")
            .role(Role::Dialog)
            .when_some(self.label, |d, label| d.aria_label(label))
            .occlude()
            .tab_group()
            .key_context("PopoverContent")
            // Enter is for what has the focus in it, and never for a dialog around it.
            .on_key_down(|e, window, _| {
                if e.keystroke.key == "enter" && !e.keystroke.modifiers.modified() {
                    window.prevent_default();
                }
            })
            .on_action({
                let dismiss = dismiss.clone();
                move |_: &Cancel, window, cx| dismiss(window, cx)
            })
            .max_h(window.viewport_size().height - MARGIN * 2.)
            .child(rest_of_click)
            .child(beside(dismiss))
            .child(follow_focus(area, &scroll))
            .focus_trap("content", &focus);
        popup.content(card)
    }
}

// Runs `close` after a press beside the card this stands in. What opens from the card, such as the list of a select, lies
// over the window and takes its own presses, and so does a toast.
pub(crate) fn beside(close: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement {
    let close = Rc::new(close);
    canvas(
        |_, window, _| {
            let all = Bounds::new(Point::default(), window.viewport_size());
            window.insert_hitbox(all, HitboxBehavior::Normal)
        },
        move |card, all, window, _| {
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && e.click_count < 2
                    && !card.contains(&e.position)
                    && all.is_hovered(window)
                {
                    // Last, so that a control that was pressed keeps the focus.
                    let close = close.clone();
                    window.defer(cx, move |window, cx| close(window, cx));
                }
            });
        },
    )
    .absolute()
    // Over the border of the card too.
    .inset(-tokens::LINE)
}

/// More about something while the pointer rests on it. Say nothing here that is not said elsewhere: the keyboard does
/// not reach it. It scrolls when it is higher than the window.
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
        .content(move |_, window, cx| {
            div()
                .id("area")
                .max_h(window.viewport_size().height - (MARGIN + tokens::SPACE_12) * 2.)
                .overflow_y_scroll()
                .child(content(window, cx))
        })
}
