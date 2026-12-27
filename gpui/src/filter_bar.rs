// The filters of a list in a row over it, each of which can be changed where it stands.
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::Selectable;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::hooks::hooks;
use crate::kit::{self, icon};
use crate::menu::Entry;
use crate::press::pressed;
use crate::search_menu::SearchMenu;
use crate::theme::Theme;
use crate::tip::{Cut, tip_if, tip_stop};
use crate::tokens;
use crate::toolbar::toolbar;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

// The most the values of a filter are wide before they are cut.
const MOST_W: Pixels = px(200.);

/// One filter of a [`FilterBar`]: what it looks at, how it compares and with which values.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::Entry;
/// # fn example() -> Filter {
/// let how = vec![Entry::new("is", "", |_, _| ()).on(true), Entry::new("is not", "", |_, _| ())];
/// let trips = vec![Entry::new("Lofoten", "", |_, _| ()).on(true), Entry::new("Copenhagen", "", |_, _| ())];
/// Filter::new("trip", "Trip").icon("hexagon").how("is", how).values("Lofoten", trips)
/// # }
/// ```
#[must_use]
pub struct Filter {
    id: SharedString,
    name: SharedString,
    icon: Option<SharedString>,
    how: Option<(SharedString, Vec<Entry>)>,
    values: Option<(SharedString, Vec<Entry>)>,
    remove: Option<Click>,
}

impl fmt::Debug for Filter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Filter")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("how", &self.how)
            .field("values", &self.values)
            .finish_non_exhaustive()
    }
}

impl Filter {
    /// A filter by what is called `name`.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon: None,
            how: None,
            values: None,
            remove: None,
        }
    }

    /// A codicon before the name.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// How it compares now, such as "is not", and the menu with the other ways.
    pub fn how(mut self, now: impl Into<SharedString>, entries: Vec<Entry>) -> Self {
        self.how = Some((now.into(), entries));
        self
    }

    /// The values it has now, as text, and all it can have. Its menu has a search field and check boxes.
    pub fn values(mut self, now: impl Into<SharedString>, entries: Vec<Entry>) -> Self {
        self.values = Some((now.into(), entries));
        self
    }

    /// Adds a button that takes the filter away.
    pub fn on_remove(mut self, remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.remove = Some(Rc::new(remove));
        self
    }

    fn draw(self, framed: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let s = shape.filter_bar;
        let weight = s.weight.filter(|_| framed);
        let own = |part: &str| ElementId::from(SharedString::from(format!("{}-{part}", self.id)));
        let mut said = self.name.to_string();
        let mut parts = vec![
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(tokens::SPACE_6)
                .px(tokens::SPACE_8)
                .text_color(c.fg_muted)
                .when_some(weight, |d, weight| d.font_weight(weight))
                .children(self.icon.map(|name| icon(&name, tokens::ICON_SMALL, c.fg_muted)))
                .child(self.name.clone())
                .into_any_element(),
        ];
        if let Some((now, entries)) = self.how {
            said = format!("{said} {now}");
            let part = Part::new(own("how"), now, said.clone().into(), c.fg_muted);
            parts.push(
                SearchMenu::new(own("how-menu"), part, entries)
                    .short()
                    .into_any_element(),
            );
        }
        if let Some((now, entries)) = self.values {
            said = format!("{said} {now}");
            let part = Part::new(own("values"), now, said.clone().into(), c.fg_strong).weight(weight);
            let menu = SearchMenu::new(own("values-menu"), part, entries);
            parts.push(menu.placeholder(self.name.clone()).several().into_any_element());
        }
        if let Some(remove) = self.remove {
            let id = own("remove");
            let label = (hooks().strings.remove)(&self.name);
            let cross = segment(div().id(id.clone()), &c)
                .role(Role::Button)
                .aria_label(label.clone())
                .px(tokens::SPACE_6)
                .child(icon("close", tokens::ICON_SMALL, c.fg_muted))
                .on_click(move |e, w, cx| remove(e, w, cx));
            parts.push(tip_stop(cross, &id, Some(label.into()), None, false, window, cx).into_any_element());
        }
        let line = if framed { (s.line)(&c) } else { c.border_card };
        let last = parts.len() - 1;
        let parts = parts.into_iter().enumerate().map(|(i, part)| {
            div()
                .flex()
                .min_w_0()
                .when(i == 0 || i == last, |d| d.flex_none())
                .when(i > 0, |d| d.border_l_1().border_color(line))
                .child(part)
        });
        div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.name)
            .flex()
            .min_w_0()
            .max_w_full()
            .items_center()
            .h(tokens::HEIGHT_SMALL)
            .rounded_full()
            .border_1()
            .border_color(line)
            .when(framed, |d| d.rounded(s.filter_radius).bg(c.field))
            .text_size(tokens::TEXT_META)
            .children(parts)
            .into_any_element()
    }
}

// The look of a part that is pressed.
fn segment(part: Stateful<Div>, c: &crate::Colors) -> Stateful<Div> {
    let focus = c.focus;
    part.flex()
        .min_w_0()
        .items_center()
        .h(tokens::HEIGHT_SMALL - tokens::LINE * 2.)
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_ROW)
        .cursor_pointer()
        .hover(|d| d.bg(c.list_hover))
        .active(pressed(c.list_hover, c))
        .focus_visible(move |d| d.border_color(focus))
}

// The part of a filter that opens a menu.
#[derive(IntoElement)]
struct Part {
    id: ElementId,
    text: SharedString,
    label: SharedString,
    color: Hsla,
    weight: Option<FontWeight>,
    open: bool,
}

impl Part {
    fn new(id: ElementId, text: SharedString, label: SharedString, color: Hsla) -> Self {
        Self {
            id,
            text,
            label,
            color,
            weight: None,
            open: false,
        }
    }

    fn weight(mut self, weight: Option<FontWeight>) -> Self {
        self.weight = weight;
        self
    }
}

impl Selectable for Part {
    fn selected(self, _: bool) -> Self {
        self
    }

    fn is_selected(&self) -> bool {
        false
    }

    fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    fn is_open(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Part {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let cut = Cut::default();
        let part = segment(div().id(self.id.clone()), &c)
            .role(Role::Button)
            .aria_label(self.label)
            .aria_expanded(self.open)
            .max_w(MOST_W)
            .px(tokens::SPACE_8)
            .text_color(self.color)
            .when_some(self.weight, |d, weight| d.font_weight(weight))
            .when(self.open, |d| d.bg(c.list_hover))
            .child(kit::name_in(self.text.clone(), &cut));
        let part = tip_stop(part, &self.id, None, None, false, window, cx);
        tip_if(part, self.text, cut)
    }
}

/// The filters of a list in a row over it. Each can be changed or taken away where it stands, and a button adds another.
/// Draw it while a filter is on. Tab goes in and out of it, and ← and → move between its parts.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::menu::Entry;
/// # fn example(filter: Filter) -> impl IntoElement {
/// FilterBar::new("filters", "Filters")
///     .filter(filter)
///     .offer(vec![Entry::new("Status", "mark-half", |_, _| println!("status"))])
///     .on_clear(|_, _, _| println!("cleared"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct FilterBar {
    id: SharedString,
    label: SharedString,
    filters: Vec<Filter>,
    add: Vec<Entry>,
    clear: Option<Click>,
    framed: bool,
}

impl fmt::Debug for FilterBar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilterBar")
            .field("id", &self.id)
            .field("filters", &self.filters)
            .finish_non_exhaustive()
    }
}

impl FilterBar {
    /// An empty row. `label` is what a screen reader calls it.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            filters: vec![],
            add: vec![],
            clear: None,
            framed: false,
        }
    }

    /// One more filter that is on.
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// What can still be filtered by, in the menu of a button after the filters.
    pub fn offer(mut self, entries: Vec<Entry>) -> Self {
        self.add = entries;
        self
    }

    /// Adds a button at the end that takes all filters away.
    pub fn on_clear(mut self, clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.clear = Some(Rc::new(clear));
        self
    }

    /// Puts the row in a box of its own, so that it stands out from the list under it.
    pub fn framed(mut self) -> Self {
        self.framed = true;
        self
    }
}

impl RenderOnce for FilterBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let s = shape.filter_bar;
        let strings = hooks().strings;
        let own = |part: &str| ElementId::from(SharedString::from(format!("{}-{part}", self.id)));
        let add = (!self.add.is_empty()).then(|| {
            let button = IconButton::new(own("add"), strings.add_filter, "add");
            SearchMenu::new(own("add-menu"), button, self.add)
        });
        let clear = self.clear.map(|clear| {
            Button::new(own("clear"), strings.clear)
                .quiet()
                .on_click(move |e, w, cx| clear(e, w, cx))
        });
        let filters: Vec<_> = self
            .filters
            .into_iter()
            .map(|f| f.draw(self.framed, window, cx))
            .collect();
        let bar = toolbar(self.id.clone(), self.label, &c);
        let bar = if self.framed {
            bar.min_h(s.height)
                .px(s.inset)
                .py(tokens::SPACE_6)
                .gap(tokens::SPACE_8)
                .rounded(tokens::R_CONTROL)
                .bg((s.ground)(&c))
                .border_1()
        } else {
            bar.p_0().min_h(tokens::H_CONTROL).bg(transparent_black()).border_b_0()
        };
        bar.children(filters)
            .children(add)
            .child(div().flex_1())
            .children(clear)
    }
}
