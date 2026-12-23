//! The menu of a row: a button at its end that shows while the row is hovered or Tab is on it, and the same items on a right click.
//! Also the filter button beside a search field, whose items have a tick while they are on.

use std::fmt;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem};
use gpui_kit::component::{Icon, Selectable, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, AnyElement, App, Div, ElementId, Hsla, SharedString, Window, div, px};

use crate::hooks::hooks;
use crate::tip::{Tipped, follow};
use crate::{icons, kit, tokens};

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// One item of a menu and what it does.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::{self, Entry};
/// # fn example() -> impl IntoElement {
/// let entries = vec![
///     Entry::new("Rename", "edit", |_, _| println!("rename")),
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
    on: bool,
    act: Act,
}

impl fmt::Debug for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("label", &self.label)
            .field("danger", &self.danger)
            .field("apart", &self.apart)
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
}

fn icon(name: &str) -> Icon {
    Icon::empty().path(icons::path(name))
}

pub(crate) fn fill(menu: PopupMenu, entries: &[Entry]) -> PopupMenu {
    entries.iter().enumerate().fold(menu, |m, (i, e)| {
        let m = if i > 0 && (e.apart || e.danger && !entries[i - 1].danger) {
            m.separator()
        } else {
            m
        };
        let act = e.act.clone();
        let item = PopupMenuItem::new(e.label.clone()).checked(e.on);
        let item = if e.icon.is_empty() {
            item
        } else {
            item.icon(icon(e.icon))
        };
        let item = if e.danger { item.danger() } else { item };
        m.item(item.on_click(move |_, window, cx| act(window, cx)))
    })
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
            entries: Rc::default(),
        }
    }
}

impl RenderOnce for IconMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, name, entries, .. } = self;
        let focus = window.use_keyed_state(ElementId::from((id.clone(), "focus")), cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let tip = window.use_keyed_state(ElementId::from((id.clone(), "tip")), cx, |_, cx| Tipped::new(cx));
        let shown = tip.read(cx).shown();
        div()
            .flex()
            .flex_none()
            .child(
                Button::new(id)
                    .icon(icon(self.icon))
                    .ghost()
                    .when(self.small, |b| b.xsmall())
                    .selected(self.on)
                    .track_focus(&focus)
                    // One tooltip is enough, and it is the button's name.
                    .map(|b| {
                        if shown {
                            b.accessibility_label(name.clone())
                        } else {
                            b.tooltip(name.clone())
                        }
                    })
                    .dropdown_menu_with_anchor(Anchor::TopRight, move |m, _, _| fill(m, &entries)),
            )
            .child(follow(tip, Some(focus), name))
    }
}

/// A button that says what is chosen and opens the choices. The one called `chosen` has a tick.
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
    Button::new(id)
        .label(chosen)
        .dropdown_caret(true)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |m, _, _| fill(m, &entries))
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
    Button::new(id)
        .label(label)
        .ghost()
        .small()
        .px(tokens::SPACE_4)
        .text_color(color)
        .tooltip(tip)
        .dropdown_menu_with_anchor(Anchor::TopLeft, move |m, _, _| {
            fill(m.max_h(px(420.)).scrollable(true), &entries)
        })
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
    let holder: Div = div().child(row);
    holder
        .id(SharedString::from(format!("menu-at-{key}")))
        .context_menu(move |m, _, _| fill(m, &entries))
        .into_any_element()
}
