// News: a banner in the page, and toasts over it.
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::hooks::hooks;
use crate::kit::{self, icon};
use crate::theme::Theme;
use crate::tokens;
use crate::tone::Tone;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;
type Close = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Something the user must know about this page, in the page itself and over its full width.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Banner::new("offline", Tone::Warn, "You are offline")
///     .text("Changes are saved on this device.")
///     .button(Button::new("retry", "Try again"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Banner {
    id: ElementId,
    tone: Tone,
    title: SharedString,
    text: Option<SharedString>,
    buttons: Vec<Button>,
    close: Option<Close>,
}

impl fmt::Debug for Banner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Banner")
            .field("id", &self.id)
            .field("tone", &self.tone)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Banner {
    /// A banner with one line of text.
    pub fn new(id: impl Into<ElementId>, tone: Tone, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            tone,
            title: title.into(),
            text: None,
            buttons: vec![],
            close: None,
        }
    }

    /// More under that line, such as what to do.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// A button at its end.
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }

    /// Adds a close button.
    pub fn on_close(mut self, close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let color = self.tone.color(&c);
        let role = if self.tone == Tone::Err {
            Role::Alert
        } else {
            Role::Status
        };
        let close = self.close.map(|close| {
            IconButton::new("close", hooks().strings.close, "close").on_click(move |event, w, cx| close(event, w, cx))
        });
        div()
            .id(self.id)
            .role(role)
            .aria_label(self.title.clone())
            .when_some(self.text.clone(), |d, t| d.aria_description(t))
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .w_full()
            .min_h(tokens::ROW_H)
            .pl(kit::ROW_PAD)
            .pr(tokens::SPACE_6)
            .py(tokens::SPACE_6)
            .rounded(tokens::R_CARD)
            .bg(color.opacity(tokens::TINT))
            .text_size(tokens::TEXT_SMALL)
            .child(icon(self.tone.icon(), tokens::ICON, color))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_color(c.fg_strong).child(self.title))
                    .children(self.text.map(|t| div().text_color(c.fg).child(t))),
            )
            .children(self.buttons)
            .children(close)
    }
}

/// One line of news for [`Toasts`](crate::Toasts).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(toasts: &Entity<Toasts>, cx: &mut App) {
/// toasts.update(cx, |t, cx| {
///     t.push(Toast::new("Note deleted").action("Undo", |_, _| println!("back again")), cx);
/// });
/// # }
/// ```
#[derive(Clone)]
#[must_use]
pub struct Toast {
    text: SharedString,
    tone: Tone,
    action: Option<(SharedString, Act)>,
    stays: bool,
}

impl fmt::Debug for Toast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toast")
            .field("text", &self.text)
            .field("tone", &self.tone)
            .field("stays", &self.stays)
            .finish_non_exhaustive()
    }
}

impl Toast {
    /// What happened, such as "Copied".
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Neutral,
            action: None,
            stays: false,
        }
    }

    /// Whether it worked. An error stays until the user closes it.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A button such as Undo, which closes the toast too.
    pub fn action(mut self, label: impl Into<SharedString>, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(act)));
        self
    }

    /// Stays until the user closes it.
    pub fn stays(mut self) -> Self {
        self.stays = true;
        self
    }
}

// How long a toast stands, and how many at once.
const STAY: Duration = Duration::from_secs(5);
const MOST: usize = 3;

struct Held {
    key: usize,
    toast: Toast,
    // Its time is over, and it goes when the pointer and the focus have left.
    due: bool,
    // The focus of its action and of its cross.
    action: FocusHandle,
    cross: FocusHandle,
    watch: Vec<Subscription>,
}

impl Held {
    fn stays(&self) -> bool {
        self.toast.stays || self.toast.tone == Tone::Err
    }

    fn is_focused(&self, window: &Window) -> bool {
        self.action.is_focused(window) || self.cross.is_focused(window)
    }
}

/// The toasts of a window. Make one with `cx.new(|_| Toasts::default())`, draw it as the last child of the window's
/// root, and `push` news to it from anywhere.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() {
/// struct Page {
///     toasts: Entity<Toasts>,
/// }
///
/// impl Render for Page {
///     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
///         div().size_full().child("The page").child(self.toasts.clone())
///     }
/// }
///
/// let page = |cx: &mut Context<Page>| Page { toasts: cx.new(|_| Toasts::default()) };
/// # }
/// ```
#[derive(Default)]
pub struct Toasts {
    held: Vec<Held>,
    next: usize,
    hovered: bool,
    // The toast that has the focus.
    focused: Option<usize>,
}

impl fmt::Debug for Toasts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.held.iter().map(|h| &h.toast)).finish()
    }
}

impl Toasts {
    /// Shows a toast for five seconds, or longer while the pointer or the focus is on one. When there are more than three,
    /// the oldest that goes by itself makes room. One that stays goes only for another that stays.
    pub fn push(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let key = self.next;
        self.next += 1;
        let held = Held {
            key,
            toast,
            due: false,
            action: cx.focus_handle(),
            cross: cx.focus_handle(),
            watch: vec![],
        };
        let stays = held.stays();
        if self.held.len() >= MOST {
            let goes = self.held.iter().position(|h| !h.stays());
            // Beside three that stay, a new one that goes by itself is one more for its five seconds.
            if let Some(ix) = goes.or(stays.then_some(0)) {
                self.close(self.held[ix].key, cx);
            }
        }
        self.held.push(held);
        if !stays {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(STAY).await;
                // The window may be gone.
                let _ = this.update(cx, |this, cx| this.over(key, cx));
            })
            .detach();
        }
        cx.notify();
    }

    /// Takes all toasts away.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.held.clear();
        self.hovered = false;
        self.focused = None;
        cx.notify();
    }

    fn over(&mut self, key: usize, cx: &mut Context<Self>) {
        if let Some(held) = self.held.iter_mut().find(|h| h.key == key) {
            held.due = true;
            self.let_go(cx);
        }
    }

    fn close(&mut self, key: usize, cx: &mut Context<Self>) {
        self.held.retain(|h| h.key != key);
        // Nothing tells that the pointer left when the last one goes from under it.
        self.hovered &= !self.held.is_empty();
        self.focused = self.focused.filter(|focused| *focused != key);
        self.let_go(cx);
    }

    fn hover(&mut self, on: bool, cx: &mut Context<Self>) {
        self.hovered = on;
        self.let_go(cx);
    }

    fn follow_focus(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.focused = self.held.iter().find(|h| h.is_focused(window)).map(|h| h.key);
        self.let_go(cx);
    }

    // Those whose time is over go, unless the user is at one of them.
    fn let_go(&mut self, cx: &mut Context<Self>) {
        if !self.hovered && self.focused.is_none() {
            self.held.retain(|h| !h.due);
        }
        cx.notify();
    }
}

impl Render for Toasts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        for held in self.held.iter_mut().filter(|h| h.watch.is_empty()) {
            for handle in [&held.action, &held.cross] {
                held.watch.extend([
                    cx.on_focus_in(handle, window, |this, window, cx| this.follow_focus(window, cx)),
                    cx.on_focus_out(handle, window, |this, _, window, cx| this.follow_focus(window, cx)),
                ]);
            }
        }
        let cards = self.held.iter().map(|held| {
            let (key, toast) = (held.key, &held.toast);
            let action = toast.action.clone().map(|(label, act)| {
                let toasts = cx.weak_entity();
                // Not a listener: the action may push a toast, which needs the toasts free.
                Button::new("action", label)
                    .focus(&held.action)
                    .on_click(move |_, window, cx| {
                        let _ = toasts.update(cx, |this, cx| this.close(key, cx));
                        act(window, cx);
                    })
            });
            kit::note_card(&c)
                .id(("toast", key))
                .child(icon(toast.tone.icon(), tokens::ICON, toast.tone.color(&c)))
                .child(
                    div()
                        .min_w_0()
                        .text_color(c.fg)
                        .child(LiveRegion::new("text", toast.text.clone())),
                )
                .children(action)
                .child(
                    IconButton::new("close", hooks().strings.close, "close")
                        .focus(&held.cross)
                        .on_click(cx.listener(move |this, _, _, cx| this.close(key, cx))),
                )
        });
        div()
            .absolute()
            .bottom(tokens::SPACE_16)
            .left_0()
            .right_0()
            .px(tokens::SPACE_16)
            .flex()
            .justify_center()
            .when(!self.held.is_empty(), |d| {
                d.child(
                    div()
                        .id("toasts")
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(tokens::SPACE_8)
                        .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(*on, cx)))
                        .children(cards),
                )
            })
    }
}
