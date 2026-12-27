// Buttons and links with all their states. The functions of `kit` draw the same buttons without them.
use std::fmt;
use std::rc::Rc;

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::Selectable;
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::kit::{icon, ring_inside};
use crate::mark::Spinner;
use crate::menu::Entry;
use crate::menu_keys::{MenuKeys, Shape};
use crate::press::{pressed, pressed_filled};
use crate::theme::Theme;
use crate::tip::{tip_now, tip_stop};
use crate::tokens;

pub(crate) fn faded(color: Hsla, off: bool) -> Hsla {
    if off { color.opacity(tokens::OFF) } else { color }
}

// Lets a test of an app find the button by its id too. It draws nothing.
fn by_id(id: &ElementId) -> Div {
    let id = id.to_string();
    div().absolute().inset_0().debug_selector(move || id)
}

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Secondary,
    Primary,
    Danger,
    Quiet,
}

/// A button with a text: bordered, or `primary`, `danger` or `quiet`. Tab reaches it, and Enter and Space press it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Button::new("save", "Save")
///     .primary()
///     .icon("check")
///     .on_click(|_, _, _| println!("saved"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Button {
    pub(crate) id: ElementId,
    pub(crate) label: SharedString,
    kind: Kind,
    icon: Option<SharedString>,
    tip: Option<SharedString>,
    disabled: bool,
    loading: bool,
    open: bool,
    // Whether what it opens is open, for one that opens something.
    expanded: Option<bool>,
    click: Option<Click>,
    others: Vec<Entry>,
    wide: bool,
    round: bool,
    // What the whole button opens, from which of its corners.
    menu: Option<(Vec<Entry>, Anchor)>,
    note: Option<SharedString>,
    back: Option<FocusHandle>,
    focus: Option<FocusHandle>,
}

impl fmt::Debug for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Button")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

impl Button {
    /// A bordered button for a secondary action.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Secondary,
            icon: None,
            tip: None,
            disabled: false,
            loading: false,
            open: false,
            expanded: None,
            click: None,
            others: vec![],
            wide: false,
            round: false,
            menu: None,
            note: None,
            back: None,
            focus: None,
        }
    }

    /// Filled: the one main action of a page or dialog.
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    /// Filled in red: it deletes or drops something.
    pub fn danger(mut self) -> Self {
        self.kind = Kind::Danger;
        self
    }

    /// Without a border, for headers and rows.
    pub fn quiet(mut self) -> Self {
        self.kind = Kind::Quiet;
        self
    }

    /// A codicon before the text, by its name.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Text in a tooltip, under the pointer and on the focus from the keyboard. Tab reaches a disabled button that has one,
    /// so say there why it is disabled.
    pub fn tip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Cannot be pressed now. Tab passes it, unless it has a `tip`. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Works on what was asked: it shows a turning ring, cannot be pressed again and keeps the
    /// focus.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// What a press does.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }

    /// Splits the button: a part with an arrow at its end opens other ways to do the same.
    pub fn others(mut self, entries: Vec<Entry>) -> Self {
        self.others = entries;
        self
    }

    /// As wide as what it is in, for the main action of a narrow pane.
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// With round ends, for a page whose tabs and chips are round too. Give all buttons of the page the same ends.
    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }

    /// A press opens a menu under the button instead. An arrow at its end says so.
    ///
    /// ```
    /// # use gpui_kit::*;
    /// # use tilework_gpui::*;
    /// use tilework_gpui::menu::Entry;
    /// # fn example() -> impl IntoElement {
    /// Button::new("add", "Add")
    ///     .icon("add")
    ///     .menu(vec![Entry::new("From a file", "file", |_, _| println!("file"))])
    /// # }
    /// ```
    pub fn menu(mut self, entries: Vec<Entry>) -> Self {
        self.menu = Some((entries, Anchor::TopLeft));
        self
    }

    /// The same with the menu over the button, for one at the foot of the window.
    pub fn menu_above(mut self, entries: Vec<Entry>) -> Self {
        self.menu = Some((entries, Anchor::BottomLeft));
        self
    }

    /// What has the focus once the menu closes, such as the field that the button belongs to. Else the button keeps it.
    pub fn back_to(mut self, field: &FocusHandle) -> Self {
        self.back = Some(field.clone());
        self
    }

    /// Muted text after the label, such as the setting that goes with it.
    pub fn note(mut self, text: impl Into<SharedString>) -> Self {
        self.note = Some(text.into()).filter(|text| !text.is_empty());
        self
    }

    /// Follows the focus with a handle of yours, to move the focus to the button with it.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }
}

impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }

    fn open(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    fn is_open(&self) -> bool {
        self.expanded == Some(true)
    }
}

impl Button {
    // The button, and the part with the arrow of one that is split.
    fn parts(self, window: &mut Window, cx: &mut App) -> (impl Element + use<>, Option<AnyElement>) {
        let still = self.disabled || self.loading;
        let (main, arrow) = self.drawn(window, cx);
        (main.base.a11y_disabled(still), arrow)
    }

    // The button with its menu.
    fn opens(mut self, window: &mut Window, cx: &mut App) -> AnyElement {
        let (entries, anchor) = self.menu.clone().unwrap_or((vec![], Anchor::TopLeft));
        let own = window.use_keyed_state(ElementId::from((self.id.clone(), "opens")), cx, |_, cx| {
            cx.focus_handle()
        });
        let focus = self.focus.get_or_insert_with(|| own.read(cx).clone()).clone();
        let keys = MenuKeys::new(self.id.clone(), Rc::new(entries), Shape::scrolls(), window, cx);
        let (build, back, wide) = (keys.clone(), self.back.clone(), self.wide);
        let (main, _) = self.drawn(window, cx);
        let main = main.dropdown_menu_with_anchor(anchor, move |m, window, cx| {
            let m = back.iter().fold(m, |m, field| m.action_context(field.clone()));
            build.build(m, window, cx)
        });
        let around = keys.on(div(), Some(focus)).flex().flex_none().max_w_full();
        let around = around.when(wide, |d| d.w_full());
        around.child(main).into_any_element()
    }

    fn drawn(self, window: &mut Window, cx: &mut App) -> (Opener, Option<AnyElement>) {
        let c = Theme::of(cx).c;
        let still = self.disabled || self.loading;
        let (fill, line, text, hover) = match self.kind {
            Kind::Secondary => (c.field, c.border_strong, c.fg_strong, c.list_hover),
            Kind::Primary => (c.primary, c.primary, c.on_primary, c.primary.opacity(0.9)),
            Kind::Danger => (c.err_fill, c.err_fill, c.on_err_fill, c.err_fill.opacity(0.9)),
            Kind::Quiet => (transparent_black(), transparent_black(), c.fg, c.list_hover),
        };
        let icon_color = if self.kind == Kind::Quiet { c.fg_muted } else { text };
        // Fades the colours one by one. An opacity on the button would fade its ring too.
        let [fill, line, text, icon_color] = [fill, line, text, icon_color].map(|color| faded(color, self.disabled));
        let filled = matches!(self.kind, Kind::Primary | Kind::Danger);
        let ring = move |d: StyleRefinement| {
            // The text of a disabled one is too weak for a ring.
            if filled && !self.disabled {
                ring_inside(fill, text)(d)
            } else {
                d.border_color(c.focus)
            }
        };
        let press = move |d: StyleRefinement| {
            if filled {
                pressed_filled(fill, text, &c)(d)
            } else {
                pressed(hover, &c)(d)
            }
        };
        let lead = if self.loading {
            Some(Spinner::new().color(icon_color).into_any_element())
        } else {
            self.icon
                .map(|name| icon(&name, tokens::ICON, icon_color).into_any_element())
        };
        let split = !self.others.is_empty();
        let corner = if self.round {
            tokens::RADIUS_PILL
        } else {
            tokens::R_CONTROL
        };
        let main = div()
            .id(self.id.clone())
            .debug_selector({
                let label = self.label.clone();
                move || label.into()
            })
            .role(Role::Button)
            .aria_label(self.label.clone())
            .relative()
            .child(by_id(&self.id))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(tokens::SPACE_6)
            .h(tokens::H_CONTROL)
            .max_w_full()
            .when(self.wide, |d| d.flex_1().min_w_0())
            .px(tokens::SPACE_12)
            .rounded(corner)
            .when(split, |d| d.rounded_r_none())
            .border_1()
            .border_color(line)
            .bg(if self.open || self.expanded == Some(true) {
                hover
            } else {
                fill
            })
            .text_size(tokens::TEXT_SMALL)
            .text_color(text)
            .when(filled, |d| d.font_weight(FontWeight::MEDIUM))
            .children(lead)
            .child(div().min_w_0().truncate().child(self.label))
            .children(self.note.map(|note| {
                let color = if filled { text } else { faded(c.fg_muted, self.disabled) };
                div().flex_none().text_color(color).child(note)
            }))
            .when(self.menu.is_some(), |d| {
                d.child(icon("chevron-down", tokens::ICON_SMALL, icon_color))
            })
            .when_some(self.tip.clone(), |d, tip| d.aria_description(tip))
            .when_some(self.expanded, |d, open| d.aria_expanded(open))
            .focus_visible(ring)
            .when(!still, |d| {
                d.cursor_pointer()
                    .hover(move |d| d.bg(hover))
                    .active(press)
                    .when_some(self.click, |d, click| d.on_click(move |e, w, cx| click(e, w, cx)))
            });
        // A loading one keeps the focus, so that the keys go on from it. A disabled one has it to say its reason.
        let passed = self.disabled && self.tip.is_none();
        let own = window.use_keyed_state(ElementId::from((self.id.clone(), "focus")), cx, |_, cx| {
            cx.focus_handle()
        });
        let focus = self.focus.unwrap_or_else(|| own.read(cx).clone());
        let main = tip_stop(main, &self.id, self.tip, Some(focus), passed, window, cx);
        let main = Opener {
            base: main,
            hover,
            still,
            open: false,
        };
        if !split {
            return (main, None);
        }
        let focus = window.use_keyed_state(ElementId::from((self.id.clone(), "others")), cx, |_, cx| {
            cx.focus_handle()
        });
        let focus = focus.read(cx).clone();
        let arrow = Opener {
            base: div()
                .id("others")
                .role(Role::Button)
                .aria_label(hooks().strings.more)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(tokens::H_CONTROL)
                .rounded(corner)
                .rounded_l_none()
                .border_1()
                .border_color(line)
                .bg(fill)
                .child(icon("chevron-down", tokens::ICON_SMALL, icon_color))
                .focus_visible(ring)
                // As `tip_stop` does.
                .when(!still || focus.is_focused(window), |d| {
                    d.track_focus(&focus.clone().tab_index(0).tab_stop(!still))
                })
                .when(!still, |d| d.cursor_pointer().hover(move |d| d.bg(hover)).active(press)),
            hover,
            still,
            open: false,
        };
        let keys = MenuKeys::new(self.id, Rc::new(self.others), Shape::default(), window, cx);
        let build = keys.clone();
        let arrow = if still {
            arrow.into_any_element()
        } else {
            arrow
                .dropdown_menu_with_anchor(Anchor::TopRight, move |m, window, cx| build.build(m, window, cx))
                .into_any_element()
        };
        // The page shows between two filled parts. Two borders lie on each other.
        let arrow = keys
            .on(div(), Some(focus))
            .flex_none()
            .ml(if filled { tokens::LINE } else { -tokens::LINE })
            .child(arrow);
        (main, Some(arrow.into_any_element()))
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.menu.is_some() && !self.disabled && !self.loading {
            return self.opens(window, cx);
        }
        let wide = self.wide;
        let id = ElementId::from((self.id.clone(), "split"));
        let (main, arrow) = self.parts(window, cx);
        let Some(arrow) = arrow else {
            // Its width counts in a column too.
            let main = main.into_any_element();
            return if wide {
                div().flex().w_full().child(main).into_any_element()
            } else {
                main
            };
        };
        div()
            .id(id)
            .when(wide, |d| d.w_full())
            .flex()
            .flex_none()
            .max_w_full()
            .child(main)
            .child(arrow)
            .into_any_element()
    }
}

// What opens a menu: a button, or the part at the end of a split one.
#[derive(IntoElement)]
struct Opener {
    base: Stateful<Div>,
    hover: Hsla,
    still: bool,
    open: bool,
}

impl Styled for Opener {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for Opener {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

impl Selectable for Opener {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }
}

impl DropdownMenu for Opener {}

impl RenderOnce for Opener {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.base
            .aria_expanded(self.open)
            .when(self.open, |d| d.bg(self.hover))
            .a11y_disabled(self.still)
    }
}

/// A button with only an icon. Its label is what a screen reader says, and the tooltip unless it has a `tip`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// IconButton::new("new", "New note", "add").on_click(|_, _, _| println!("new"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct IconButton {
    id: ElementId,
    pub(crate) label: SharedString,
    icon: SharedString,
    tip: Option<SharedString>,
    on: Option<bool>,
    disabled: bool,
    open: bool,
    // Whether what it opens is open, for one that opens something.
    expanded: Option<bool>,
    // What a press just did.
    did: Option<SharedString>,
    round: bool,
    small: bool,
    plain: bool,
    click: Option<Click>,
    focus: Option<FocusHandle>,
}

impl fmt::Debug for IconButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IconButton")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl IconButton {
    /// A button that shows the codicon `icon`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into(),
            tip: None,
            on: None,
            disabled: false,
            open: false,
            expanded: None,
            did: None,
            round: false,
            small: false,
            plain: false,
            click: None,
            focus: None,
        }
    }

    /// Makes it a toggle, filled while it is on.
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// A circle with a line around it, beside round tabs and buttons.
    pub fn round(mut self) -> Self {
        self.round = true;
        self
    }

    /// Text in the tooltip in place of the label. Tab reaches a disabled button that has one, so say there why it is disabled.
    pub fn tip(mut self, text: impl Into<SharedString>) -> Self {
        self.tip = Some(text.into());
        self
    }

    /// Cannot be pressed now. Tab passes it, unless it has a `tip`. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a press does.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }

    // A circle without a line, for the end of a line that is not much higher than it.
    pub(crate) fn small(mut self) -> Self {
        self.small = true;
        self
    }

    // A circle without a line, between round buttons that have one.
    pub(crate) fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    // Follows the focus with a handle of the caller.
    pub(crate) fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    // Shows a check in place of the icon, with what a press did in the tooltip.
    pub(crate) fn did(mut self, text: Option<SharedString>) -> Self {
        self.did = text;
        self
    }
}

impl Selectable for IconButton {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }

    fn open(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    fn is_open(&self) -> bool {
        self.expanded == Some(true)
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let lit = self.on == Some(true) || self.open || self.expanded == Some(true);
        let color = faded(if lit { c.fg_strong } else { c.fg_muted }, self.disabled);
        let (sign, color) = match self.did {
            Some(_) => ("check", c.ok),
            None => (&*self.icon, color),
        };
        let passed = self.disabled && self.tip.is_none();
        let button = div()
            .id(self.id.clone())
            .debug_selector({
                let label = self.label.clone();
                move || label.into()
            })
            .role(Role::Button)
            .aria_label(self.label.clone())
            .relative()
            .child(by_id(&self.id))
            .when_some(self.tip.clone(), |d, tip| d.aria_description(tip))
            .when_some(self.on, |d, on| d.aria_toggled(on.into()))
            .when_some(self.expanded, |d, open| d.aria_expanded(open))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(if self.small {
                tokens::HEIGHT_SMALL
            } else {
                tokens::H_CONTROL
            })
            .rounded(if self.round || self.small || self.plain {
                tokens::RADIUS_PILL
            } else {
                tokens::R_CONTROL
            })
            .border_1()
            .border_color(if self.round { c.border } else { transparent_black() })
            .when(lit, |d| d.bg(faded(c.list_selected, self.disabled)))
            .child(icon(sign, tokens::ICON, color))
            .focus_visible(move |d| d.border_color(c.focus))
            .when(!self.disabled, |d| {
                d.cursor_pointer()
                    .hover(move |d| d.bg(c.list_hover))
                    .active(pressed(c.list_hover, &c))
                    .when_some(self.click, |d, click| d.on_click(move |e, w, cx| click(e, w, cx)))
            });
        let tip = self.did.is_none().then(|| self.tip.unwrap_or(self.label));
        let button = tip_stop(button, &self.id, tip, self.focus, passed, window, cx);
        match self.did {
            Some(text) => tip_now(button, text),
            None => button,
        }
        .a11y_disabled(self.disabled)
    }
}

/// Text that goes somewhere: a page of the app with `on_click`, or a web page with `url`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Link::new("docs", "Documentation").url("https://docs.rs/tilework-gpui")
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Link {
    id: ElementId,
    label: SharedString,
    url: Option<SharedString>,
    disabled: bool,
    click: Option<Click>,
}

impl fmt::Debug for Link {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Link")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

impl Link {
    /// A link with this text.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            url: None,
            disabled: false,
            click: None,
        }
    }

    /// Opens this address in the browser, and shows an arrow that says so.
    pub fn url(mut self, url: impl Into<SharedString>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Goes nowhere now. Tab passes it. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a press does, before the address opens.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (url, click) = (self.url, self.click);
        let color = faded(c.accent, self.disabled);
        let link = div()
            .id(self.id.clone())
            .role(Role::Link)
            .aria_label(self.label.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_4)
            .max_w_full()
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(transparent_black())
            .text_color(color)
            .child(div().min_w_0().truncate().child(self.label))
            .when(url.is_some(), |d| {
                d.child(icon("link-external", tokens::ICON_SMALL, color))
            })
            .focus_visible(move |d| d.border_color(c.focus))
            .when(!self.disabled, |d| {
                d.cursor_pointer().hover(|d| d.underline()).on_click(move |e, w, cx| {
                    if let Some(click) = &click {
                        click(e, w, cx);
                    }
                    if let Some(url) = &url {
                        cx.open_url(url);
                    }
                })
            });
        tip_stop(link, &self.id, None, None, self.disabled, window, cx).a11y_disabled(self.disabled)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::accesskit::Node;
    use gpui_kit::prelude::*;
    use gpui_kit::{App, Context, Element, Render, Role, TestAppContext, Window, div};

    use super::{Button, IconButton};

    // Keeps what a screen reader gets of the buttons: that they are disabled, and why.
    #[derive(Default)]
    struct Page(Vec<(bool, Option<String>)>);

    fn told(button: &impl Element) -> (bool, Option<String>) {
        let mut node = Node::new(Role::Button);
        button.write_a11y_info(&mut node);
        (node.is_disabled(), node.description().map(str::to_owned))
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let cx: &mut App = cx;
            let button = Button::new("book", "Book");
            let icon = IconButton::new("undo", "Undo", "discard");
            self.0 = vec![
                told(&button.clone().parts(window, cx).0),
                told(&button.clone().disabled(true).parts(window, cx).0),
                told(&button.disabled(true).tip("Choose the dates first").parts(window, cx).0),
                told(&icon.clone().render(window, cx).into_element()),
                told(&icon.clone().disabled(true).render(window, cx).into_element()),
                told(
                    &icon
                        .disabled(true)
                        .tip("Nothing to undo")
                        .render(window, cx)
                        .into_element(),
                ),
            ];
            div()
        }
    }

    #[gpui_kit::test]
    fn a_screen_reader_is_told_that_a_button_is_disabled_and_why(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, _| Page::default());
        let why = |text: &str| (true, Some(text.to_owned()));
        let told = page.read_with(cx, |p, _| p.0.clone());
        let (on, off) = ((false, None), (true, None));
        assert_eq!(told[..3], [on.clone(), off.clone(), why("Choose the dates first")]);
        assert_eq!(told[3..], [on, off, why("Nothing to undo")]);
    }
}
