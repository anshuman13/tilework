// A menu with a search field, for more entries than one can take in at a glance.
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::actions::{Cancel, Confirm, SelectDown, SelectUp};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::component::{ElementExt, Icon, IconName, Selectable, ThemeStyled};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::in_view::into_view;
use crate::kit::{self, icon, tell};
use crate::mark::kbd;
use crate::menu::Entry;
use crate::overlay::popover;
use crate::said::said;
use crate::shape::{Rules, SearchMenuShape};
use crate::theme::Theme;
use crate::tokens;

actions!(
    tilework,
    [
        /// → in a menu with others at its side: opens the one of the marked entry.
        OpenSide,
        /// ← in the menu at the side: goes back.
        LeaveSide
    ]
);

// How long the pointer can cross other entries on its way to the side.
const ON_THE_WAY: Duration = Duration::from_millis(120);
// Over the popover, which gpui-kit draws at 100.
const LAYER: usize = 101;

pub(crate) fn init(cx: &mut App) {
    // After those of the field, which gets the key when these pass it on.
    cx.bind_keys([
        KeyBinding::new("right", OpenSide, Some("SearchMenu > Input")),
        KeyBinding::new("left", LeaveSide, Some("SearchMenu > Input")),
    ]);
}

/// A menu with a search field over its entries, which opens at a [`Button`](crate::Button), a [`Prop`](crate::Prop) or an
/// [`IconButton`](crate::IconButton). Typing narrows the entries, the arrow keys move over them and Enter picks one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::Entry;
/// # fn example() -> impl IntoElement {
/// let trips = ["Lofoten", "Copenhagen"].map(|trip| Entry::new(trip, "hexagon", move |_, _| println!("{trip}")));
/// SearchMenu::new("trip", Button::new("open", "Trip"), trips.into()).placeholder("Find a trip")
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct SearchMenu {
    id: ElementId,
    trigger: Box<dyn FnOnce(Opens) -> AnyElement>,
    anchor: Anchor,
    open: Option<bool>,
    change: Option<Change>,
    model: Model,
}

type Body = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type Change = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Parts = Vec<(Option<SharedString>, Vec<Entry>)>;

// What the popover at the trigger needs.
struct Opens {
    id: ElementId,
    open: bool,
    anchor: Anchor,
    width: Pixels,
    shape: SearchMenuShape,
    body: Body,
    change: Change,
}

// What the app says of the menu, anew in each frame.
#[derive(Clone)]
struct Model {
    entries: Vec<Entry>,
    hint: Option<SharedString>,
    keys: Option<&'static str>,
    several: bool,
    nested: bool,
    search: bool,
}

impl fmt::Debug for SearchMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SearchMenu")
            .field("id", &self.id)
            .field("entries", &self.model.entries)
            .field("several", &self.model.several)
            .field("nested", &self.model.nested)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

impl SearchMenu {
    /// A menu at `trigger`. An entry that has others within it shows them under its name, or at its side with
    /// [`nested`](Self::nested).
    pub fn new(
        id: impl Into<ElementId>,
        trigger: impl Selectable + IntoElement + 'static,
        entries: Vec<Entry>,
    ) -> Self {
        Self {
            id: id.into(),
            trigger: Box::new(move |opens| {
                let Opens {
                    id,
                    open,
                    anchor,
                    width,
                    shape,
                    body,
                    change,
                } = opens;
                popover(id, trigger, move |window, cx| body(window, cx))
                    .anchor(anchor)
                    .open(open)
                    .on_open_change(move |open, window, cx| change(open, window, cx))
                    .p(shape.edge)
                    .w(width)
                    .rounded(shape.radius)
                    .into_any_element()
            }),
            anchor: Anchor::TopLeft,
            open: None,
            change: None,
            model: Model {
                entries,
                hint: None,
                keys: None,
                several: false,
                nested: false,
                search: true,
            },
        }
    }

    /// What the field says before anything is typed, such as "Find a project".
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.model.hint = Some(text.into());
        self
    }

    /// The keys that open it, such as "f", as [`kbd`](crate::kbd) takes them. They show at the right of the field; bind
    /// them in the app, with [`open`](Self::open).
    pub fn keys(mut self, keys: &'static str) -> Self {
        self.model.keys = Some(keys);
        self
    }

    /// Several can be on together: each entry has a check box, and the menu stays open after a pick.
    pub fn several(mut self) -> Self {
        self.model.several = true;
        self
    }

    /// An entry made with [`Entry::within`] opens its entries in a second menu at its side, when the pointer is on it, with
    /// → or with Enter. That one has a search field of its own, and check boxes that keep it open. ← or Escape goes back.
    pub fn nested(mut self) -> Self {
        self.model.nested = true;
        self
    }

    /// The corner of the menu that stands at the button. At first it is the top left, so the menu opens under the button.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Opens and closes it from the app, such as with a key. Keep the value up to date with `on_open_change`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Runs when the user opens or closes it, also by picking an entry, with whether it is open now.
    pub fn on_open_change(mut self, change: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }

    // Without the field, for a handful of entries.
    pub(crate) fn short(mut self) -> Self {
        self.model.search = false;
        self
    }
}

// The entries by part, with those inside others under the name of the one they are in, or as they are when `nested`.
fn parts(entries: &[Entry], nested: bool) -> Parts {
    let mut parts: Parts = vec![];
    // After entries of another one, the rest is a part of its own.
    let mut fresh = true;
    for entry in entries {
        if let Some(within) = entry.within.as_ref().filter(|_| !nested) {
            parts.push((Some(entry.label.clone()), within.to_vec()));
            fresh = true;
            continue;
        }
        match parts.last_mut() {
            Some((_, part)) if !fresh && !entry.apart => part.push(entry.clone()),
            _ => parts.push((entry.group.clone(), vec![entry.clone()])),
        }
        fresh = false;
    }
    parts
}

fn entry(parts: &Parts, i: usize) -> Option<&Entry> {
    parts.iter().flat_map(|(_, part)| part).nth(i)
}

// One of the two menus: what is typed in it and which entry is marked. An entry is known by its place among all.
struct Level {
    words: Entity<InputState>,
    // Has the keys when there is no field.
    focus: FocusHandle,
    hint: SharedString,
    typed: SharedString,
    mark: usize,
    // The marked entry goes into view when it is drawn, after a key and not after the pointer.
    due: bool,
    scroll: ScrollHandle,
    _typing: Subscription,
}

impl Level {
    fn new(window: &mut Window, cx: &mut Context<Menu>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx));
        let typing = cx.observe(&words, |_, _, cx| cx.notify());
        Self {
            words,
            focus: cx.focus_handle(),
            hint: SharedString::default(),
            typed: SharedString::default(),
            mark: 0,
            due: false,
            scroll: ScrollHandle::new(),
            _typing: typing,
        }
    }

    // What the field says while it is empty.
    fn hint(&mut self, hint: SharedString, window: &mut Window, cx: &mut App) {
        if self.hint != hint {
            self.hint = hint.clone();
            self.words
                .update(cx, |words, cx| words.set_placeholder(hint, window, cx));
        }
    }

    fn fits(&self, entry: &Entry, cx: &App) -> bool {
        let words = self.words.read(cx).value().trim().to_lowercase();
        words.is_empty() || entry.label.to_lowercase().contains(&words)
    }

    // The places of the entries that fit and can be picked.
    fn picks(&self, parts: &Parts, cx: &App) -> Vec<usize> {
        let all = parts.iter().flat_map(|(_, part)| part).enumerate();
        all.filter(|(_, entry)| !entry.off && self.fits(entry, cx))
            .map(|(i, _)| i)
            .collect()
    }

    // Marks the first entry after other letters, or when the marked one is gone.
    fn settle(&mut self, parts: &Parts, cx: &App) {
        let typed = self.words.read(cx).value();
        let picks = self.picks(parts, cx);
        let other = typed != self.typed;
        if other || !picks.contains(&self.mark) {
            self.mark = picks.first().copied().unwrap_or_default();
            self.due |= other;
            self.typed = typed;
        }
    }

    fn step(&mut self, down: bool, parts: &Parts, cx: &App) {
        let picks = self.picks(parts, cx);
        if picks.is_empty() {
            return;
        }
        let at = picks.iter().position(|i| *i == self.mark).unwrap_or_default();
        let n = picks.len();
        self.mark = picks[(at + if down { 1 } else { n - 1 }) % n];
        self.due = true;
    }
}

// What is in the popover while it is open. It is gone with it, so the fields are empty the next time.
struct Menu {
    model: Model,
    parts: Parts,
    main: Level,
    // The menu at the side, with the place of its entry in the main one.
    side: Option<(usize, Level)>,
    // Where the entries with a menu stand in the window.
    places: Rc<RefCell<HashMap<usize, Bounds<Pixels>>>>,
    close: Change,
    // Until the side follows the pointer.
    follow: Option<Task<()>>,
}

impl Menu {
    fn new(model: Model, close: Change, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let main = Level::new(window, cx);
        let field = if model.search {
            main.words.focus_handle(cx)
        } else {
            main.focus.clone()
        };
        // After the card took the focus.
        window.defer(cx, move |window, cx| field.focus(window, cx));
        Self {
            parts: parts(&model.entries, model.nested),
            model,
            main,
            side: None,
            places: Rc::default(),
            close,
            follow: None,
        }
    }

    fn side_parts(&self, at: usize) -> Parts {
        let within = entry(&self.parts, at).and_then(|entry| entry.within.as_deref());
        within.map_or_else(Vec::new, |entries| parts(entries, false))
    }

    fn level(&self, in_side: bool) -> &Level {
        let side = self.side.as_ref().filter(|_| in_side);
        side.map_or(&self.main, |(_, side)| side)
    }

    // Whether the keys are in the menu at the side.
    fn beside(&self, window: &Window, cx: &App) -> bool {
        let side = self.side.as_ref();
        side.is_some_and(|(_, side)| side.words.focus_handle(cx).is_focused(window))
    }

    // Opens the menu of this entry at the side, or closes the one that is open when it has none.
    fn show_side(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.follow = None;
        if self.side.as_ref().is_some_and(|(open, _)| *open == at) {
            return;
        }
        if self.beside(window, cx) {
            self.main.words.focus_handle(cx).focus(window, cx);
        }
        let has = entry(&self.parts, at).is_some_and(|entry| entry.within.is_some() && !entry.off);
        self.side = (self.model.nested && has).then(|| (at, Level::new(window, cx)));
        cx.notify();
    }

    // Goes into the menu of the marked entry. False when it has none.
    fn enter_side(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.show_side(self.main.mark, window, cx);
        let Some((_, side)) = &self.side else {
            return false;
        };
        side.words.focus_handle(cx).focus(window, cx);
        true
    }

    fn leave_side(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow = None;
        if let Some((at, _)) = self.side.take() {
            self.main.mark = at;
        }
        self.main.words.focus_handle(cx).focus(window, cx);
        cx.notify();
    }

    fn point_at(&mut self, i: usize, in_side: bool, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if in_side {
            if let Some((_, side)) = &mut self.side {
                side.mark = i;
            }
            return;
        }
        self.main.mark = i;
        if !self.model.nested {
            return;
        }
        if self.side.is_none() {
            self.show_side(i, window, cx);
            return;
        }
        self.follow = Some(cx.spawn_in(window, async move |menu, cx| {
            cx.background_executor().timer(ON_THE_WAY).await;
            let _ = menu.update_in(cx, |menu, window, cx| menu.show_side(menu.main.mark, window, cx));
        }));
    }

    fn pick(&mut self, i: usize, in_side: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !in_side {
            self.main.mark = i;
            if self.enter_side(window, cx) {
                return;
            }
        }
        let side = self.side.as_ref().filter(|_| in_side);
        let side = side.map(|(at, _)| self.side_parts(*at));
        let picked = entry(side.as_ref().unwrap_or(&self.parts), i).filter(|entry| !entry.off);
        let Some(picked) = picked.cloned() else {
            return;
        };
        let close = (!in_side && !self.model.several).then(|| self.close.clone());
        // It may change the app, which draws this menu.
        window.defer(cx, move |window, cx| {
            if let Some(close) = close {
                close(&false, window, cx);
            }
            picked.run(window, cx);
            window.refresh();
        });
    }

    fn step(&mut self, down: bool, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        if self.beside(window, cx) {
            let at = self.side.as_ref().map_or(0, |(at, _)| *at);
            let parts = self.side_parts(at);
            if let Some((_, side)) = &mut self.side {
                side.step(down, &parts, cx);
            }
            return;
        }
        // The one that the pointer opened is of another entry then.
        (self.side, self.follow) = (None, None);
        self.main.step(down, &self.parts, cx);
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_side = self.beside(window, cx);
        let side = self.side.as_ref().filter(|_| in_side);
        let side = side.map(|(at, _)| self.side_parts(*at));
        let level = self.level(in_side);
        let mark = level.mark;
        // None when no entry fits.
        if level.picks(side.as_ref().unwrap_or(&self.parts), cx).contains(&mark) {
            self.pick(mark, in_side, window, cx);
        }
    }

    // Escape empties the field, then closes the menu at the side, and then it is for the popover.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.level(self.beside(window, cx)).words.clone();
        if !words.read(cx).value().is_empty() {
            words.update(cx, |words, cx| words.set_value("", window, cx));
            cx.notify();
        } else if self.side.is_some() {
            self.leave_side(window, cx);
        } else {
            cx.propagate();
        }
    }

    fn head(&self, in_side: bool, c: &Colors, s: &SearchMenuShape) -> impl IntoElement + use<> {
        let of = self.side.as_ref().and_then(|(at, _)| entry(&self.parts, *at));
        let label = match (in_side, of, &self.model.hint) {
            (true, Some(of), _) => of.label.clone(),
            (false, _, Some(hint)) => hint.clone(),
            _ => hooks().strings.search.into(),
        };
        let keys = self.model.keys.filter(|_| !in_side);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_8)
            .h(s.head_height)
            .pl(s.head_start)
            .pr(tokens::SPACE_12)
            .border_b_1()
            .border_color((s.rule)(c))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.level(in_side).words)
                        .appearance(false)
                        .p_0()
                        .h(s.head_height - tokens::LINE)
                        .gap(tokens::SPACE_4)
                        .text_size(s.head_text)
                        .when(s.head_icon, |field| {
                            field.prefix(Icon::new(IconName::Search).text_color(c.fg_muted))
                        })
                        .aria_label(label),
                ),
            )
            .children(keys.map(|keys| kbd(keys, c).h(tokens::MARK).min_w(tokens::MARK)))
    }

    fn row(&self, i: usize, entry: &Entry, in_side: bool, cx: &mut Context<Self>) -> AnyElement {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let c = &c;
        let s = shape.search_menu;
        let level = self.level(in_side);
        let open = !in_side && self.side.as_ref().is_some_and(|(at, _)| *at == i);
        let marked = !entry.off && level.mark == i;
        let lit = marked || open;
        let boxed = in_side || self.model.several;
        let opens = self.model.nested && !in_side && entry.within.is_some();
        let faint = (s.note)(c);
        let ink = match (entry.is_danger(), lit) {
            (true, _) => c.err,
            (_, true) => (s.text_lit)(c),
            _ => c.fg,
        };
        let sign = if lit { (s.icon_lit)(c) } else { c.fg_muted };
        let scroll = level.scroll.clone();
        let due = marked && level.due;
        let places = self.places.clone();
        let check = kit::pick_mark(entry.on, true, c)
            .size(s.box_size)
            .when(!s.box_rest && !marked && !entry.on, |d| d.invisible());
        div()
            .id(i)
            .debug_selector({
                let label = entry.label.clone();
                move || label.into()
            })
            .role(Role::ListBoxOption)
            .aria_label(entry.label.clone())
            .aria_selected(marked)
            .when(opens, |d| d.aria_expanded(open))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(s.row_gap)
            .h(s.row_height)
            .px(tokens::SPACE_8)
            .when(in_side, |d| d.pr(s.side_row_end))
            .rounded(s.row_radius)
            .text_color(ink)
            .when(lit, |d| d.bg(c.list_focus_selected))
            .when(entry.off, |d| d.opacity(tokens::OFF))
            .when(boxed, |d| d.child(check))
            .when(!entry.icon.is_empty(), |d| {
                d.child(icon(entry.icon, tokens::ICON, entry.mark.unwrap_or(sign)))
            })
            .child(div().flex_1().min_w_0().truncate().child(entry.label.clone()))
            .children(entry.note.clone().map(|note| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_META)
                    .text_color(faint)
                    .child(note)
            }))
            .children(entry.keys.map(|keys| kbd(keys, c)))
            .when(opens, |d| {
                d.child(icon(
                    "fold-shut",
                    tokens::ICON,
                    if lit { (s.icon_lit)(c) } else { faint },
                ))
            })
            .when(entry.on && !boxed, |d| {
                d.child(icon("check", tokens::ICON, c.fg_strong))
            })
            .when(entry.on, |d| {
                let on = div().id("on").role(Role::Label).aria_value(hooks().strings.chosen);
                d.child(on.absolute().size_0())
            })
            .when(opens || due, |d| {
                d.on_prepaint(move |b, window, cx| {
                    if opens {
                        places.borrow_mut().insert(i, b);
                    }
                    if due {
                        into_view(&scroll, b, window, cx);
                    }
                })
            })
            .when(!entry.off, |d| {
                d.on_hover(cx.listener(move |menu, on: &bool, window, cx| {
                    if *on {
                        menu.point_at(i, in_side, window, cx);
                    }
                }))
                .on_click(cx.listener(move |menu, _, window, cx| menu.pick(i, in_side, window, cx)))
            })
            .into_any_element()
    }

    // The field and the entries under it, in this height at most.
    fn list(&self, parts: &Parts, in_side: bool, room: Pixels, cx: &mut Context<Self>) -> Div {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let c = &c;
        let s = &shape.search_menu;
        let strings = hooks().strings;
        let level = self.level(in_side);
        let mut rows = vec![];
        let (mut i, mut n) = (0, 0);
        let every = s.rules == Rules::Every;
        // A line is due before the next part that shows.
        let mut due = false;
        for (name, part) in parts {
            let from = i;
            due |= every || name.is_none();
            i += part.len();
            let fits: Vec<_> = part
                .iter()
                .zip(from..)
                .filter(|(entry, _)| level.fits(entry, cx))
                .collect();
            if fits.is_empty() {
                continue;
            }
            if std::mem::take(&mut due) && n > 0 {
                let line = div().flex_none().h(tokens::LINE).my(s.rule_space);
                let line = line.when(every, |d| d.mx(-s.inset));
                rows.push(line.bg((s.rule)(c)).into_any_element());
            }
            n += fits.len();
            rows.extend(name.clone().map(|name| {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(s.name_height)
                    .px(tokens::SPACE_8)
                    .text_size(tokens::TEXT_META)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_muted)
                    .child(said(name))
                    .into_any_element()
            }));
            for (entry, i) in fits {
                rows.push(self.row(i, entry, in_side, cx));
            }
        }
        let count = match n {
            0 => strings.no_result.to_owned(),
            n => (strings.results)(n),
        };
        let search = in_side || self.model.search;
        let area = div()
            .id("list")
            .role(Role::ListBox)
            .flex()
            .flex_col()
            .min_h_0()
            .max_h((room - s.head_height - s.edge * 2.).min(s.max_height))
            .overflow_y_scroll()
            .track_scroll(&level.scroll)
            .p(s.inset)
            .when(n == 0, |d| {
                let none = div().text_color(c.fg_muted).map(|d| {
                    if s.nothing_centred {
                        d.p(tokens::SPACE_12).text_center()
                    } else {
                        d.p(tokens::SPACE_8)
                    }
                });
                d.child(none.child(said(strings.no_result)))
            })
            .children(rows);
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .text_size(tokens::TEXT_SMALL)
            .when(!search, |d| d.track_focus(&level.focus))
            .when(search, |d| d.child(self.head(in_side, c, s)))
            .child(tell("count", count))
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .child(area)
                    .when(s.scroll_bar, |d| d.child(Scrollbar::vertical(&level.scroll))),
            )
    }

    // The menu at the side, with its first entry beside the one it belongs to.
    fn drawn_side(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (at, _) = self.side.as_ref()?;
        let place = *self.places.borrow().get(at)?;
        let s = Theme::of(cx).shape.search_menu;
        let beside = s.edge + s.inset;
        let all = window.viewport_size();
        let room = all.height - tokens::SPACE_8 * 2.;
        let fits = place.right() + beside + s.side_min + tokens::SPACE_8 <= all.width;
        let top = place.top() - s.head_height - beside;
        let (anchor, corner) = if fits {
            (Anchor::TopLeft, point(place.right() + beside, top))
        } else {
            (Anchor::TopRight, point(place.left() - beside, top))
        };
        let name = entry(&self.parts, *at)?.label.clone();
        let card = self
            .list(&self.side_parts(*at), true, room, cx)
            .id("side")
            .role(Role::Group)
            .aria_label(name)
            .occlude()
            .min_w(s.side_min)
            .max_w(s.side_max)
            .popover_style(cx)
            .p(s.edge)
            .rounded(s.radius)
            // The letters go to the menu that the pointer is in.
            .on_hover(cx.listener(|menu, on: &bool, window, cx| {
                let Some((at, side)) = menu.side.as_ref().filter(|_| *on) else {
                    return;
                };
                menu.main.mark = *at;
                menu.follow = None;
                side.words.focus_handle(cx).focus(window, cx);
                cx.notify();
            }));
        let card = anchored()
            .anchor(anchor)
            .position(corner)
            .snap_to_window_with_margin(tokens::SPACE_8)
            .child(card);
        Some(deferred(card).with_priority(LAYER).into_any_element())
    }
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.parts = parts(&self.model.entries, self.model.nested);
        self.main.settle(&self.parts, cx);
        let search = SharedString::from(hooks().strings.search);
        let hint = self.model.hint.clone().unwrap_or_else(|| search.clone());
        self.main.hint(hint, window, cx);
        if let Some(at) = self.side.as_ref().map(|(at, _)| *at) {
            let parts = self.side_parts(at);
            if let Some((_, side)) = &mut self.side {
                side.settle(&parts, cx);
                side.hint(search, window, cx);
            }
        }
        let room = window.viewport_size().height - tokens::SPACE_8 * 2.;
        let side = self.drawn_side(window, cx);
        let menu = self
            .list(&self.parts, false, room, cx)
            // The keys of gpui-kit for a list with a field.
            .key_context("Command SearchMenu")
            .on_action(cx.listener(|menu, _: &SelectUp, window, cx| menu.step(false, window, cx)))
            .on_action(cx.listener(|menu, _: &SelectDown, window, cx| menu.step(true, window, cx)))
            .on_action(cx.listener(|menu, _: &Confirm, window, cx| menu.confirm(window, cx)))
            .on_action(cx.listener(|menu, _: &Cancel, window, cx| menu.cancel(window, cx)))
            .on_action(cx.listener(|menu, _: &OpenSide, window, cx| {
                let words = menu.main.words.read(cx);
                let at_end = words.cursor() == words.value().len();
                if menu.beside(window, cx) || !at_end || !menu.enter_side(window, cx) {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|menu, _: &LeaveSide, window, cx| {
                if menu.beside(window, cx) && menu.level(true).words.read(cx).cursor() == 0 {
                    menu.leave_side(window, cx);
                } else {
                    cx.propagate();
                }
            }))
            .children(side);
        self.main.due = false;
        if let Some((_, side)) = &mut self.side {
            side.due = false;
        }
        menu
    }
}

impl RenderOnce for SearchMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = window.use_keyed_state(ElementId::from((self.id.clone(), "open")), cx, |_, _| false);
        let open = self.open.unwrap_or_else(|| *own.read(cx));
        let told = self.change;
        let change: Change = Rc::new(move |now, window, cx| {
            own.update(cx, |open, cx| {
                *open = *now;
                cx.notify();
            });
            if let Some(told) = &told {
                told(now, window, cx);
            }
        });
        let shape = Theme::of(cx).shape.search_menu;
        let width = if self.model.nested {
            shape.nested_width
        } else {
            shape.width
        };
        let state = ElementId::from((self.id.clone(), "menu"));
        let (model, close) = (self.model, change.clone());
        let body: Body = Rc::new(move |window, cx| {
            let menu = window.use_keyed_state(state.clone(), cx, |window, cx| {
                Menu::new(model.clone(), close.clone(), window, cx)
            });
            menu.update(cx, |menu, _| {
                menu.model = model.clone();
                menu.close = close.clone();
            });
            menu.into_any_element()
        });
        (self.trigger)(Opens {
            id: self.id,
            open,
            anchor: self.anchor,
            width,
            shape,
            body,
            change,
        })
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn entries_stand_in_the_parts_they_start() {
        let entry = |label: &'static str| Entry::new(label, "", |_, _| {});
        let entries = vec![
            entry("a"),
            entry("b"),
            entry("c").apart(),
            entry("d").group("Later"),
            Entry::within("More", vec![entry("e")]),
            entry("f"),
        ];
        let shown: Vec<_> = parts(&entries, false)
            .into_iter()
            .map(|(name, part)| {
                let labels: Vec<_> = part.iter().map(|e| e.label.to_string()).collect();
                (name.map(|n| n.to_string()), labels.concat())
            })
            .collect();
        let named = |name: &str, labels: &str| (Some(name.to_owned()), labels.to_owned());
        assert_eq!(
            shown,
            [
                (None, "ab".to_owned()),
                (None, "c".to_owned()),
                named("Later", "d"),
                named("More", "e"),
                (None, "f".to_owned()),
            ]
        );
    }
}
