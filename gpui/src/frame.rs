// The frame of a window: its bar, open documents, panes and the line at its foot.
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::accesskit::Orientation;
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::component::TitleBar;
use gpui_kit::component::resizable::{
    ResizableState, h_resizable, resizable_panel, resize_handle_appearance, v_resizable,
};
use gpui_kit::component::text::{TextView, TextViewStyle};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::IconButton;
use crate::choice::{Choice, step};
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::keys;
use crate::kit::{cut_first, full, icon, line_width, name_in, tab_stop};
use crate::menu::Entry;
use crate::press::pressed;
use crate::reveal::{TabRow, placed};
use crate::said::{said, say_now, tell};
use crate::theme::Theme;
use crate::tip::{Cut, tip_keys, tip_row};
use crate::tokens;

type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;
type Resized = Rc<dyn Fn(&Pixels, &mut Window, &mut App)>;

/// The bar at the top of a window that draws its own: it moves the window, keeps room for the system's window buttons
/// and draws them where the system does not. Open the window with gpui-kit's `TitleBar::window_options()`. Children
/// go after the title, which is cut before them and then shows in full in a tooltip.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// window_bar("Trips", c).child(IconButton::new("find", "Search", "search"))
/// # }
/// ```
pub fn window_bar(title: impl Into<SharedString>, c: &Colors) -> TitleBar {
    TitleBar::new()
        .bg(c.surf_chrome)
        .border_color(c.border)
        .pr(tokens::SPACE_8)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(tokens::TEXT_SMALL)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c.fg_strong)
                .child(cut_first(title.into())),
        )
}

/// The line at the foot of a window: what is true of the whole of it now, in a few words. Its children are
/// [`status_item`]s. In a narrow window the longest is cut first.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// status_bar(c)
///     .child(status_item("saved", "Saved", "check", c))
///     .child(div().flex_1())
///     .child(status_item("zoom", "100%", "", c))
/// # }
/// ```
pub fn status_bar(c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_4)
        .h(tokens::H_TREE)
        .px(tokens::SPACE_8)
        .bg(c.surf_chrome)
        .border_t_1()
        .border_color(c.border)
        .text_size(tokens::TEXT_META)
        .text_color(c.fg_muted)
}

type Opened = Rc<dyn Fn(&mut Window, &mut App)>;

/// A word in the [`status_bar`], made with [`status_item`].
#[derive(IntoElement)]
#[must_use]
pub struct StatusItem {
    id: ElementId,
    icon: SharedString,
    label: SharedString,
    icon_only: bool,
    menu: Option<Vec<Entry>>,
    opened: Option<Opened>,
    item: Stateful<Div>,
    pressed: bool,
    tell: bool,
}

impl fmt::Debug for StatusItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StatusItem")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

/// A word in the [`status_bar`], after a codicon when `icon_name` is not empty. Add an `on_click` when it leads somewhere:
/// then Tab reaches it, and Enter or Space presses it. It shows in full in a tooltip where it is cut.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// status_item("sync", "3 to send", "sync", c).on_click(|_, _, _| println!("show them"))
/// # }
/// ```
pub fn status_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    c: &Colors,
) -> StatusItem {
    let (id, label) = (id.into(), label.into());
    let item = div()
        .id(id.clone())
        .flex()
        .flex_shrink(shrink(&label))
        .items_center()
        .gap(tokens::SPACE_4)
        // The border is for the ring of the focus.
        .px(tokens::SPACE_4 - tokens::LINE)
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_ROW)
        .when(!icon_name.is_empty(), |d| {
            d.child(icon(icon_name, tokens::ICON_SMALL, c.fg_muted))
        });
    StatusItem {
        id,
        icon: icon_name.to_owned().into(),
        label,
        icon_only: false,
        menu: None,
        opened: None,
        item,
        pressed: false,
        tell: false,
    }
}

// The least room for an item that is cut.
const ITEM_W: Pixels = px(32.);

// How much of the missing room an item gives. Each letter more makes it so much larger that the longest item gives nearly
// all, down to `ITEM_W`, and only then the next one.
fn shrink(label: &str) -> f32 {
    let letters = label.chars().count().clamp(4, 16) - 4;
    std::iter::repeat_n(500., letters).product()
}

impl StatusItem {
    /// What a press does.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.pressed = true;
        self.item = self.item.on_click(click);
        self
    }

    /// Opens a menu over the bar in place of a press. While it is open, it shows the entries that the bar was drawn with last.
    pub fn menu(mut self, entries: Vec<Entry>) -> Self {
        self.menu = Some(entries);
        self
    }

    /// Runs as its menu opens, to ask for news.
    pub fn on_open(mut self, opened: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.opened = Some(Rc::new(opened));
        self
    }

    /// Shows only the icon of an item with a menu. The text is its tooltip and the name over the menu.
    pub fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    /// Has a screen reader say the text when it changes, once it stays the same for a moment. Without it a change is
    /// silent, which suits a clock or a zoom.
    pub fn tell(mut self) -> Self {
        self.tell = true;
        self
    }
}

impl Styled for StatusItem {
    fn style(&mut self) -> &mut StyleRefinement {
        self.item.style()
    }
}

impl InteractiveElement for StatusItem {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.item.interactivity()
    }
}

impl StatefulInteractiveElement for StatusItem {}

impl RenderOnce for StatusItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let Self {
            id,
            icon,
            label,
            icon_only,
            menu,
            opened,
            mut item,
            pressed: pressable,
            tell: tells,
        } = self;
        if let Some(entries) = menu {
            return crate::menu::status(id, (icon, label), icon_only, entries, opened, &c).into_any_element();
        }
        let least = line_width(label.replace('\n', " ").into(), tokens::TEXT_META, window) + tokens::SPACE_4 * 2.;
        let own = &mut item.style().min_size.width;
        *own = own.or(Some(least.ceil().min(ITEM_W).into()));
        let item = item.when(tells, |d| d.child(tell("tell", label.clone())));
        if !pressable {
            let text = div().min_w_0().truncate().child(said(label.clone()));
            return item.child(text.child(full(label))).into_any_element();
        }
        let cut = Cut::default();
        let item = item
            .role(Role::Button)
            .aria_label(label.clone())
            .cursor_pointer()
            .hover(|d| d.bg(c.list_hover).text_color(c.fg_strong))
            .active(pressed(c.list_hover, &c))
            .child(name_in(label.clone(), &cut).child(full(label.clone())));
        tab_stop(tip_keys(item, label, cut), &c).into_any_element()
    }
}

/// Two panes with a line between them that the user moves. Made with [`split`].
#[derive(IntoElement)]
#[must_use]
pub struct Split {
    id: ElementId,
    pane: AnyElement,
    rest: AnyElement,
    size: Pixels,
    least: Pixels,
    most: Pixels,
    last: bool,
    down: bool,
    done: Option<Resized>,
}

impl fmt::Debug for Split {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Split")
            .field("id", &self.id)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

/// `pane` beside `rest`, with a line between them that the user drags. Tab reaches the line, and the arrow keys along its
/// way move it. Home makes the pane as small as it goes, and End as large. The pane keeps its size when the window grows,
/// and the rest takes the room.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// split("panes", "The list", "The trip").size(px(260.)).within(px(180.), px(400.))
/// # }
/// ```
pub fn split(id: impl Into<ElementId>, pane: impl IntoElement, rest: impl IntoElement) -> Split {
    Split {
        id: id.into(),
        pane: pane.into_any_element(),
        rest: rest.into_any_element(),
        size: px(240.),
        least: px(160.),
        most: px(480.),
        last: false,
        down: false,
        done: None,
    }
}

impl Split {
    /// How big the pane is at first: 240px without it.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// The smallest and largest the user can make the pane.
    pub fn within(mut self, least: Pixels, most: Pixels) -> Self {
        self.least = least;
        self.most = most;
        self
    }

    /// The pane is at the right, or at the foot with `down`: for details of what the rest shows.
    pub fn at_end(mut self) -> Self {
        self.last = true;
        self
    }

    /// One pane is above the other.
    pub fn down(mut self) -> Self {
        self.down = true;
        self
    }

    /// Runs after a drag or a key with the new size of the pane, to keep it for the next start.
    pub fn on_resize(mut self, done: impl Fn(&Pixels, &mut Window, &mut App) + 'static) -> Self {
        self.done = Some(Rc::new(done));
        self
    }
}

// How far an arrow key moves the line.
const LINE_STEP: Pixels = tokens::SPACE_16;

impl RenderOnce for Split {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            least,
            most,
            last,
            down,
            done,
            ..
        } = self;
        let focus = window.use_keyed_state((self.id.clone(), "line"), cx, |_, cx| {
            cx.focus_handle().tab_index(0).tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let state = window.use_keyed_state((self.id.clone(), "panes"), cx, |_, _| ResizableState::default());
        let at = usize::from(last);
        let first = self.size;
        // Before the first frame the panes have no size yet.
        let size = move |state: &Entity<ResizableState>, cx: &App| {
            let state = state.read(cx);
            let laid = state.container_size() > px(0.);
            let size = state.sizes().get(at).copied().filter(|_| laid);
            size.unwrap_or(first).max(least).min(most)
        };
        let now = size(&state, cx);
        let (moved, resized) = (state.clone(), done.clone());
        // Before what stands after the line, so Tab comes to it between the two panes.
        let line = placed(div(), None)
            .id("line")
            .role(Role::Splitter)
            .aria_label(hooks().strings.resize)
            .aria_orientation(if down {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            })
            .aria_numeric_value(f64::from(now))
            .aria_min_numeric_value(f64::from(least))
            .aria_max_numeric_value(f64::from(most))
            .aria_numeric_value_step(f64::from(LINE_STEP))
            .track_focus(&focus)
            .key_context(keys::ARROWS)
            .absolute()
            .top_0()
            .left_0()
            .map(|d| {
                if down {
                    d.w_full().h(tokens::LINE)
                } else {
                    d.h_full().w(tokens::LINE)
                }
            })
            .on_key_down(move |e, window, cx| {
                if e.keystroke.modifiers.modified() {
                    return;
                }
                let before = size(&moved, cx);
                // Towards the end of the window, which makes a pane at that end smaller.
                let step = if last { -LINE_STEP } else { LINE_STEP };
                let to = match (e.keystroke.key.as_str(), down) {
                    ("right", false) | ("down", true) => before + step,
                    ("left", false) | ("up", true) => before - step,
                    ("home", _) => least,
                    ("end", _) => most,
                    _ => return,
                };
                cx.stop_propagation();
                moved.update(cx, |state, cx| {
                    state.resize_panel(at, to.max(least).min(most), window, cx);
                });
                let after = size(&moved, cx);
                if let Some(done) = resized.as_ref().filter(|_| after != before) {
                    done(&after, window, cx);
                }
            });
        let color = Theme::of(cx).c.focus;
        let plain = resize_handle_appearance();
        let group = if down {
            v_resizable(self.id)
        } else {
            h_resizable(self.id)
        };
        let group = group
            .with_state(&state)
            .with_handle_appearance(Rc::new(move |handle, window, cx| {
                if !(focus.is_focused(window) && window.last_input_was_keyboard()) {
                    return plain(handle, window, cx);
                }
                let ring = div().flex_none().bg(color);
                Some(if down {
                    ring.w_full().h(tokens::SPACE_2).into_any_element()
                } else {
                    ring.h_full().w(tokens::SPACE_2).into_any_element()
                })
            }));
        let pane = resizable_panel().size(self.size).size_range(least..most).fixed();
        let group = if last {
            group
                .child(resizable_panel().child(self.rest))
                .child(pane.child(line).child(self.pane))
        } else {
            group
                .child(pane.child(self.pane))
                .child(resizable_panel().child(line).child(self.rest))
        };
        match done {
            Some(done) => group.on_resize(move |state, window, cx| {
                let size = state.read(cx).sizes().get(at).copied();
                if let Some(size) = size {
                    done(&size, window, cx);
                }
            }),
            None => group,
        }
    }
}

/// A document that is open, in [`DocTabs`]. A name that is cut shows in full in a tooltip, under the pointer and on the focus
/// from the keyboard.
#[derive(Clone, Debug)]
#[must_use]
pub struct DocTab {
    label: SharedString,
    icon: Option<SharedString>,
    unsaved: bool,
}

impl DocTab {
    /// A tab with the name of its document.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            unsaved: false,
        }
    }

    /// A codicon before the name.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }

    /// Whether it has changes that are not saved: a dot takes the place of its close button until the pointer is over it,
    /// and a screen reader says it.
    pub fn unsaved(mut self, unsaved: bool) -> Self {
        self.unsaved = unsaved;
        self
    }
}

/// The documents that are open, in tabs that can be closed. A middle click closes one too, and the Delete key the one that
/// shows. More than fit scroll sideways, also with a plain wheel. For the parts of one page take
/// [`Choices::tabs`](crate::Choices::tabs).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// DocTabs::new("open", "Open trips", [DocTab::new("Oslo"), DocTab::new("Bergen").unsaved(true)], 0)
///     .on_pick(|at, _, _| println!("show {at}"))
///     .on_close(|at, _, _| println!("close {at}"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct DocTabs {
    id: ElementId,
    label: SharedString,
    tabs: Vec<DocTab>,
    at: usize,
    pick: Option<Pick>,
    close: Option<Pick>,
}

impl fmt::Debug for DocTabs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocTabs")
            .field("id", &self.id)
            .field("tabs", &self.tabs)
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

impl DocTabs {
    /// Tabs of which the one at `at` shows. `label` is what a screen reader calls them.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        tabs: impl IntoIterator<Item = DocTab>,
        at: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tabs: tabs.into_iter().collect(),
            at,
            pick: None,
            close: None,
        }
    }

    /// What a press on a tab does, with its place.
    pub fn on_pick(mut self, pick: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }

    /// Adds a close button to each tab, and the Delete key for the one that shows. Ask first when its document has changes that would be lost.
    pub fn on_close(mut self, close: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.close = Some(Rc::new(close));
        self
    }
}

#[derive(Clone)]
struct Kept {
    focus: FocusHandle,
    row: TabRow,
}

const TAB_GROUP: &str = "doc-tab";

// `keys` is the focus of the tabs, for the tab that shows.
fn doc_tab(
    i: usize,
    tab: DocTab,
    keys: Option<FocusHandle>,
    ring: bool,
    close: Option<Pick>,
    c: &Colors,
) -> Stateful<Div> {
    let c = *c;
    let on = keys.is_some();
    let cut = Cut::default();
    let dot = tab.unsaved.then(|| {
        div()
            .absolute()
            .size(tokens::SPACE_8)
            .rounded_full()
            .bg(c.fg_muted)
            .group_hover(TAB_GROUP, |d| d.invisible())
    });
    let end = close.clone().map(|close| {
        // The dot and the close button share a place, so the tab keeps its width.
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(tokens::H_PILL)
            .children(dot)
            .child(
                div()
                    .id("close")
                    .role(Role::Button)
                    .aria_label(format!("{} {}", hooks().strings.close, tab.label))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(tokens::H_PILL)
                    .rounded(tokens::R_ROW)
                    .cursor_pointer()
                    .when(!on || tab.unsaved, |d| d.invisible())
                    .group_hover(TAB_GROUP, |d| d.visible())
                    .hover(|d| d.bg(c.list_hover))
                    .active(pressed(c.list_hover, &c))
                    .child(icon("close", tokens::ICON, c.fg_muted))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        close(&i, window, cx);
                    }),
            )
    });
    let part = div()
        .id(i)
        .group(TAB_GROUP)
        .role(Role::Tab)
        .aria_selected(on)
        .aria_label(tab.label.clone())
        .when(tab.unsaved, |d| d.aria_description(hooks().strings.unsaved))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_6)
        .h(tokens::H_HEADER)
        .max_w(px(220.))
        .pl(tokens::SPACE_12)
        .pr(if end.is_some() {
            tokens::SPACE_6
        } else {
            tokens::SPACE_12
        })
        .border_r_1()
        .border_color(c.border)
        .cursor_pointer()
        .text_size(tokens::TEXT_SMALL)
        .map(|d| {
            if on {
                d.bg(c.surf_bg).text_color(c.fg_strong)
            } else {
                d.text_color(c.fg_muted).hover(|d| d.text_color(c.fg_strong))
            }
        })
        .children(tab.icon.map(|name| icon(&name, tokens::ICON, c.fg_muted)))
        .child(name_in(tab.label.clone(), &cut))
        .children(end)
        // The chosen tab has no line under it, so it is one with the page.
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(tokens::LINE)
                .bg(if on { c.surf_bg } else { c.border }),
        )
        .when(on, |d| {
            d.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(tokens::SPACE_2)
                    .bg(c.accent_2),
            )
        })
        .when(ring, |d| {
            d.child(div().absolute().inset_0().border_1().border_color(c.focus))
        })
        .when_some(close, |d, close| {
            d.aria_keyshortcuts("Delete")
                .on_mouse_down(MouseButton::Middle, move |_, window, cx| close(&i, window, cx))
        });
    tip_row(part, tab.label, cut, keys)
}

impl RenderOnce for DocTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let Self {
            id,
            label,
            tabs,
            at,
            pick,
            close,
        } = self;
        let kept = window.use_keyed_state(id.clone(), cx, |_, cx| Kept {
            focus: cx.focus_handle(),
            row: TabRow::default(),
        });
        let Kept { focus, row } = kept.read(cx).clone();
        let focus = focus.tab_index(0).tab_stop(true);
        let focused = focus.is_focused(window);
        let ringed = focused && window.last_input_was_keyboard();
        let places: Vec<_> = tabs.iter().map(|t| Choice::new(t.label.clone())).collect();
        let names = tabs.iter().map(|t| t.label.clone()).collect();
        let n = tabs.len();
        let parts: Vec<_> = tabs
            .into_iter()
            .enumerate()
            .map(|(i, tab)| {
                let on = i == at;
                let part = doc_tab(i, tab, on.then(|| focus.clone()), ringed && on, close.clone(), &c)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(n)
                    // The focus stays on the row of tabs.
                    .when(focused && on, |d| d.aria_active_descendant());
                let part = match pick.clone() {
                    Some(pick) => part.on_click(move |_, window, cx| pick(&i, window, cx)),
                    None => part,
                };
                row.tab(i, n, on, part)
            })
            .collect();
        let bar = row
            .wheel(row.scrolls(div().id(id)))
            .role(Role::TabList)
            .aria_label(label)
            .track_focus(&focus)
            .flex()
            .bg(c.surf_chrome)
            .on_key_down(move |e, window, cx| {
                if e.keystroke.modifiers.modified() {
                    return;
                }
                let key = e.keystroke.key.as_str();
                let (act, to) = match key {
                    // The key called delete on a Mac is backspace.
                    "delete" | "backspace" => (&close, Some(at).filter(|at| *at < n)),
                    _ => (&pick, step(key, Some(at), &places)),
                };
                if let (Some(act), Some(to)) = (act, to) {
                    cx.stop_propagation();
                    // A held one would close the tab that comes next.
                    if e.is_held && matches!(key, "delete" | "backspace") {
                        return;
                    }
                    act(&to, window, cx);
                }
            })
            .children(parts)
            // The line goes on to the end of the bar.
            .child(div().flex_1().h(tokens::H_HEADER).border_b_1().border_color(c.border))
            .a11y_disabled(false);
        row.draw(bar, Some(at), names, &c).flex_none()
    }
}

/// Code to read and copy, with the colours of its language, such as "rust". Long lines scroll sideways. The colours need
/// gpui-kit's feature for the language, such as `tree-sitter-rust`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// code_block("start", "let trip = Trip::new(\"Oslo\");", "rust", c)
/// # }
/// ```
pub fn code_block(
    id: impl Into<SharedString>,
    code: impl Into<SharedString>,
    language: &str,
    c: &Colors,
) -> Stateful<Div> {
    let (id, code) = (id.into(), code.into());
    // A fence longer than any in the code.
    let longest = code.split(|ch| ch != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    let text = format!("{fence}{language}\n{}\n{fence}", code.trim_end());
    // A long line scrolls sideways.
    let mut plain = StyleRefinement::default()
        .p(tokens::SPACE_12)
        .border_0()
        .bg(transparent_black())
        .whitespace_nowrap()
        .text_size(tokens::CODE)
        .font_family(tokens::FONT_CODE);
    plain.overflow.x = Some(Overflow::Scroll);
    let ground = c.surf_panel;
    let view = TextView::markdown(SharedString::from(format!("{id}-text")), text)
        .selectable(true)
        .style(TextViewStyle::default().code_block(plain))
        .code_block_actions(move |_, _, _| {
            let copy = CopyButton { code: code.clone() };
            // Over the end of a long line.
            div().bg(ground).mr(-tokens::SPACE_8).pr(tokens::SPACE_8).child(copy)
        });
    div()
        .id(id)
        .rounded(tokens::R_CARD)
        .border_1()
        .border_color(c.border)
        .bg(c.surf_panel)
        .overflow_hidden()
        .child(view)
}

// How long the button shows that it copied.
const COPIED: Duration = Duration::from_secs(2);

#[derive(IntoElement)]
struct CopyButton {
    code: SharedString,
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Waits while the button shows that it copied.
        let wait = window.use_keyed_state("copied", cx, |_, _| None::<Task<()>>);
        let words = hooks().strings;
        let copied = wait.read(cx).is_some().then_some(words.copied);
        let copy = IconButton::new("copy", words.copy, "copy")
            .did(copied.map(Into::into))
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(self.code.to_string()));
                wait.update(cx, |wait, cx| {
                    *wait = Some(cx.spawn(async move |wait, cx| {
                        cx.background_executor().timer(COPIED).await;
                        let _ = wait.update(cx, |wait, cx| {
                            *wait = None;
                            cx.notify();
                        });
                    }));
                    cx.notify();
                });
            });
        div()
            // The text around it would take the focus.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(copy)
            .children(copied.map(|word| say_now("said", word)))
    }
}
