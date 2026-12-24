//! The menu of a row: a button at its end that shows while the row is hovered or Tab is on it, and the same items on a right click.
//! Also the filter button beside a search field, whose items have a tick while they are on.

use std::fmt;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, Selectable, Sizable, Theme as Base};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, ElementId, FocusHandle, Font, Hsla, Interactivity, Pixels, Rems, SharedString,
    StyleRefinement, TruncateFrom, Window, canvas, div, fill as quad, px, rems, transparent_black,
};

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::mark::key_hint;
use crate::menu_keys::MenuKeys;
use crate::press::pressed;
use crate::theme::Theme;
use crate::tip::{Cut, Tipped, follow, follow_if};
use crate::{icons, kit, tokens};

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

// The room gpui-kit leaves at both ends of an entry, and for its icon with the space after it.
const END: Rems = rems(0.5);
const ICON_ROOM: Rems = rems(1.);
// Between the edge of its menu and an entry.
const EDGE: Rems = rems(0.25);
// The most it makes a menu wide, and the size of its text.
const MOST_W: Rems = rems(31.25);
const TEXT: Rems = rems(0.875);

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
    icon: &'static str,
    danger: bool,
    apart: bool,
    group: Option<SharedString>,
    keys: Option<&'static str>,
    on: bool,
    act: Act,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("label", &self.label)
            .field("danger", &self.danger)
            .field("apart", &self.apart)
            .field("group", &self.group)
            .field("keys", &self.keys)
            .field("on", &self.on)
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
            danger: false,
            apart: false,
            group: None,
            keys: None,
            on: false,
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

fn icon(name: &str) -> Icon {
    Icon::empty().path(icons::path(name))
}

/// The room for a menu in its window.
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

pub(crate) fn fill(menu: PopupMenu, entries: &[Entry], room: &Room, window: &Window) -> PopupMenu {
    let icons = entries.iter().any(|e| e.on || !e.icon.is_empty());
    entries.iter().enumerate().fold(menu.max_w(room.wide), |m, (i, e)| {
        let m = if i > 0 && (e.apart || e.danger && !entries[i - 1].danger) {
            m.separator()
        } else {
            m
        };
        let m = match &e.group {
            // gpui-kit breaks a long one over more lines.
            Some(name) => m.label(room.cut(name, icons, window).unwrap_or_else(|| name.clone())),
            None => m,
        };
        let act = e.act.clone();
        let item = if e.keys.is_some() || room.cut(&e.label, icons, window).is_some() {
            drawn(e, icons)
        } else {
            let item = PopupMenuItem::new(e.label.clone());
            let item = if e.danger { item.danger() } else { item };
            if e.icon.is_empty() {
                item
            } else {
                item.icon(icon(e.icon))
            }
        };
        m.item(item.checked(e.on).on_click(move |_, window, cx| act(window, cx)))
    })
}

// gpui-kit shows only the keys of an action and has no tooltip for a label it cuts, so an entry with keys or a long label
// draws what is in it. `icons` says whether the menu has room for them.
fn drawn(e: &Entry, icons: bool) -> PopupMenuItem {
    let (label, keys, danger, name) = (e.label.clone(), e.keys, e.danger, e.icon);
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
                        .child(icon(name).xsmall().text_color(c.err)),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when(danger, |d| d.text_color(c.err))
                    .child(kit::name_first(label.clone(), &Cut::default(), true)),
            )
            .children(keys.map(|keys| {
                div()
                    .flex_none()
                    .text_size(tokens::TEXT_META)
                    .text_color(c.fg_muted)
                    .child(key_hint(keys))
            }))
    })
    .accessibility_label(e.label.clone());
    if name.is_empty() {
        item
    } else if danger {
        // Keeps the room. The one that shows is drawn over the red.
        item.icon(icon(name).text_color(transparent_black()))
    } else {
        item.icon(icon(name))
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
}

impl RenderOnce for RowMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { key, name, on, entries } = self;
        let strings = hooks().strings;
        let name: SharedString = name.map_or_else(|| strings.more.into(), |name| (strings.more_of)(&name).into());
        let id = SharedString::from(format!("menu-of-{key}"));
        // Holds the focus of the button and of its open menu.
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let shown = on || focus.contains_focused(window, cx);
        div()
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
            })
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
        let keys = MenuKeys::new(id.clone(), entries, None, window, cx);
        let build = keys.clone();
        keys.on(div(), Some(focus.clone()))
            .flex()
            .flex_none()
            .child(
                Button::new(id)
                    .icon(icon(self.icon))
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
pub fn select(id: &'static str, chosen: &'static str, entries: Rc<Vec<Entry>>) -> impl IntoElement {
    let entries: Vec<_> = entries
        .iter()
        .map(|e| Entry {
            on: e.on || e.label == chosen,
            ..e.clone()
        })
        .collect();
    TextMenu {
        id: id.into(),
        button: Button::new(id).dropdown_caret(true),
        text: chosen.into(),
        whole: true,
        hover: |c| c.list_hover,
        anchor: Anchor::TopRight,
        max_h: None,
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
    text: SharedString,
    // Whether a tooltip shows the text where it is cut. Else the button has one of its own.
    whole: bool,
    // Its fill under the pointer.
    hover: fn(&Colors) -> Hsla,
    anchor: Anchor,
    max_h: Option<Pixels>,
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
        let keys = MenuKeys::new(self.id, self.entries, self.max_h, window, cx);
        let build = keys.clone();
        let (text, cut) = (self.text, Cut::default());
        let button = self
            .button
            .accessibility_label(text.clone())
            .child(kit::name_first(text.clone(), &cut, self.whole))
            .active(pressed((self.hover)(&c), &c))
            .track_focus(&focus);
        keys.on(div(), Some(focus.clone()))
            .flex()
            .flex_none()
            .max_w_full()
            .child(
                Opener(button).dropdown_menu_with_anchor(self.anchor, move |m, window, cx| build.build(m, window, cx)),
            )
            .when(self.whole, |d| d.child(follow_if(tip, Some(focus), text, cut)))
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
        max_h: Some(px(420.)),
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
pub fn more(id: &'static str, entries: Vec<Entry>) -> impl IntoElement {
    IconMenu {
        entries: Rc::new(entries),
        ..IconMenu::new(id, "ellipsis", hooks().strings.more)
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
        let keys = MenuKeys::new(self.id.clone(), self.entries, None, window, cx);
        let build = keys.clone();
        keys.on(div(), None)
            .child(self.row)
            .id(self.id)
            .context_menu(move |m, window, cx| build.build(m, window, cx))
    }
}
