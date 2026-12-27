//! The menu of a row: a button at its end that shows while the row is hovered or Tab is on it, and the same items on a right click.
//! Also the filter button beside a search field, whose items have a tick while they are on.

use std::fmt;
use std::rc::Rc;

use gpui_kit::component::button::ButtonRounded;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, Selectable, Side, Sizable, Theme as Base};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, ElementId, FocusHandle, Font, Hsla, Interactivity, Pixels, Rems, SharedString,
    StyleRefinement, TruncateFrom, Window, canvas, div, fill as quad, font, px, rems, transparent_black,
};

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::mark::key_hint;
use crate::menu_keys::{MenuKeys, Shape};
use crate::press::pressed;
use crate::theme::Theme;
use crate::tip::{Cut, Tipped, follow, follow_if};
use crate::{icons, kit, tokens};

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

// The room gpui-kit leaves at both ends of an entry, and for its icon with the space after it.
const END: Rems = rems(0.5);
const ICON_ROOM: Rems = rems(1.);
// What a tick at the end takes, with the space before it.
const TICK: Rems = rems(1.5);
// Between the edge of its menu and an entry.
const EDGE: Rems = rems(0.25);
// The most a button is wide that shows what is chosen.
const MOST_CHOSEN: Pixels = px(260.);
// The most it makes a menu wide, and the size of its text.
const MOST_W: Rems = rems(31.25);
const TEXT: Rems = rems(0.875);
// The height from which a menu scrolls.
pub(crate) const MOST_H: Pixels = px(420.);
// The most the second line of an entry takes.
const ABOUT_W: Pixels = px(400.);

/// One item of a menu and what it does.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// let entries = vec![
///     Entry::new("Rename", "edit", |_, _| println!("rename")).keys("f2"),
///     Entry::new("Delete", "trash", |_, _| println!("delete")).danger(),
/// ];
/// menu::more("more", entries)
/// # }
/// ```
#[derive(Clone)]
pub struct Entry {
    /// What the item says.
    pub label: SharedString,
    pub(crate) icon: &'static str,
    // The colour of the icon, where it tells what the item is.
    pub(crate) mark: Option<Hsla>,
    danger: bool,
    pub(crate) apart: bool,
    pub(crate) group: Option<SharedString>,
    pub(crate) note: Option<SharedString>,
    pub(crate) keys: Option<&'static str>,
    pub(crate) on: bool,
    pub(crate) off: bool,
    about: Option<SharedString>,
    pub(crate) within: Option<Rc<Vec<Entry>>>,
    act: Act,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("label", &self.label)
            .field("danger", &self.danger)
            .field("apart", &self.apart)
            .field("group", &self.group)
            .field("note", &self.note)
            .field("keys", &self.keys)
            .field("on", &self.on)
            .field("off", &self.off)
            .field("about", &self.about)
            .field("within", &self.within)
            .finish_non_exhaustive()
    }
}

impl Entry {
    /// An item with a codicon before it, or none when `icon` is empty.
    pub fn new(
        label: impl Into<SharedString>,
        icon: &'static str,
        act: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon,
            mark: None,
            danger: false,
            apart: false,
            group: None,
            note: None,
            keys: None,
            on: false,
            off: false,
            about: None,
            within: None,
            act: Rc::new(act),
        }
    }

    /// An item of a filter menu.
    pub fn toggle(label: impl Into<SharedString>, on: bool, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self {
            on,
            ..Self::new(label, "", act)
        }
    }

    /// An item that opens more items at its side.
    pub fn within(label: impl Into<SharedString>, entries: Vec<Entry>) -> Self {
        Self {
            within: Some(Rc::new(entries)),
            ..Self::new(label, "", |_, _| {})
        }
    }

    /// A codicon before it, such as for one made with [`within`](Self::within).
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = icon;
        self
    }

    /// The one of its menu that is chosen has a tick.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// An icon in a colour of its own that says what the item is, such as the state it stands for.
    pub fn mark(mut self, icon: &'static str, color: Hsla) -> Self {
        self.icon = icon;
        self.mark = Some(color);
        self
    }

    /// Muted text at the right, such as when it was used last.
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into()).filter(|text| !text.is_empty());
        self
    }

    /// Muted text under the label that says what the item is for.
    pub fn about(mut self, text: impl Into<SharedString>) -> Self {
        self.about = Some(text.into()).filter(|text| !text.is_empty());
        self
    }

    /// Cannot be picked now. Say why in its [`note`](Self::note) where that is not plain.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.off = disabled;
        self
    }

    /// Does what the item does, for a button beside the menu that repeats it.
    pub fn run(&self, window: &mut Window, cx: &mut App) {
        (self.act)(window, cx);
    }

    // Whether it is one that `Entry::danger` marked.
    pub(crate) fn is_danger(&self) -> bool {
        self.danger
    }

    /// Marks an item that deletes or drops something: it is red, under a line.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Starts a new part of the menu, with a line above the item.
    pub fn apart(mut self) -> Self {
        self.apart = true;
        self
    }

    /// Starts a new part as [`apart`](Self::apart) does, with its name above the item.
    pub fn group(mut self, name: impl Into<SharedString>) -> Self {
        self.group = Some(name.into());
        self.apart()
    }

    /// The keys that do the same, such as "secondary-c", as [`kbd`](crate::kbd) takes them. They show at the right; bind
    /// them in the app.
    pub fn keys(mut self, keys: &'static str) -> Self {
        self.keys = Some(keys);
        self
    }
}

// What an entry shows, to see whether an open menu is still right.
#[derive(PartialEq, Eq)]
pub(crate) struct Shown {
    texts: [Option<SharedString>; 3],
    icon: &'static str,
    on: bool,
    off: bool,
    within: Looks,
}

pub(crate) type Looks = Vec<Shown>;

pub(crate) fn looks(entries: &[Entry]) -> Looks {
    let look = |e: &Entry| Shown {
        texts: [Some(e.label.clone()), e.note.clone(), e.about.clone()],
        icon: e.icon,
        on: e.on,
        off: e.off,
        within: e.within.as_ref().map_or_else(Vec::new, |more| looks(more)),
    };
    entries.iter().map(look).collect()
}

fn glyph(name: &str) -> Icon {
    Icon::empty().path(icons::path(name))
}

/// The room for a menu in its window.
#[derive(Clone)]
pub(crate) struct Room {
    font: Font,
    wide: Pixels,
}

impl Room {
    pub(crate) fn new(font: Font, window: &Window) -> Self {
        // gpui-kit keeps the same space at the sides when it places a menu.
        let inside = window.viewport_size().width - tokens::SPACE_8 * 2.;
        let wide = MOST_W.to_pixels(window.rem_size()).min(inside);
        Self { font, wide }
    }

    // `text` with an ellipsis where it is too long for one line of a menu, with room for `icons` or not.
    fn cut(&self, text: &SharedString, icons: bool, window: &Window) -> Option<SharedString> {
        let rem = window.rem_size();
        let icon = if icons { ICON_ROOM } else { rems(0.) };
        let sides = rems((EDGE.0 + END.0) * 2. + icon.0).to_pixels(rem);
        let line = SharedString::from(text.replace('\n', " "));
        let mut wrapper = window
            .text_system()
            .line_wrapper(self.font.clone(), TEXT.to_pixels(rem));
        // The letters are measured one by one, which can be a little off.
        let room = self.wide - sides - tokens::LINE;
        let (cut, _) = wrapper.truncate_line(line.clone(), room, "…", &[], TruncateFrom::End);
        (cut != line).then_some(cut)
    }
}

/// Fills a menu of gpui-kit with entries, for a button of your own that opens one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use gpui_kit::component::{button::Button, menu::DropdownMenu};
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// Button::new("later").label("Later").dropdown_menu(|m, window, cx| {
///     menu::fill(m, &[Entry::new("Tomorrow", "", |_, _| println!("tomorrow"))], window, cx)
/// })
/// # }
/// ```
pub fn fill(menu: PopupMenu, entries: &[Entry], window: &mut Window, cx: &mut Context<PopupMenu>) -> PopupMenu {
    let room = Room::new(font(tokens::FONT_UI), window);
    filled(menu, entries, &room, window, cx)
}

pub(crate) fn filled(
    menu: PopupMenu,
    entries: &[Entry],
    room: &Room,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    // A tick at the left would stand in the place of an icon.
    let at_end = entries
        .iter()
        .any(|e| !e.icon.is_empty() || e.note.is_some() || e.about.is_some());
    let menu = if at_end { menu.check_side(Side::Right) } else { menu };
    let icons = entries.iter().any(|e| e.on && !at_end || !e.icon.is_empty());
    // Notes end in one line, with a tick after them or not.
    let ticks = at_end && entries.iter().any(|e| e.on);
    let mut m = menu.max_w(room.wide);
    for (i, e) in entries.iter().enumerate() {
        if i > 0 && (e.apart || e.danger && !entries[i - 1].danger) {
            m = m.separator();
        }
        if let Some(name) = &e.group {
            // gpui-kit breaks a long one over more lines.
            m = m.label(room.cut(name, icons, window).unwrap_or_else(|| name.clone()));
        }
        if let Some(more) = e.within.as_ref().filter(|_| !e.off) {
            let (more, room) = (more.clone(), room.clone());
            let icon = (!e.icon.is_empty()).then(|| lead(e));
            m = m.submenu_with_icon(icon, e.label.clone(), window, cx, move |m, window, cx| {
                filled(m.max_h(MOST_H).scrollable(true), &more, &room, window, cx)
            });
            continue;
        }
        let act = e.act.clone();
        let own = e.keys.is_some() || e.note.is_some() || e.about.is_some();
        let item = if own || room.cut(&e.label, icons, window).is_some() {
            drawn(e, icons, ticks && !e.on)
        } else {
            let item = PopupMenuItem::new(e.label.clone());
            let item = if e.danger { item.danger() } else { item };
            if e.icon.is_empty() { item } else { item.icon(lead(e)) }
        };
        let item = item.checked(e.on).disabled(e.off);
        m = m.item(item.on_click(move |_, window, cx| act(window, cx)));
    }
    m
}

fn lead(e: &Entry) -> Icon {
    let icon = glyph(e.icon);
    match e.mark {
        Some(color) => icon.text_color(color),
        None => icon,
    }
}

// gpui-kit shows only the keys of an action and has no tooltip for a label it cuts, so an entry with keys or a long label
// draws what is in it. `icons` says whether the menu has room for them, and `bare` that others have a tick at the end.
fn drawn(e: &Entry, icons: bool, bare: bool) -> PopupMenuItem {
    let (label, note, keys, name) = (e.label.clone(), e.note.clone(), e.keys, e.icon);
    let (about, danger) = (e.about.clone(), e.danger && !e.off);
    let item = PopupMenuItem::element(move |_, cx| {
        let c = Theme::of(cx).c;
        div()
            .relative()
            .flex()
            .flex_1()
            .self_stretch()
            .min_w_0()
            .items_center()
            .gap(tokens::SPACE_24)
            .when(danger, |d| d.child(red_when_marked(icons)))
            .when(danger && !name.is_empty(), |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(-ICON_ROOM)
                        .flex()
                        .items_center()
                        .child(glyph(name).xsmall().text_color(c.err)),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(danger, |d| d.text_color(c.err))
                    .child(kit::name_first(label.clone(), &Cut::default(), true))
                    .when_some(about.clone(), |d, about| {
                        d.py(tokens::SPACE_4).child(
                            div()
                                .max_w(ABOUT_W)
                                .truncate()
                                .text_size(tokens::TEXT_SMALL)
                                .text_color(c.fg_muted)
                                .child(about),
                        )
                    }),
            )
            .children(note.clone().map(|note| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_META)
                    .text_color(c.fg_muted)
                    .child(note)
            }))
            .when(bare, |d| d.pr(TICK))
            .children(keys.map(|keys| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_META)
                    .text_color(c.fg_muted)
                    .child(key_hint(keys))
            }))
    })
    .accessibility_label({
        let texts = [Some(&e.label), e.note.as_ref(), e.about.as_ref()];
        let texts: Vec<&str> = texts.into_iter().flatten().map(|text| text.as_ref()).collect();
        SharedString::from(texts.join(", "))
    });
    if name.is_empty() {
        item
    } else if danger {
        // Keeps the room. The one that shows is drawn over the red.
        item.icon(glyph(name).text_color(transparent_black()))
    } else {
        item.icon(lead(e))
    }
}

// gpui-kit marks an entry drawn by its app with the accent, also one that deletes. This puts the red of the others over
// it, on the ground of the menu. The colour of the text is the only sign that the entry is marked.
fn red_when_marked(icons: bool) -> impl IntoElement {
    let left = if icons { rems(END.0 + ICON_ROOM.0) } else { END };
    canvas(
        |_, _, _| (),
        |entry, (), window, cx| {
            let t = Base::global(cx);
            if t.accent_foreground == t.foreground || window.text_style().color != t.accent_foreground {
                return;
            }
            let round = (t.radius - EDGE.to_pixels(window.rem_size())).max(px(0.));
            let (ground, red) = (t.popover, t.danger.opacity(0.12));
            window.paint_quad(quad(entry, ground));
            window.paint_quad(quad(entry, red).corner_radii(round));
        },
    )
    .absolute()
    .top_0()
    .bottom_0()
    .left(-left)
    .right(-END)
}

/// The last child of a [`kit::row`], which gives its name with [`RowMenu::of`]. It shows while the pointer is on the row,
/// and while the button has the focus or its menu is open.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use std::rc::Rc;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(entries: Rc<Vec<Entry>>, c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c).child("Oslo").child(menu::button("oslo", entries).of("Oslo"))
/// # }
/// ```
pub fn button(key: &str, entries: Rc<Vec<Entry>>) -> RowMenu {
    button_on(key, false, entries)
}

/// The same, which also shows while its row is `on`: the one the keys act on.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use std::rc::Rc;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(is_cursor: bool, entries: Rc<Vec<Entry>>, c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c).child("Oslo").child(menu::button_on("oslo", is_cursor, entries).of("Oslo"))
/// # }
/// ```
pub fn button_on(key: &str, on: bool, entries: Rc<Vec<Entry>>) -> RowMenu {
    RowMenu {
        key: key.to_owned().into(),
        name: None,
        on,
        over: None,
        entries,
    }
}

/// The menu button of a row, from [`button`] or [`button_on`].
#[derive(IntoElement)]
#[must_use]
pub struct RowMenu {
    key: SharedString,
    name: Option<SharedString>,
    on: bool,
    over: Option<AnyElement>,
    entries: Rc<Vec<Entry>>,
}

impl fmt::Debug for RowMenu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RowMenu")
            .field("key", &self.key)
            .field("name", &self.name)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl RowMenu {
    /// The name of the row. The tooltip and a screen reader then say "More for Oslo", which tells the buttons of a list
    /// apart.
    pub fn of(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// What stands in its place until it shows, such as when the row was changed.
    pub fn in_place_of(mut self, el: impl IntoElement) -> Self {
        self.over = Some(el.into_any_element());
        self
    }
}

impl RenderOnce for RowMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            key,
            name,
            on,
            over,
            entries,
        } = self;
        let strings = hooks().strings;
        let name: SharedString = name.map_or_else(|| strings.more.into(), |name| (strings.more_of)(&name).into());
        let id = SharedString::from(format!("menu-of-{key}"));
        // Holds the focus of the button and of its open menu.
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let shown = on || focus.contains_focused(window, cx);
        let button = div()
            .id(id)
            .track_focus(&focus)
            .flex_none()
            .when(!shown, |d| d.opacity(0.).group_hover(kit::ROW_GROUP, |s| s.opacity(1.)))
            // A click on the button does not open the row.
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(IconMenu {
                small: true,
                entries,
                ..IconMenu::new(SharedString::from(format!("menu-{key}")), "ellipsis", name)
            });
        let Some(over) = over else {
            return button.into_any_element();
        };
        let over = div()
            .when(shown, |d| d.opacity(0.))
            .group_hover(kit::ROW_GROUP, |s| s.opacity(0.))
            .child(over);
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_end()
            .h(tokens::H_PILL)
            .min_w(tokens::H_PILL)
            .child(over)
            .child(button.absolute().right_0())
            .into_any_element()
    }
}

// A button with only an icon that opens a menu. Its name is its tooltip.
#[derive(IntoElement)]
struct IconMenu {
    id: ElementId,
    icon: &'static str,
    name: SharedString,
    on: bool,
    small: bool,
    anchor: Anchor,
    // The one of a caller that follows it.
    focus: Option<FocusHandle>,
    shape: Shape,
    entries: Rc<Vec<Entry>>,
}

impl IconMenu {
    fn new(id: impl Into<ElementId>, icon: &'static str, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            name: name.into(),
            on: false,
            small: false,
            anchor: Anchor::TopRight,
            focus: None,
            shape: Shape::default(),
            entries: Rc::default(),
        }
    }
}

impl RenderOnce for IconMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let Self { id, name, entries, .. } = self;
        let own = window.use_keyed_state(ElementId::from((id.clone(), "focus")), cx, |_, cx| cx.focus_handle());
        let focus = self.focus.unwrap_or_else(|| own.read(cx).clone());
        let tip = window.use_keyed_state(ElementId::from((id.clone(), "tip")), cx, |_, cx| Tipped::new(cx));
        let shown = tip.read(cx).shown();
        let keys = MenuKeys::new(id.clone(), entries, self.shape, window, cx);
        let build = keys.clone();
        let found = id.to_string();
        keys.on(div(), Some(focus.clone()))
            .debug_selector(move || found)
            .flex()
            .flex_none()
            .child(
                Button::new(id)
                    .icon(glyph(self.icon))
                    .ghost()
                    .when(self.small, |b| b.xsmall())
                    .selected(self.on)
                    .active(pressed(c.list_focus_selected, &c))
                    .track_focus(&focus)
                    // One tooltip is enough, and it is the button's name.
                    .map(|b| {
                        if shown {
                            b.accessibility_label(name.clone())
                        } else {
                            b.tooltip(name.clone())
                        }
                    })
                    .map(Opener)
                    .dropdown_menu_with_anchor(self.anchor, move |m, window, cx| build.build(m, window, cx)),
            )
            .child(follow(tip, Some(focus), name))
    }
}

/// A button that says what is chosen and opens the choices. The one called `chosen` has a tick. Where its name is cut, it
/// shows in full in a tooltip.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use std::rc::Rc;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// let entries = ["Newest", "Oldest"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
/// menu::select("order", "Newest", Rc::new(entries.into()))
/// # }
/// ```
pub fn select(id: impl Into<ElementId>, chosen: impl Into<SharedString>, entries: Rc<Vec<Entry>>) -> impl IntoElement {
    let (id, chosen): (ElementId, SharedString) = (id.into(), chosen.into());
    let entries: Vec<_> = entries
        .iter()
        .map(|e| Entry {
            on: e.on || e.label == chosen,
            ..e.clone()
        })
        .collect();
    TextMenu {
        id: id.clone(),
        button: Button::new(id).dropdown_caret(true),
        text: chosen,
        whole: true,
        hover: |c| c.list_hover,
        anchor: Anchor::TopRight,
        start: false,
        shape: Shape::default(),
        lead: None,
        name: None,
        opened: None,
        entries: Rc::new(entries),
    }
}

// A button of gpui-kit that tells a screen reader whether its menu is open. gpui-kit only draws that.
#[derive(IntoElement)]
struct Opener(Button);

impl Styled for Opener {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl InteractiveElement for Opener {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0.interactivity()
    }
}

impl Selectable for Opener {
    fn selected(self, selected: bool) -> Self {
        Self(self.0.selected(selected))
    }

    fn is_selected(&self) -> bool {
        self.0.is_selected()
    }

    fn open(self, open: bool) -> Self {
        Self(self.0.open(open).aria_expanded(open))
    }

    fn is_open(&self) -> bool {
        self.0.is_open()
    }
}

impl DropdownMenu for Opener {}

impl RenderOnce for Opener {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

// A button of gpui-kit with a text that opens a menu, and looks pressed as ours do.
#[derive(IntoElement)]
struct TextMenu {
    id: ElementId,
    button: Button,
    // The mark of what is chosen.
    lead: Option<(SharedString, Hsla)>,
    text: SharedString,
    // What a screen reader calls it when it shows no text.
    name: Option<SharedString>,
    opened: Option<Act>,
    // Whether a tooltip shows the text where it is cut. Else the button has one of its own.
    whole: bool,
    // Its fill under the pointer.
    hover: fn(&Colors) -> Hsla,
    anchor: Anchor,
    // Whether the text starts at the left. A button centres what is in it.
    start: bool,
    shape: Shape,
    entries: Rc<Vec<Entry>>,
}

impl RenderOnce for TextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let focus = window.use_keyed_state(ElementId::from((self.id.clone(), "focus")), cx, |_, cx| {
            cx.focus_handle()
        });
        let focus = focus.read(cx).clone();
        let tip = window.use_keyed_state(ElementId::from((self.id.clone(), "tip")), cx, |_, cx| Tipped::new(cx));
        let found = self.id.to_string();
        let keys = MenuKeys::new(self.id, self.entries, self.shape, window, cx);
        let build = keys.clone();
        let (text, cut, opened) = (self.text, Cut::default(), self.opened);
        let button = self
            .button
            .accessibility_label(self.name.unwrap_or_else(|| text.clone()))
            .children(
                self.lead
                    .map(|(name, color)| kit::icon(&name, tokens::ICON, color).flex_none()),
            )
            .when(!text.is_empty(), |b| {
                let label = kit::name_first(text.clone(), &cut, self.whole);
                if self.start {
                    b.child(div().flex().flex_1().min_w_0().child(label))
                } else {
                    b.child(label)
                }
            })
            .active(pressed((self.hover)(&c), &c))
            .track_focus(&focus);
        keys.on(div(), Some(focus.clone()))
            .debug_selector(move || found)
            .flex()
            .flex_none()
            .max_w_full()
            .child(
                Opener(button)
                    .dropdown_menu_with_anchor(self.anchor, move |m, window, cx| build.build(m, window, cx))
                    .on_open_change(move |open, window, cx| {
                        if let Some(opened) = opened.as_ref().filter(|_| *open) {
                            opened(window, cx);
                        }
                    }),
            )
            .when(self.whole, |d| d.child(follow_if(tip, Some(focus), text, cut)))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Look {
    #[default]
    Edged,
    Round,
    Quiet,
}

/// A button that shows which of its entries is on and opens them, made with [`choose`].
#[derive(IntoElement)]
#[must_use]
pub struct Choose {
    id: ElementId,
    entries: Vec<Entry>,
    none: SharedString,
    look: Look,
    tall: bool,
    width: Option<Pixels>,
    wide: Option<Pixels>,
}

impl fmt::Debug for Choose {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Choose")
            .field("id", &self.id)
            .field("entries", &self.entries)
            .field("look", &self.look)
            .finish_non_exhaustive()
    }
}

/// A button that shows the entry that is on, with its mark, and opens the entries. [`select`] is the same for a name that
/// you have already.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(c: &Colors) -> impl IntoElement {
/// let states = vec![
///     Entry::new("Planned", "", |_, _| println!("planned")).mark("mark-empty", c.fg_muted),
///     Entry::new("Booked", "", |_, _| println!("booked")).mark("mark-done", c.ok).on(true),
/// ];
/// menu::choose("state", states).width(px(240.))
/// # }
/// ```
pub fn choose(id: impl Into<ElementId>, entries: Vec<Entry>) -> Choose {
    Choose {
        id: id.into(),
        entries,
        none: "".into(),
        look: Look::default(),
        tall: false,
        width: None,
        wide: None,
    }
}

impl Choose {
    /// What it says while no entry is on, such as "Later" or "Add to a trip".
    pub fn none(mut self, text: impl Into<SharedString>) -> Self {
        self.none = text.into();
        self
    }

    /// Round ends, for what narrows a page, in its header. It is muted while the entry that is on has no mark, as one that
    /// shows everything.
    pub fn round(mut self) -> Self {
        self.look = Look::Round;
        self
    }

    /// Muted text without an edge, for a line of text.
    pub fn quiet(mut self) -> Self {
        self.look = Look::Quiet;
        self
    }

    /// As high as a small search field, to stand beside one.
    pub fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    /// The value of a field in a column of this width, without an edge. Its menu is as wide.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// As wide as this and low, with its arrow at the right, for a list of settings in a small panel.
    pub fn wide(mut self, width: Pixels) -> Self {
        self.wide = Some(width);
        self
    }
}

impl RenderOnce for Choose {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let chosen = self.entries.iter().find(|e| e.on);
        let lead = chosen.and_then(|e| Some((SharedString::from(e.icon), e.mark?)));
        let (none, field) = (chosen.is_none(), self.width.is_some());
        let muted = match self.look {
            Look::Edged => none && field,
            Look::Round => lead.is_none(),
            Look::Quiet => true,
        };
        let ink = if muted { c.fg_muted } else { c.fg_strong };
        let lead = lead.or_else(|| (none && field).then(|| ("add".into(), ink)));
        let text = chosen.map_or(self.none, |e| e.label.clone());
        let (high, corner) = match self.look {
            _ if self.wide.is_some() => (tokens::H_TREE, tokens::R_CONTROL),
            _ if self.tall || field => (tokens::H_LIST, tokens::R_CONTROL),
            Look::Round => (tokens::H_CONTROL, tokens::H_CONTROL / 2.),
            Look::Edged => (tokens::H_CONTROL, tokens::R_CONTROL),
            Look::Quiet => (tokens::H_TREE, tokens::R_ROW),
        };
        let edged = self.look != Look::Quiet && !field;
        let button = Button::new(self.id.clone())
            .map(|b| {
                if edged {
                    b.outline().border_color(c.border_card)
                } else {
                    b.ghost()
                }
            })
            .rounded(ButtonRounded::Size(corner))
            .h(high)
            .px(if edged && self.wide.is_none() {
                tokens::SPACE_12
            } else {
                tokens::SPACE_8
            })
            .text_size(tokens::TEXT_SMALL)
            .text_color(ink)
            .map(|b| match self.width {
                Some(width) => b.w(width).justify_start(),
                None => b.max_w(MOST_CHOSEN).dropdown_caret(true),
            })
            .when_some(self.wide, |b, wide| b.w(wide).bg(c.field));
        TextMenu {
            id: self.id,
            button,
            lead,
            text,
            name: None,
            opened: None,
            whole: true,
            hover: |c| c.list_hover,
            anchor: Anchor::TopLeft,
            start: self.wide.is_some() || (self.width.is_some() && !Theme::of(cx).shape.choose.centred),
            shape: Shape {
                min_w: self.width.or(self.wide),
                ..Shape::scrolls()
            },
            entries: Rc::new(self.entries),
        }
    }
}

// The menu over an item of the status bar, with its icon and its text or without the text.
pub(crate) fn status(
    id: ElementId,
    (icon_name, label): (SharedString, SharedString),
    icon_only: bool,
    entries: Vec<Entry>,
    opened: Option<Act>,
    c: &Colors,
) -> impl IntoElement {
    let button = Button::new(id.clone())
        .ghost()
        .xsmall()
        .rounded(ButtonRounded::Size(tokens::R_ROW))
        .h(tokens::H_PILL)
        .px(tokens::SPACE_4)
        .text_size(tokens::TEXT_META)
        .text_color(c.fg_muted)
        .when(icon_only, |b| b.tooltip(label.clone()));
    TextMenu {
        id,
        button,
        lead: (!icon_name.is_empty()).then_some((icon_name, c.fg_muted)),
        // The tooltip has it.
        text: if icon_only { "".into() } else { label.clone() },
        name: icon_only.then(|| label.clone()),
        opened,
        whole: !icon_only,
        hover: |c| c.list_hover,
        anchor: Anchor::BottomRight,
        start: false,
        shape: Shape {
            title: icon_only.then_some(label),
            ..Shape::scrolls()
        },
        entries: Rc::new(entries),
    }
}

/// Muted text in a page's header that opens what it counts, such as the names behind "3 people".
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(c: &Colors) -> impl IntoElement {
/// let people = vec![Entry::new("Ada Example", "account", |_, _| println!("Ada"))];
/// menu::count("people", "1 person".into(), "Who is here".into(), people, c.fg_muted)
/// # }
/// ```
pub fn count(id: &'static str, label: String, tip: String, entries: Vec<Entry>, color: Hsla) -> impl IntoElement {
    let button = Button::new(id)
        .ghost()
        .small()
        .px(tokens::SPACE_4)
        .text_color(color)
        .tooltip(tip);
    TextMenu {
        id: id.into(),
        button,
        text: label.into(),
        whole: false,
        hover: |c| c.list_focus_selected,
        anchor: Anchor::TopLeft,
        start: false,
        shape: Shape::scrolls(),
        lead: None,
        name: None,
        opened: None,
        entries: Rc::new(entries),
    }
}

/// The rest of a page's actions, in its header.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// menu::more("more", vec![Entry::new("Export", "file", |_, _| println!("export"))])
/// # }
/// ```
pub fn more(id: impl Into<ElementId>, entries: Vec<Entry>) -> impl IntoElement {
    IconMenu {
        entries: Rc::new(entries),
        ..IconMenu::new(id, "ellipsis", hooks().strings.more)
    }
}

/// The same as [`more`], small, for the end of a line of text or the head of a picture.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// menu::more_small(("more", 2_usize), vec![Entry::new("Copy", "copy", |_, _| println!("copy"))])
/// # }
/// ```
pub fn more_small(id: impl Into<ElementId>, entries: Vec<Entry>) -> impl IntoElement {
    IconMenu {
        small: true,
        anchor: Anchor::TopLeft,
        entries: Rc::new(entries),
        ..IconMenu::new(id, "ellipsis", hooks().strings.more)
    }
}

/// A button with only an icon that opens a menu, such as the ways to add something. Its name is its tooltip.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// menu::icon("add", "add", "New trip", vec![Entry::new("Empty", "file", |_, _| println!("empty"))])
/// # }
/// ```
pub fn icon(
    id: impl Into<ElementId>,
    icon: &'static str,
    name: impl Into<SharedString>,
    entries: Vec<Entry>,
) -> impl IntoElement {
    IconMenu {
        entries: Rc::new(entries),
        shape: Shape::scrolls(),
        ..IconMenu::new(id, icon, name)
    }
}

// The steps of a path that have no room.
pub(crate) fn steps(entries: Vec<Entry>, focus: FocusHandle) -> impl IntoElement {
    IconMenu {
        focus: Some(focus),
        small: true,
        anchor: Anchor::TopLeft,
        entries: Rc::new(entries),
        ..IconMenu::new("more", "ellipsis", hooks().strings.path_more)
    }
}

/// The filters of a page, at the right of its search field. It stays highlighted while one is on.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(only_mine: bool) -> impl IntoElement {
/// menu::filter("filter", vec![Entry::toggle("Only mine", only_mine, |_, _| println!("changed"))])
/// # }
/// ```
pub fn filter(id: &'static str, entries: Vec<Entry>) -> impl IntoElement {
    let on = entries.iter().any(|e| e.on);
    filter_on(id, on, entries)
}

/// The same for choices of which one always has the tick: `on` says whether they narrow or change what shows.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(by_date: bool) -> impl IntoElement {
/// let entries = vec![
///     Entry::toggle("By name", !by_date, |_, _| println!("name")),
///     Entry::toggle("By date", by_date, |_, _| println!("date")),
/// ];
/// menu::filter_on("order", by_date, entries)
/// # }
/// ```
pub fn filter_on(id: &'static str, on: bool, entries: Vec<Entry>) -> impl IntoElement {
    IconMenu {
        on,
        entries: Rc::new(entries),
        ..IconMenu::new(id, "list-filter", hooks().strings.filter)
    }
}

/// `row` with the menu on a right click.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use std::rc::Rc;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example(entries: Rc<Vec<Entry>>, c: &Colors) -> impl IntoElement {
/// menu::on_right_click("oslo", kit::row("oslo", c).child("Oslo"), entries)
/// # }
/// ```
pub fn on_right_click(key: &str, row: impl IntoElement, entries: Rc<Vec<Entry>>) -> AnyElement {
    RightClick {
        id: format!("menu-at-{key}").into(),
        row: row.into_any_element(),
        entries,
    }
    .into_any_element()
}

#[derive(IntoElement)]
struct RightClick {
    id: SharedString,
    row: AnyElement,
    entries: Rc<Vec<Entry>>,
}

impl RenderOnce for RightClick {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let keys = MenuKeys::new(self.id.clone(), self.entries, Shape::default(), window, cx);
        let build = keys.clone();
        keys.on(div(), None)
            .child(self.row)
            .id(self.id)
            .context_menu(move |m, window, cx| build.build(m, window, cx))
    }
}
