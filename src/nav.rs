//! Ways through an app: the path to a page, the pages of a list, parts that open, and trees.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::base::actions::{ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectLeft, SelectRight, SelectUp};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::tree::{Tree as KitTree, TreeEntry, TreeItem, TreeState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton};
use crate::hooks::hooks;
use crate::keys::mark;
use crate::kit::{self, icon};
use crate::press::pressed;
use crate::reveal::placed;
use crate::theme::Theme;
use crate::tokens;

type Go = Rc<dyn Fn(&mut Window, &mut App)>;
type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Breadcrumbs::new("path")
///     .step("Trips", |_, _| println!("to the trips"))
///     .here("Oslo")
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Breadcrumbs {
    id: ElementId,
    steps: Vec<(SharedString, Option<Go>)>,
}

impl fmt::Debug for Breadcrumbs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = self.steps.iter().map(|(name, _)| name).collect();
        f.debug_struct("Breadcrumbs")
            .field("id", &self.id)
            .field("steps", &names)
            .finish()
    }
}

impl Breadcrumbs {
    /// A path without steps yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            steps: vec![],
        }
    }

    /// A page above this one, and how to go there.
    pub fn step(mut self, name: impl Into<SharedString>, go: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.steps.push((name.into(), Some(Rc::new(go))));
        self
    }

    /// This page, last.
    pub fn here(mut self, name: impl Into<SharedString>) -> Self {
        self.steps.push((name.into(), None));
        self
    }
}

// A name of up to this many letters stays whole; the longer ones share the room that is left.
const SHORT: usize = 16;

impl RenderOnce for Breadcrumbs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let steps = self.steps.into_iter().enumerate().flat_map(|(i, (name, go))| {
            let slash = (i > 0).then(|| icon("chevron-right", tokens::ICON_SMALL, c.fg_muted).into_any_element());
            let short = name.chars().count() <= SHORT;
            let step = placed(div(), None)
                .id(i)
                .min_w_0()
                .when(short, |d| d.flex_none())
                .px(tokens::SPACE_4)
                .rounded(tokens::R_ROW)
                .border_1()
                .border_color(transparent_black())
                .aria_label(name.clone())
                .child(kit::cut_named(name));
            let step = match go {
                Some(go) => step
                    .role(Role::Link)
                    .text_color(c.fg_muted)
                    .tab_index(0)
                    .cursor_pointer()
                    .hover(move |d| d.text_color(c.fg_strong))
                    .focus_visible(move |d| d.border_color(c.focus))
                    .on_click(move |_, w, cx| go(w, cx)),
                None => step.role(Role::Label).text_color(c.fg_strong),
            };
            slash.into_iter().chain([step.into_any_element()])
        });
        div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(hooks().strings.path)
            .flex()
            .items_center()
            .min_w_0()
            .h(tokens::H_CONTROL)
            .gap(tokens::SPACE_2)
            .text_size(tokens::TEXT_SMALL)
            .children(steps)
    }
}

/// The pages of a long list: the first, the last, and those around the one that shows.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(at: usize) -> impl IntoElement {
/// Pagination::new("pages", at, 12).on_pick(|page, _, _| println!("page {page}"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Pagination {
    id: ElementId,
    at: usize,
    pages: usize,
    disabled: bool,
    pick: Option<Pick>,
}

impl fmt::Debug for Pagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pagination")
            .field("id", &self.id)
            .field("at", &self.at)
            .field("pages", &self.pages)
            .finish_non_exhaustive()
    }
}

// The places in the row, so that it keeps its width while one goes through the pages.
const PLACES: usize = 7;

// The pages to show, from 0, with None where some are left out.
fn shown(at: usize, pages: usize) -> Vec<Option<usize>> {
    if pages <= PLACES {
        return (0..pages).map(Some).collect();
    }
    let last = pages - 1;
    let at = at.min(last);
    // Five in a row at an end, or the one before and the one after in the middle.
    if at < 4 {
        (0..5).map(Some).chain([None, Some(last)]).collect()
    } else if at + 4 > last {
        [Some(0), None].into_iter().chain((last - 4..=last).map(Some)).collect()
    } else {
        vec![Some(0), None, Some(at - 1), Some(at), Some(at + 1), None, Some(last)]
    }
}

impl Pagination {
    /// `at` is the page that shows, from 0, of so many `pages`.
    pub fn new(id: impl Into<ElementId>, at: usize, pages: usize) -> Self {
        Self {
            id: id.into(),
            at,
            pages,
            disabled: false,
            pick: None,
        }
    }

    /// No page can be chosen now, such as while one loads.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a choice does, with the page from 0.
    pub fn on_pick(mut self, pick: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = hooks().strings;
        let (at, last) = (self.at, self.pages.saturating_sub(1));
        let go = |to: usize| {
            let pick = self.pick.clone();
            move |_: &ClickEvent, w: &mut Window, cx: &mut App| {
                if let Some(pick) = &pick {
                    pick(&to, w, cx);
                }
            }
        };
        let places = shown(at, self.pages).into_iter().enumerate().map(|(i, page)| {
            let Some(page) = page else {
                return div()
                    .w(tokens::H_CONTROL)
                    .text_center()
                    .text_color(c.fg_muted)
                    .child("…")
                    .into_any_element();
            };
            let (on, off) = (page == at, self.disabled);
            div()
                .id(("place", i))
                .role(Role::Button)
                .aria_label((words.page)(page + 1))
                .aria_selected(on)
                .flex()
                .items_center()
                .justify_center()
                .h(tokens::H_CONTROL)
                .min_w(tokens::H_CONTROL)
                .px(tokens::SPACE_4)
                .rounded(tokens::R_CONTROL)
                .border_1()
                .border_color(if on { c.border_strong } else { transparent_black() })
                .text_color(if on { c.fg_strong } else { c.fg_muted })
                .when(on, |d| d.bg(c.list_selected).font_weight(FontWeight::MEDIUM))
                .when(!off, |d| {
                    d.tab_index(0)
                        .cursor_pointer()
                        .hover(move |d| d.bg(c.list_hover))
                        .active(pressed(c.list_hover, &c))
                        .focus_visible(move |d| d.border_color(c.focus))
                        .on_click(go(page))
                })
                .child(format!("{}", page + 1))
                .a11y_disabled(off)
                .into_any_element()
        });
        let off = self.disabled;
        div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(words.pages)
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_2)
            .text_size(tokens::TEXT_SMALL)
            .child(
                IconButton::new("before", words.page_before, "chevron-left")
                    .disabled(off || at == 0)
                    .on_click(go(at.saturating_sub(1).min(last))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_2)
                    .when(off, |d| d.opacity(tokens::OFF))
                    .children(places),
            )
            .child(
                IconButton::new("after", words.page_after, "chevron-right")
                    .disabled(off || at >= last)
                    .on_click(go((at + 1).min(last))),
            )
    }
}

struct Part {
    title: SharedString,
    body: AnyElement,
    open: bool,
    disabled: bool,
}

/// Titles that open what is under them, in a card. It keeps by itself which are open.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Accordion::new("help")
///     .open_part("What is a notebook?", "A place for notes that belong together.")
///     .part("Can I share one?", "Not yet.")
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Accordion {
    id: ElementId,
    parts: Vec<Part>,
    one: bool,
}

impl fmt::Debug for Accordion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let titles: Vec<_> = self.parts.iter().map(|p| &p.title).collect();
        f.debug_struct("Accordion")
            .field("id", &self.id)
            .field("parts", &titles)
            .finish_non_exhaustive()
    }
}

impl Accordion {
    /// A card without parts yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            parts: vec![],
            one: false,
        }
    }

    fn put(mut self, title: impl Into<SharedString>, body: impl IntoElement, open: bool, disabled: bool) -> Self {
        self.parts.push(Part {
            title: title.into(),
            body: body.into_any_element(),
            open,
            disabled,
        });
        self
    }

    /// A part that starts closed.
    pub fn part(self, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        self.put(title, body, false, false)
    }

    /// A part that starts open.
    pub fn open_part(self, title: impl Into<SharedString>, body: impl IntoElement) -> Self {
        self.put(title, body, true, false)
    }

    /// A part that cannot be opened now.
    pub fn disabled_part(self, title: impl Into<SharedString>) -> Self {
        self.put(title, Empty, false, true)
    }

    /// Opening a part closes the others.
    pub fn one_at_a_time(mut self) -> Self {
        self.one = true;
        self
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let first: Vec<bool> = self.parts.iter().map(|p| p.open).collect();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| first.clone());
        let open = state.read(cx).clone();
        let one = self.one;
        let n = self.parts.len();
        let parts = self.parts.into_iter().enumerate().map(|(i, part)| {
            // A part that came later starts as it says.
            let on = open.get(i).copied().unwrap_or(part.open) && !part.disabled;
            let (state, first) = (state.clone(), first.clone());
            let off = part.disabled;
            let head = div()
                .id(("title", i))
                .role(Role::Button)
                .aria_label(part.title.clone())
                .aria_expanded(on)
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .min_h(kit::ROW_MIN)
                .px(kit::ROW_PAD)
                .border_1()
                .border_color(transparent_black())
                .text_color(c.fg_strong)
                .child(icon(
                    if on { "chevron-down" } else { "chevron-right" },
                    tokens::ICON,
                    c.fg_muted,
                ))
                .child(div().flex_1().min_w_0().child(part.title))
                .when(off, |d| d.opacity(tokens::OFF))
                .when(!off, |d| {
                    d.tab_index(0)
                        .cursor_pointer()
                        .hover(move |d| d.bg(c.list_hover))
                        .active(pressed(c.list_hover, &c))
                        .focus_visible(move |d| d.border_color(c.focus))
                        .on_click(move |_, _, cx| {
                            state.update(cx, |open, cx| {
                                open.extend(first.iter().skip(open.len()));
                                if one {
                                    open.fill(false);
                                }
                                open[i] = !on;
                                cx.notify();
                            });
                        })
                });
            let head = kit::round_ends(head, i == 0, i + 1 == n && !on);
            div()
                .when(i > 0, |d| d.border_t_1().border_color(c.border))
                .child(head.a11y_disabled(off))
                .when(on, |d| {
                    d.child(
                        div()
                            .pl(kit::ROW_PAD + tokens::LINE + tokens::ICON + tokens::SPACE_8)
                            .pr(kit::ROW_PAD)
                            .pb(tokens::SPACE_12)
                            .text_color(c.fg)
                            .child(part.body),
                    )
                })
        });
        kit::card(&c).id(self.id).children(parts)
    }
}

// Letters typed closer together than this are one name.
const TYPING: Duration = Duration::from_secs(1);

/// A tree of rows with an icon each. The state is gpui-kit's, and it tells the app what is chosen. Tab stops at it once.
/// ↑ and ↓ move in it, → and ← open and close a folder, Home and End go to the ends, and letters go to the next row whose
/// name starts with them. `icon_of` gives the codicon of an item, with whether it is open. Give it a height.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::tree::TreeState;
/// # fn example(files: &Entity<TreeState>) -> impl IntoElement {
/// nav::tree(files, |_, open| if open { "folder-opened" } else { "folder" })
///     .label("Files")
///     .h(px(240.))
/// # }
/// ```
pub fn tree(state: &Entity<TreeState>, icon_of: impl Fn(&TreeItem, bool) -> &'static str + 'static) -> Tree {
    let at = Rc::new(Cell::new(None));
    let marked = at.clone();
    let kit = KitTree::new(state, move |i, entry, chosen, window, cx| {
        let c = Theme::of(cx).c;
        let item = entry.item();
        let open = entry.is_expanded();
        let arrow = match (entry.is_folder(), open) {
            (true, true) => icon("chevron-down", tokens::ICON_SMALL, c.fg_muted).into_any_element(),
            (true, false) => icon("chevron-right", tokens::ICON_SMALL, c.fg_muted).into_any_element(),
            _ => div().flex_none().size(tokens::ICON_SMALL).into_any_element(),
        };
        let here = marked.get() == Some(i);
        ListItem::new(i)
            .accessibility_label(item.label.clone())
            .h(tokens::H_TREE)
            .py(Pixels::ZERO)
            .pr(tokens::SPACE_8)
            .pl(tokens::SPACE_8 + tokens::SPACE_16 * entry.depth())
            .rounded(tokens::R_ROW)
            .text_size(tokens::TEXT_SMALL)
            .when(here && !chosen && window.last_input_was_keyboard(), |d| {
                d.bg(c.list_focus_selected)
            })
            // The suffix stands in the row itself, so the line is at its edge.
            .when(here, |d| d.suffix(move |_, _| mark(&c, |_, _| true)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_6)
                    .when(entry.is_disabled(), |d| d.opacity(tokens::OFF))
                    .child(arrow)
                    .child(icon(icon_of(item, open), tokens::ICON, c.fg_muted))
                    .child(div().flex_1().min_w_0().truncate().child(item.label.clone())),
            )
    });
    Tree {
        state: state.clone(),
        kit,
        style: StyleRefinement::default(),
        label: None,
        at,
    }
}

/// Folders and what is in them, made with [`tree`].
#[derive(IntoElement)]
#[must_use]
pub struct Tree {
    state: Entity<TreeState>,
    kit: KitTree,
    style: StyleRefinement,
    label: Option<SharedString>,
    // The row that shows the focus, for the rows as they are drawn.
    at: Rc<Cell<Option<usize>>>,
}

impl fmt::Debug for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tree")
            .field("state", &self.state.entity_id())
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl Styled for Tree {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Tree {
    /// What a screen reader calls the tree, such as "Files".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A menu for a right click on a row, as gpui-kit's tree has it.
    pub fn context_menu(
        mut self,
        build: impl Fn(usize, &TreeEntry, PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        self.kit = self.kit.context_menu(build);
        self
    }

    /// Whether it bounces at its ends, as gpui-kit's tree has it.
    pub fn scroll_bounce(mut self, on: bool) -> Self {
        self.kit = self.kit.scroll_bounce(on);
        self
    }
}

#[derive(Default)]
struct TreeKeys {
    focused: bool,
    // Whether a key brought the focus.
    by_key: bool,
    typed: String,
    last: Option<Instant>,
}

fn entries(state: &TreeState) -> impl DoubleEndedIterator<Item = (usize, &TreeEntry)> {
    let len = (0..).take_while(|i| state.entry(*i).is_some()).count();
    (0..len)
        .filter_map(|i| Some((i, state.entry(i)?)))
        .filter(|(_, entry)| !entry.is_disabled())
}

// The row that the letters lead to. The same letter again goes on to the next row that starts with it.
fn find_typed(state: &TreeState, typed: &str) -> Option<usize> {
    let mut letters = typed.chars();
    let first = letters.next()?;
    let one = letters.all(|l| l == first);
    let words = if one { first.to_string() } else { typed.to_owned() };
    // A longer name can still be the row it is on.
    let from = state.selected_index().map_or(0, |i| if one { i + 1 } else { i });
    let found: Vec<_> = entries(state)
        .filter(|(_, entry)| entry.item().label.to_lowercase().starts_with(&words))
        .map(|(i, _)| i)
        .collect();
    found.iter().find(|i| **i >= from).or(found.first()).copied()
}

// Does what gpui-kit's tree has no key for, and says whether it was one of these.
fn tree_key(key: &Keystroke, state: &Entity<TreeState>, keys: &Entity<TreeKeys>, cx: &mut App) -> bool {
    let held = key.modifiers;
    if held.control || held.alt || held.platform || held.function {
        return false;
    }
    let to = match key.key.as_str() {
        "home" if !held.shift => entries(state.read(cx)).next().map(|(i, _)| i),
        "end" if !held.shift => entries(state.read(cx)).next_back().map(|(i, _)| i),
        _ => {
            let Some(letters) = key.key_char.as_ref().filter(|l| !l.chars().any(char::is_control)) else {
                return false;
            };
            let now = cx.background_executor().now();
            let typed = keys.update(cx, |keys, _| {
                if keys.last.is_none_or(|last| now.duration_since(last) > TYPING) {
                    keys.typed.clear();
                }
                // A name does not start with a space.
                if !keys.typed.is_empty() || !letters.trim().is_empty() {
                    keys.typed.push_str(&letters.to_lowercase());
                    keys.last = Some(now);
                }
                keys.typed.clone()
            });
            if typed.is_empty() {
                return false;
            }
            find_typed(state.read(cx), &typed)
        }
    };
    if let Some(to) = to {
        state.update(cx, |state, cx| {
            state.set_selected_index(Some(to), cx);
            state.scroll_to_item(to, ScrollStrategy::Nearest);
        });
    }
    true
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            kit,
            style,
            label,
            at,
        } = self;
        let id = ElementId::from(("tree-keys", state.entity_id()));
        let keys = window.use_keyed_state(id.clone(), cx, |_, _| TreeKeys::default());
        // Every copy of the handle has it from now on, also the one gpui-kit draws with.
        let focus = state.focus_handle(cx).tab_stop(true);
        let focused = focus.is_focused(window);
        let came = keys.update(cx, |keys, _| {
            let came = focused && !keys.focused;
            if came {
                keys.by_key = window.last_input_was_keyboard();
            }
            if !focused {
                *keys = TreeKeys::default();
            }
            keys.focused = focused;
            came && keys.by_key
        });
        let tree = state.read(cx);
        // With nothing chosen the keys start at the first row, which shows it and is not chosen yet.
        let start = (focused && keys.read(cx).by_key && tree.selected_indices().is_empty())
            .then(|| entries(tree).next().map(|(i, _)| i))
            .flatten();
        let here = tree.selected_index().or(start).filter(|_| focused);
        at.set(here);
        if let Some(here) = here.filter(|_| came) {
            state.update(cx, |state, _| state.scroll_to_item(here, ScrollStrategy::Nearest));
        }

        let begin = {
            let state = state.clone();
            Rc::new(move |cx: &mut App| {
                if start.is_some() && state.read(cx).selected_index().is_none() {
                    state.update(cx, |state, cx| state.set_selected_index(start, cx));
                }
            })
        };
        let (up, down, left, right) = (begin.clone(), begin.clone(), begin.clone(), begin.clone());
        let (more_up, more_down) = (begin.clone(), begin);
        let mut part = div().size_full();
        part.style().refine(&style);
        placed(part.id(id), Some(focus))
            .when_some(label, |d, label| d.role(Role::Group).aria_label(label))
            .capture_action(move |_: &SelectUp, _, cx| up(cx))
            .capture_action(move |_: &SelectDown, _, cx| down(cx))
            .capture_action(move |_: &SelectLeft, _, cx| left(cx))
            .capture_action(move |_: &SelectRight, _, cx| right(cx))
            .capture_action(move |_: &ExtendSelectionUp, _, cx| more_up(cx))
            .capture_action(move |_: &ExtendSelectionDown, _, cx| more_down(cx))
            .on_key_down(move |event, _, cx| {
                if tree_key(&event.keystroke, &state, &keys, cx) {
                    cx.stop_propagation();
                }
            })
            .child(kit)
    }
}

/// The button under a list that gets its next rows, with a ring while it does.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(loading: bool) -> impl IntoElement {
/// nav::load_more("more", "Load more", loading, |_, _, _| println!("next rows"))
/// # }
/// ```
pub fn load_more(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    loading: bool,
    more: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let button = Button::new(id, label).quiet().loading(loading).on_click(more);
    div().flex().justify_center().py(tokens::SPACE_8).child(button)
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn the_pages_keep_their_width_and_hold_the_one_that_shows() {
        for pages in 0..20 {
            for at in 0..pages {
                let row = shown(at, pages);
                assert_eq!(row.len(), pages.min(PLACES), "{at} of {pages}");
                assert!(row.contains(&Some(at)), "{at} of {pages}: {row:?}");
                assert_eq!((row[0], row[row.len() - 1]), (Some(0), Some(pages - 1)));
                let numbers: Vec<_> = row.iter().flatten().collect();
                assert!(numbers.is_sorted_by(|a, b| a < b), "{row:?}");
            }
        }
        // A page past the end, as after a filter.
        assert_eq!(shown(50, 9)[6], Some(8));
    }
}
