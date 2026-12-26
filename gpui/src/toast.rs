// News: a banner in the page, and toasts over it and over what is open.
use std::cell::Cell;
use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::TOP_PRIORITY;
use gpui_kit::component::ElementExt;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::dialog::scroll_on_keys;
use crate::hooks::hooks;
use crate::kit::{self, icon};
use crate::layer;
use crate::mark::{keycap, signs};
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
    // When that was in a dialog, what had it before the dialog follows, and so on.
    to: Vec<WeakFocusHandle>,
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
        let given = own.is_some() && self.to.first() == here.as_ref();
        if !gone {
            let way = layer::way_back(None, window, cx);
            self.to = way.iter().map(FocusHandle::downgrade).collect();
        }
        gone || given
    }

    fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.own.is_some() && self.own == window.focused(cx).map(|now| now.downgrade())
    }

    // False when the old place is not drawn.
    fn give(&self, window: &mut Window, cx: &mut App) -> bool {
        let mut to = self.to.iter().filter_map(WeakFocusHandle::upgrade);
        let to = to.find(|to| to.is_rendered(window));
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

// A sign, the words beside it, their buttons and a cross at the upper right.
fn parts(
    sign: impl IntoElement,
    words: Div,
    least: Pixels,
    buttons: Vec<Button>,
    cross: Option<IconButton>,
) -> Vec<Div> {
    let seen = Rc::new(Cell::new(Bounds::default()));
    let told = seen.clone();
    let beside = tokens::ICON + tokens::SPACE_8;
    let sign = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(-beside)
        .flex()
        .items_center()
        .child(sign);
    let words = div()
        .relative()
        .flex()
        .items_center()
        .min_h(tokens::H_CONTROL)
        .child(sign)
        .child(words)
        .on_prepaint(move |b, _, _| told.set(b));
    let row = kit::with_buttons(words, least, buttons).flex_grow_1().ml(beside);
    let cross = cross.map(|cross| {
        let place = canvas(
            move |b, window, cx| {
                let words = seen.get();
                // In one line with the words, unless the buttons are below them.
                let below = (b.center().y - words.center().y).abs() > tokens::LINE;
                let top = if below { words.top() } else { b.top() };
                let mut cross = cross.into_any_element();
                let room = b.size.map(AvailableSpace::Definite);
                cross.prepaint_as_root(point(b.left(), top), room, window, cx);
                cross
            },
            |_, mut cross, window, cx| cross.paint(window, cx),
        );
        div().flex_none().child(place.size(tokens::H_CONTROL))
    });
    [row].into_iter().chain(cross).collect()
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

    /// A button at its end, or below the text in a narrow place.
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
        let sign = icon(self.tone.icon(), tokens::ICON, color);
        let words = div()
            .debug_selector(|| "banner-words".into())
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(title.text_color(c.fg_strong))
            .children(self.text.map(|t| LiveRegion::new("text", t).text_color(c.fg)));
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
            .children(parts(sign, words, kit::WORDS_W, buttons, close))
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
    /// What happened, such as "Copied". A long text scrolls, also with the arrow keys from the buttons of the toast.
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
// What it has at least when its time goes on, so that a hand that slipped off can come back.
const LEAST: Duration = Duration::from_secs(2);
const MOST: usize = 3;

struct Held {
    key: usize,
    toast: Toast,
    // What was left of its time at `since`, or is left while that stands still. At zero it goes, or if it stays, gives its
    // place to one that waits.
    left: Duration,
    since: Option<Instant>,
    // Whether the last input before its first draw came from the keys. It then has a place for the hint, which stays when the
    // pointer moves, so that its buttons don't move away from it.
    by_key: Option<bool>,
    // The focus of its action and of its cross.
    action: FocusHandle,
    cross: FocusHandle,
    scroll: ScrollHandle,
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

/// The toasts of a window, over its dialogs and menus too. Make one with `cx.new(|_| Toasts::default())`, draw it as the
/// last child of the window's root, and `push` news to it from anywhere. F8 moves the focus to the newest toast, also out of
/// a dialog, and back. A screen reader finds them as "Notifications (F8)", and the newest shows F8 when it comes after a key
/// press. Both leave the key out once the app binds F8 to something else.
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
    known: bool,
    held: Vec<Held>,
    // Came while the user was at one of `held`, or behind others that wait.
    waiting: VecDeque<Held>,
    next: usize,
    // As gpui last told it. It says nothing when the last one goes and another takes its place before the next draw.
    hovered: bool,
    // The window was the active one and is not now. One that never was, such as a panel, may never be, so time goes on there.
    away: bool,
    // Until the next one has had its time.
    timer: Option<Task<()>>,
    // The toast that has the focus.
    focused: Option<usize>,
    back: Back,
    foot: Pixels,
}

impl fmt::Debug for Toasts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.held.iter().map(|h| &h.toast)).finish()
    }
}

impl Toasts {
    /// Shows a toast for five seconds, or ten when it has an action. While the pointer or the focus is on one, all stay
    /// where they are, and a new one is read out but shows only after that, for its full time. The time stops meanwhile,
    /// and while the user is in another window, and goes on after that for at least two seconds. When there are more than
    /// three, the oldest that goes by itself makes room. One that stays goes only for another that stays. When one goes
    /// while the focus is on it, the focus goes back to where it was.
    pub fn push(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let key = self.next;
        self.next += 1;
        let time = if toast.action.is_some() { STAY_WITH_ACTION } else { STAY };
        let held = Held {
            key,
            toast,
            left: time,
            since: None,
            by_key: None,
            action: cx.focus_handle(),
            cross: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            watch: vec![],
        };
        if self.is_in_use() || !self.waiting.is_empty() {
            self.waiting.push_back(held);
            cx.notify();
            return;
        }
        if self.held.len() >= MOST {
            let goes = self.held.iter().position(|h| !h.stays());
            // Beside three that stay, a new one that goes by itself is one more for its time.
            if let Some(ix) = goes.or(held.stays().then_some(0)) {
                self.close(self.held[ix].key, cx);
            }
        }
        self.held.push(held);
        self.let_go(cx);
    }

    /// Keeps them this far from the foot of the page, over a bar or a field that stands there.
    pub fn above(&mut self, foot: Pixels, cx: &mut Context<Self>) {
        self.foot = foot;
        cx.notify();
    }

    /// Takes all toasts away.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.held.clear();
        self.waiting.clear();
        self.focused = None;
        self.timer = None;
        cx.notify();
    }

    // Counts the time since the last call, and stops it or lets it go on as things are now. Under the pointer and the focus
    // it goes on for one that stays: it only tells when another may have the place.
    fn keep_time(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let (away, in_use) = (self.away, self.is_in_use());
        for held in &mut self.held {
            let runs = !away && (held.stays() || !in_use);
            if let Some(since) = held.since.take() {
                held.left = held.left.saturating_sub(now.saturating_duration_since(since));
            } else if runs && !held.stays() {
                held.left = held.left.max(LEAST);
            }
            held.since = runs.then_some(now);
        }
        let running = self.held.iter().filter(|h| h.since.is_some() && !h.left.is_zero());
        self.timer = running.map(|h| h.left).min().map(|left| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(left).await;
                // The window may be gone.
                let _ = this.update(cx, Self::let_go);
            })
        });
    }

    // Those that wait come as there is room, and none takes the place of one that has not had its time.
    fn show_waiting(&mut self) {
        while let Some(next) = self.waiting.front() {
            if self.held.len() >= MOST {
                if self.held.iter().any(|h| !h.stays()) {
                    return;
                }
                if next.stays() {
                    if !self.held[0].left.is_zero() {
                        return;
                    }
                    self.held.remove(0);
                }
            }
            if let Some(next) = self.waiting.pop_front() {
                self.held.push(next);
            }
        }
    }

    // Whether the pointer or the focus is on one that has been drawn.
    fn is_in_use(&self) -> bool {
        self.focused.is_some() || self.hovered && self.held.iter().any(|h| h.by_key.is_some())
    }

    // The buttons, in the order of Tab.
    fn stops(&self) -> Vec<FocusHandle> {
        let mut stops = vec![];
        for held in &self.held {
            stops.extend(held.toast.action.is_some().then(|| held.action.clone()));
            stops.push(held.cross.clone());
        }
        stops
    }

    fn has_focus(&self, window: &Window) -> bool {
        self.held.iter().any(|h| h.is_focused(window))
    }

    fn close(&mut self, key: usize, cx: &mut Context<Self>) {
        self.held.retain(|h| h.key != key);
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

    // Those whose time is over go and those that wait come, unless the user is at one of them.
    fn let_go(&mut self, cx: &mut Context<Self>) {
        self.keep_time(cx);
        if !self.is_in_use() {
            self.held
                .retain(|h| h.stays() || h.since.is_none() || !h.left.is_zero());
            self.show_waiting();
            self.keep_time(cx);
        }
        cx.notify();
    }
}

impl Render for Toasts {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        if !self.known && cx.has_global::<All>() {
            self.known = true;
            let this = cx.weak_entity();
            let all = &mut cx.global_mut::<All>().0;
            all.retain(|t| t.upgrade().is_some());
            all.push(this);
            let mut was_active = window.is_window_active();
            cx.observe_window_activation(window, move |this, window, cx| {
                let active = window.is_window_active();
                was_active |= active;
                this.away = was_active && !active;
                this.let_go(cx);
            })
            .detach();
        }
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
        // Nothing tells that the pointer left when the last one goes from under it.
        self.hovered &= !self.held.is_empty();
        let by_key = window.last_input_was_keyboard();
        let mut is_new = false;
        for held in self.held.iter_mut().filter(|h| h.by_key.is_none()) {
            held.by_key = Some(by_key);
            is_new = true;
        }
        // The pointer may be on it already.
        if is_new {
            self.keep_time(cx);
        }
        let key = (!is_taken(cx)).then(|| signs(KEY));
        let name = hooks().strings.toasts;
        let name = key
            .as_ref()
            .map_or_else(|| name.into(), |key| format!("{name} ({key})"));
        let newest = self.held.last().map(|h| h.key);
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
        // All of them fit in the window, and one alone takes at most half of it.
        let share = self.held.len().max(2);
        let room =
            window.viewport_size().height - self.foot - tokens::SPACE_16 * 2. - tokens::SPACE_8 * (share - 1) as f32;
        let most = (room / share as f32 - (tokens::SPACE_4 + tokens::LINE) * 2.).max(tokens::H_CONTROL);
        let cards = self.held.iter().map(|held| {
            let hint = key
                .clone()
                .filter(|_| newest == Some(held.key) && held.by_key == Some(true));
            let (key, toast) = (held.key, &held.toast);
            let action = toast.action.clone().map(|(label, act)| {
                Button::new("action", label)
                    .focus(&held.action)
                    .on_click(close(key, Some(act)))
            });
            let action = Vec::from_iter(action);
            // The button may go below the text, unless that leaves too little of it in a low window.
            let under = most - tokens::SPACE_8 - tokens::H_CONTROL;
            let (most, least) = if action.is_empty() || under < tokens::ROW_H {
                (most, Pixels::ZERO)
            } else {
                let hint = hint.as_ref().map_or(Pixels::ZERO, |hint| hint_width(hint, window));
                (under, kit::least_width(&toast.text, window) + hint)
            };
            let sign = icon(toast.tone.icon(), tokens::ICON, toast.tone.color(&c));
            let words = div()
                .id("words")
                .max_h(most)
                .overflow_y_scroll()
                .track_scroll(&held.scroll)
                .text_color(c.fg)
                .child(
                    div()
                        .debug_selector(move || format!("toast-text-{key}"))
                        .child(LiveRegion::new("text", toast.text.clone())),
                );
            // A plain string, which a screen reader does not get: the name of the place says it.
            let hint = hint.map(|hint| {
                keycap(&c)
                    .debug_selector(|| "toast-key".into())
                    .when(!by_key, Styled::invisible)
                    .child(hint)
            });
            let words = div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .min_w_0()
                .child(words.min_w_0())
                .children(hint);
            let cross = IconButton::new("close", hooks().strings.close, "close")
                .focus(&held.cross)
                .on_click(close(key, None));
            // The keys scroll it from its buttons.
            scroll_on_keys(kit::note_card(&c), &held.scroll, |_| true)
                .id(("toast", key))
                .debug_selector(move || format!("toast-{key}"))
                .max_w_full()
                .children(parts(sign, words, least, action, Some(cross)))
        });
        // Read out at once. The ids are those of its card, so that it is not read out again when that shows.
        let waiting = self.waiting.iter().map(|held| {
            let text = LiveRegion::new("text", held.toast.text.clone());
            div()
                .id(("toast", held.key))
                .absolute()
                .size_0()
                .overflow_hidden()
                .child(div().id("words").child(text))
        });
        // Over the cards and the gaps, since a card hides the pointer from what is behind it. Presses go through.
        let over = div()
            .id("over")
            .absolute()
            .inset_0()
            .on_hover(cx.listener(|this, on: &bool, _, cx| this.hover(*on, cx)));
        let stack = div()
            .absolute()
            .bottom(self.foot + tokens::SPACE_16)
            .left_0()
            .right_0()
            .px(tokens::SPACE_16)
            .flex()
            .justify_center()
            .when(!self.held.is_empty(), |d| {
                d.child(
                    div()
                        .id("toasts")
                        .role(Role::Region)
                        .aria_label(name)
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .max_w(kit::NOTE_W)
                        .items_center()
                        .gap(tokens::SPACE_8)
                        .relative()
                        .children(cards)
                        .children(waiting)
                        .child(over),
                )
            });
        (0..ROUNDS).fold(stack.into_any_element(), |el, _| Over(Some(el)).into_any_element())
    }
}

// Under tooltips, which its own buttons have too, and over all else.
const LAYER: usize = TOP_PRIORITY;
// GPUI finds what is under the pointer by the order of these rounds: a dialog is in the first, a popover in it in the second,
// a menu in that one in the third and its submenu in the fourth. In the last round the priority counts.
const ROUNDS: usize = 4;

// gpui's `deferred`, but what cuts off the place it stands in, such as a scroll area, cuts it off too.
struct Over(Option<AnyElement>);

impl Element for Over {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let id = self.0.as_mut().map(|el| el.request_layout(window, cx));
        (
            id.unwrap_or_else(|| window.request_layout(Style::default(), [], cx)),
            (),
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(el) = self.0.take() {
            window.defer_draw(el, window.element_offset(), LAYER, Some(window.content_mask()));
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

#[derive(Default)]
struct All(Vec<WeakEntity<Toasts>>);

impl Global for All {}

// Those that show a toast in this window.
fn shown(window: &Window, cx: &App) -> Vec<Entity<Toasts>> {
    let all = cx.global::<All>().0.iter().filter_map(WeakEntity::upgrade);
    all.filter(|t| t.read(cx).held.iter().any(|h| h.cross.is_rendered(window)))
        .collect()
}

pub(crate) fn init(cx: &mut App) {
    cx.set_global(All::default());
    cx.intercept_keystrokes(stay).detach();
    cx.observe_keystrokes(go).detach();
}

const KEY: &str = "f8";

// Whether the app has F8 for something else, wherever the focus is. The keys of the focus are not known before the first draw.
fn is_taken(cx: &App) -> bool {
    let key = Keystroke::parse(KEY).expect("a key");
    !cx.all_bindings_for_input(&[key]).is_empty()
}

// What the hint takes from the words beside it.
fn hint_width(hint: &SharedString, window: &Window) -> Pixels {
    let text = kit::line_width(hint.clone(), tokens::TEXT_META, window).ceil();
    (text + tokens::SPACE_4 * 2. + tokens::SPACE_2).max(tokens::H_PILL) + tokens::SPACE_8
}

// F8 goes to the newest toast and back, unless the app has it for something else.
fn go(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    if event.keystroke.key != KEY || event.keystroke.modifiers.modified() || event.action.is_some() {
        return;
    }
    let shown = shown(window, cx);
    if let Some(toasts) = shown.iter().find(|t| t.read(cx).has_focus(window)) {
        toasts.update(cx, |t, cx| {
            if !t.back.give(window, cx) {
                window.blur(cx);
            }
        });
    } else if let Some(held) = shown.last().and_then(|t| t.read(cx).held.last()) {
        let first = held.toast.action.as_ref().map_or(&held.cross, |_| &held.action);
        first.clone().focus(window, cx);
    }
}

// Tab goes round the toasts while a dialog is open, and not to the page under it.
fn stay(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    let held = event.keystroke.modifiers;
    if event.keystroke.key != "tab" || held.control || held.alt || held.platform || !layer::any_open(window, cx) {
        return;
    }
    let shown = shown(window, cx);
    let Some(toasts) = shown.iter().find(|t| t.read(cx).has_focus(window)) else {
        return;
    };
    let stops = toasts.read(cx).stops();
    let Some(at) = stops.iter().position(|s| s.is_focused(window)) else {
        return;
    };
    let by = if held.shift { stops.len() - 1 } else { 1 };
    let to = stops[(at + by) % stops.len()].clone();
    to.focus(window, cx);
    cx.stop_propagation();
}
