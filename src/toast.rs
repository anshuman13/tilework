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

// Where the focus was before it came to a banner or a toast.
#[derive(Default)]
struct Back {
    // What has the focus in the banner or toast.
    own: Option<WeakFocusHandle>,
    to: Option<WeakFocusHandle>,
}

impl Back {
    // Looks where the focus is, at each draw. True when it was in here and may have no place after this draw.
    fn follow(&mut self, is_own: impl Fn(&FocusHandle) -> bool, window: &Window, cx: &App) -> bool {
        let own = self.own.take();
        let Some(now) = window.focused(cx) else { return false };
        let here = Some(now.downgrade());
        if is_own(&now) {
            self.own = here;
            return false;
        }
        let gone = own == here;
        let given = own.is_some() && self.to == here;
        if !gone {
            self.to = here;
        }
        gone || given
    }

    fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.own.is_some() && self.own == window.focused(cx).map(|now| now.downgrade())
    }

    // False when the old place is not drawn.
    fn give(&self, window: &mut Window, cx: &mut App) -> bool {
        let to = self.to.as_ref().and_then(WeakFocusHandle::upgrade);
        let to = to.filter(|to| to.is_rendered(window));
        if let Some(to) = &to {
            to.focus(window, cx);
        }
        to.is_some()
    }
}

struct BannerFocus {
    back: Back,
    cross: FocusHandle,
    buttons: Vec<(ElementId, FocusHandle)>,
}

impl BannerFocus {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.on_release_in(window, |this, window, cx| {
            // Not when closing it put the focus somewhere else.
            if this.back.has_focus(window, cx) {
                this.back.give(window, cx);
            }
        })
        .detach();
        Self {
            back: Back::default(),
            cross: cx.focus_handle(),
            buttons: vec![],
        }
    }

    fn follow(&mut self, buttons: Vec<Button>, window: &Window, cx: &mut Context<Self>) -> Vec<Button> {
        self.buttons.retain(|(id, _)| buttons.iter().any(|b| b.id == *id));
        let buttons = buttons
            .into_iter()
            .map(|button| {
                let known = self.buttons.iter().position(|(id, _)| *id == button.id);
                let at = known.unwrap_or_else(|| {
                    self.buttons.push((button.id.clone(), cx.focus_handle()));
                    self.buttons.len() - 1
                });
                button.focus(&self.buttons[at].1)
            })
            .collect();
        let (cross, own) = (&self.cross, &self.buttons);
        self.back
            .follow(|now| now == cross || own.iter().any(|(_, b)| b == now), window, cx);
        buttons
    }
}

/// Something the user must know about this page, in the page itself and over its full width. When it goes while the focus
/// is on it, the focus goes back to where it was.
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let focus = ElementId::from((self.id.clone(), "focus"));
        let focus = window.use_keyed_state(focus, cx, BannerFocus::new);
        let (buttons, cross) = focus.update(cx, |f, cx| (f.follow(self.buttons, window, cx), f.cross.clone()));
        let color = self.tone.color(&c);
        // A role alone is not read out when it comes.
        let title = LiveRegion::new("title", self.title);
        let title = if self.tone == Tone::Err {
            title.assertive()
        } else {
            title
        };
        let close = self.close.map(|close| {
            IconButton::new("close", hooks().strings.close, "close")
                .focus(&cross)
                .on_click(move |event, w, cx| close(event, w, cx))
        });
        div()
            .id(self.id)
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
                    .child(title.text_color(c.fg_strong))
                    .children(self.text.map(|t| LiveRegion::new("text", t).text_color(c.fg))),
            )
            .children(buttons)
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

// How long a toast stands, longer with an action to reach, and how many at once.
const STAY: Duration = Duration::from_secs(5);
const STAY_WITH_ACTION: Duration = Duration::from_secs(10);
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
    back: Back,
}

impl fmt::Debug for Toasts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.held.iter().map(|h| &h.toast)).finish()
    }
}

impl Toasts {
    /// Shows a toast for five seconds, or ten when it has an action, and longer while the pointer or the focus is on one.
    /// When there are more than three, the oldest that goes by itself makes room. One that stays goes only for another
    /// that stays. When one goes while the focus is on it, the focus goes back to where it was.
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
        let time = if held.toast.action.is_some() {
            STAY_WITH_ACTION
        } else {
            STAY
        };
        if self.held.len() >= MOST {
            let goes = self.held.iter().position(|h| !h.stays());
            // Beside three that stay, a new one that goes by itself is one more for its time.
            if let Some(ix) = goes.or(stays.then_some(0)) {
                self.close(self.held[ix].key, cx);
            }
        }
        self.held.push(held);
        if !stays {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(time).await;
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

    // After the draw without the toast that had the focus, unless the focus has a place by now.
    fn give_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let placed = window.focused(cx).is_some_and(|now| now.is_rendered(window));
        if !placed
            && !self.back.give(window, cx)
            && let Some(left) = self.held.last()
        {
            left.cross.focus(window, cx);
        }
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
        let held = &self.held;
        if self.back.follow(
            |now| held.iter().any(|h| h.action == *now || h.cross == *now),
            window,
            cx,
        ) {
            cx.defer_in(window, Self::give_back);
        }
        let toasts = cx.weak_entity();
        // Not a listener: the action may push a toast, which needs the toasts free.
        let close = |key: usize, act: Option<Act>| {
            let toasts = toasts.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let _ = toasts.update(cx, |this, cx| this.close(key, cx));
                if let Some(act) = &act {
                    act(window, cx);
                }
                // Before the next draw, so that a dialog the action opens gives the focus back to the same place.
                let _ = toasts.update(cx, |this, cx| {
                    if this.back.has_focus(window, cx) {
                        this.back.give(window, cx);
                    }
                });
            }
        };
        let cards = self.held.iter().map(|held| {
            let (key, toast) = (held.key, &held.toast);
            let action = toast.action.clone().map(|(label, act)| {
                Button::new("action", label)
                    .focus(&held.action)
                    .on_click(close(key, Some(act)))
            });
            kit::note_card(&c)
                .id(("toast", key))
                .max_w_full()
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
                        .on_click(close(key, None)),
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
                        .min_w_0()
                        .max_w(kit::NOTE_W)
                        .items_center()
                        .gap(tokens::SPACE_8)
                        .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(*on, cx)))
                        .children(cards),
                )
            })
    }
}
