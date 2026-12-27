// The list at the left of a window, which goes between the pages of an app.
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::keys;
use crate::kit::{self, Tip, icon};
use crate::press::pressed;
use crate::reveal::{follow_focus, into_view};
use crate::theme::Theme;
use crate::tip::{Cut, tip_if};
use crate::tokens;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

const CONTEXT: &str = "Sidebar";
// The heading of a group that folds, whose arrow shows under the pointer and on the focus from the keyboard.
const HEAD: &str = "sidebar-head";
/// How wide a [`Sidebar`] is by itself.
const WIDTH: Pixels = px(240.);
// A row with only its icon, and the space at both sides of it.
const NARROW: Pixels = px(52.);

/// A row of a [`Sidebar`], which can also be used alone in its foot. A name that is cut shows in full in a tooltip, under the
/// pointer and on the focus from the keyboard.
#[derive(Clone, IntoElement)]
#[must_use]
pub struct SideItem {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    count: Option<usize>,
    on: bool,
    within: Vec<SideItem>,
    click: Option<Click>,
}

impl fmt::Debug for SideItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SideItem")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl SideItem {
    /// A row with this text. Its id is its own in the whole window.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            on: false,
            within: vec![],
            click: None,
        }
    }

    /// A codicon before the text. Give all rows of a group one, or none.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// How many things wait there. 0 shows nothing. A screen reader says it after the text.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n).filter(|n| *n > 0);
        self
    }

    /// Whether this is the page that shows.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// The pages inside this one, in a list under it with a line at their left. Leave them out of a page that does not
    /// show, if the list gets long. They have no pages of their own.
    pub fn within(mut self, items: impl IntoIterator<Item = SideItem>) -> Self {
        self.within = items.into_iter().collect();
        self
    }

    /// What a press does: open the page.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }

    // The row of the page that shows: this one or one inside it.
    fn chosen(&self) -> Option<&SideItem> {
        let within = || self.within.iter().find(|item| item.on);
        if self.on { Some(self) } else { within() }
    }

    // `to` is the page to bring into view as it is drawn, and the scroll that does it.
    fn draw(mut self, narrow: bool, to: Option<&(ElementId, ScrollHandle)>, cx: &App) -> AnyElement {
        let c = Theme::of(cx).c;
        // A narrow list has only this row for the pages inside it.
        let shown = if narrow { self.chosen() } else { Some(&self) };
        let deeper = to.cloned();
        let to = to.filter(|(id, _)| shown.is_some_and(|item| item.id == *id));
        let to = to.map(|(_, scroll)| scroll.clone());
        let on = self.on || (narrow && self.chosen().is_some());
        let within = std::mem::take(&mut self.within);
        let color = if on { c.list_selected_text } else { c.fg_muted };
        let mark = self.icon.map(|name| icon(&name, px(16.), color));
        // Without an icon a narrow row still says what it is.
        let first = (narrow && mark.is_none()).then(|| self.label.chars().take(1).collect::<String>());
        let row = div()
            .id(self.id)
            .role(Role::ListItem)
            .aria_label(kit::counted(&self.label, self.count))
            .aria_selected(on)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_8)
            .h(tokens::H_NAV)
            .px(tokens::SPACE_8)
            .rounded(tokens::R_CONTROL)
            .cursor_pointer()
            .text_size(tokens::TEXT_BODY)
            .map(|d| {
                if on {
                    d.bg(c.list_selected)
                        .text_color(c.list_selected_text)
                        .font_weight(FontWeight::MEDIUM)
                } else {
                    d.text_color(c.fg)
                        .hover(|d| d.bg(c.list_hover).text_color(c.fg_strong))
                        .active(pressed(c.list_hover, &c))
                }
            })
            .children(mark)
            .children(first);
        let row = if narrow {
            row.justify_center().tip(self.label)
        } else {
            let cut = Cut::default();
            let row = row
                .child(kit::name_in(self.label.clone(), &cut).flex_1())
                .children(self.count.map(|n| {
                    div()
                        .flex_none()
                        .text_size(tokens::TEXT_META)
                        .text_color(color)
                        .child(if n > 99 { "99+".to_owned() } else { n.to_string() })
                }));
            tip_if(row, self.label, cut)
        };
        let row = kit::stop_on(row, on, &c, cx).when_some(to, |d, scroll| {
            d.on_prepaint(move |b, window, cx| into_view(&scroll, b, window, cx))
        });
        let row = match self.click {
            Some(click) => row.on_click(move |e, w, cx| click(e, w, cx)).into_any_element(),
            None => row.into_any_element(),
        };
        if narrow || within.is_empty() {
            return row;
        }
        // The line stands under the middle of the icon.
        let inside = div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_2)
            .ml(tokens::SPACE_16 - tokens::LINE)
            .pl(tokens::SPACE_8)
            .border_l_1()
            .border_color(c.border)
            .children(within.into_iter().map(|item| item.draw(false, deeper.as_ref(), cx)));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(tokens::SPACE_2)
            .child(row)
            .child(inside)
            .into_any_element()
    }
}

impl RenderOnce for SideItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.draw(false, None, cx)
    }
}

/// The pages of an app in a list at the left of its window, in groups. Tab enters it at the page that shows, the arrow keys
/// move over the rows and Enter opens one. When another page shows, its group opens and its row scrolls into view.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Sidebar::new("pages", "Pages")
///     .group("Plan", [SideItem::new("trips", "Trips").icon("calendar").on(true), SideItem::new("map", "Map").icon("globe")])
///     .group("Money", [SideItem::new("bills", "Bills").icon("credit-card").count(3)])
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Sidebar {
    id: SharedString,
    label: SharedString,
    head: Vec<AnyElement>,
    foot: Vec<AnyElement>,
    groups: Vec<(SharedString, Vec<SideItem>)>,
    folds: bool,
    narrow: bool,
    width: DefiniteLength,
    scroll: Option<ScrollHandle>,
}

impl fmt::Debug for Sidebar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sidebar")
            .field("id", &self.id)
            .field("groups", &self.groups)
            .field("narrow", &self.narrow)
            .finish_non_exhaustive()
    }
}

impl Sidebar {
    /// An empty list. `label` is what a screen reader calls it.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            head: vec![],
            foot: vec![],
            groups: vec![],
            folds: false,
            narrow: false,
            width: WIDTH.into(),
            scroll: None,
        }
    }

    /// Rows under a heading. An empty title leaves the heading out.
    pub fn group(mut self, title: impl Into<SharedString>, items: impl IntoIterator<Item = SideItem>) -> Self {
        self.groups.push((title.into(), items.into_iter().collect()));
        self
    }

    /// What stays over the rows, such as the app's name and a search field.
    pub fn head(mut self, el: impl IntoElement) -> Self {
        self.head.push(el.into_any_element());
        self
    }

    /// What stays under the rows, such as the account and Settings.
    pub fn foot(mut self, el: impl IntoElement) -> Self {
        self.foot.push(el.into_any_element());
        self
    }

    /// The groups open and close at their heading, and start closed but for the one with the page that shows. For more
    /// than about 20 rows.
    pub fn folds(mut self) -> Self {
        self.folds = true;
        self
    }

    /// Only the icons, with the text in a tooltip under the pointer and on the focus from the keyboard. Head and foot are left out.
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }

    /// Wider or narrower than 240px. In a [`split`](crate::split) it is `relative(1.)`.
    pub fn width(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.width = width.into();
        self
    }

    /// The scroll of its rows, for an app that moves it.
    pub fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let narrow = self.narrow;
        // The groups the user opened or closed, by their heading and how many before them have the same one.
        let turned = window.use_keyed_state(self.id.clone(), cx, |_, _| HashMap::<(SharedString, u64), bool>::new());
        let own = window.use_keyed_state(SharedString::from(format!("{}-scroll", self.id)), cx, |_, _| {
            ScrollHandle::new()
        });
        let scroll = self.scroll.unwrap_or_else(|| own.read(cx).clone());
        // The chosen row of the last frame. Only another one opens its group and scrolls, so the user can close the group
        // and scroll away.
        let last = window.use_keyed_state(SharedString::from(format!("{}-chosen", self.id)), cx, |_, _| None);
        let mut names = HashMap::new();
        let groups = self.groups.into_iter().map(|(title, items)| {
            let n: &mut u64 = names.entry(title.clone()).or_default();
            *n += 1;
            ((title, *n - 1), items)
        });
        let groups: Vec<_> = groups.collect();
        let chosen = groups.iter().find_map(|(name, items)| {
            let item = items.iter().find_map(SideItem::chosen)?;
            Some((name.clone(), item.id.clone()))
        });
        let id = chosen.as_ref().map(|(_, id)| id.clone());
        let fresh = chosen.filter(|_| *last.read(cx) != id);
        last.update(cx, |last, _| *last = id);
        if let Some((name, _)) = &fresh
            && turned.read(cx).get(name) == Some(&false)
        {
            turned.update(cx, |turned, _| turned.remove(name));
        }
        let to = fresh.as_ref().map(|(_, id)| (id.clone(), scroll.clone()));
        let mut rows = div()
            .id("rows")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(tokens::SPACE_2)
            .p(tokens::SPACE_12)
            .when(!self.head.is_empty() && !narrow, |d| d.pt(tokens::SPACE_4))
            .overflow_y_scroll()
            .track_scroll(&scroll);
        for (at, (name, items)) in groups.into_iter().enumerate() {
            let title = name.0.clone();
            let has = items.iter().any(|item| item.chosen().is_some());
            let open = !self.folds || narrow || turned.read(cx).get(&name).copied().unwrap_or(has);
            // A closed group reads as a row, and the name over open rows steps back.
            let (gap, size, color) = if open {
                (tokens::SPACE_12, tokens::TEXT_META, c.fg_muted)
            } else {
                (tokens::SPACE_4, tokens::TEXT_BODY, c.fg)
            };
            if narrow {
                rows = rows.when(at > 0, |d| {
                    d.child(div().flex_none().h(tokens::LINE).my(tokens::SPACE_6).bg(c.border))
                });
            } else if !title.is_empty() {
                let cut = Cut::default();
                let id = ElementId::NamedInteger(format!("{}-{title}", self.id).into(), name.1);
                let by_key = keys::on_row(&id, window, cx);
                let head = div()
                    .id(id)
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(tokens::H_NAV)
                    .px(tokens::SPACE_8)
                    .when(at > 0, |d| d.mt(gap))
                    .rounded(tokens::R_CONTROL)
                    .text_size(size)
                    .text_color(color)
                    .child(kit::name_in(title.clone(), &cut).flex_1());
                let head = tip_if(head, title.clone(), cut);
                rows = rows.child(if self.folds {
                    let turned = turned.clone();
                    let arrow = if open { "chevron-down" } else { "chevron-right" };
                    let head = head
                        .role(Role::Button)
                        .aria_label(title.clone())
                        .aria_expanded(open)
                        .relative()
                        .cursor_pointer()
                        .group(HEAD)
                        .hover(|d| d.bg(c.list_hover))
                        .active(pressed(c.list_hover, &c))
                        .child(
                            div()
                                .flex_none()
                                .opacity(if by_key { 1. } else { 0. })
                                .group_hover(HEAD, |d| d.opacity(1.))
                                .child(icon(arrow, tokens::ICON, c.fg_muted)),
                        );
                    kit::stop(head, &c, cx).on_click(move |_, _, cx| {
                        turned.update(cx, |turned, cx| {
                            turned.insert(name.clone(), !open);
                            cx.notify();
                        });
                    })
                } else {
                    head.into()
                });
            }
            if open {
                rows = rows.children(items.into_iter().map(|item| item.draw(narrow, to.as_ref(), cx)));
            }
        }
        let side = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(self.label)
            .flex()
            .flex_col()
            .flex_none()
            .w(if narrow { NARROW.into() } else { self.width })
            .h_full()
            .bg(c.surf_sidebar)
            .border_r_1()
            .border_color(c.border)
            .when(!narrow && !self.head.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(tokens::SPACE_12)
                        .p(tokens::SPACE_12)
                        .children(self.head),
                )
            })
            .child(follow_focus(rows, &scroll))
            .when(!narrow && !self.foot.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap(tokens::SPACE_8)
                        .p(tokens::SPACE_12)
                        .children(self.foot),
                )
            });
        keys::over(side, CONTEXT, Some(&scroll))
    }
}
