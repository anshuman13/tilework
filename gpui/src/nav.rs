//! Ways through an app: the path to a page, the pages of a list, parts that open, and trees.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::base::A11yDisabledExt;
use gpui_kit::base::actions::{ExtendSelectionDown, ExtendSelectionUp, SelectDown, SelectLeft, SelectRight, SelectUp};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::menu::PopupMenu;
use gpui_kit::component::tree::{Tree as KitTree, TreeEntry, TreeItem, TreeState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::{Button, IconButton, faded};
use crate::colours::Colors;
use crate::hooks::hooks;
use crate::keys::{kept_focus, mark};
use crate::kit::{self, NAME_W, icon};
use crate::letters::{Letters, find};
use crate::menu::{self, Entry};
use crate::press::pressed;
use crate::reveal::placed;
use crate::theme::Theme;
use crate::tip::{Cut, tip_row, tip_stop};
use crate::tokens;

type Go = Rc<dyn Fn(&mut Window, &mut App)>;
type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page. Without room for all,
/// the steps in the middle go in a menu.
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

// A name of up to this many letters stays whole while steps can go in the menu; the longer ones share the room that is
// left, down to `NAME_W`.
const SHORT: usize = 16;

// The room of one step.
#[derive(Clone, Copy)]
struct StepRoom {
    whole: Pixels,
    // With its name cut as far as it may be while other steps can go.
    least: Pixels,
}

// An arrow and the space at both sides of it.
fn arrow_w() -> Pixels {
    tokens::ICON_SMALL + tokens::SPACE_2 * 2.
}

// The steps that go in the menu, and whether the others fit then. The ones in the middle go first, from the top down, and
// then the first one. This page and the one above it stay.
fn folded(steps: &[StepRoom], room: Pixels) -> (Range<usize>, bool) {
    let fits = |gone: &Range<usize>| {
        let kept = steps.iter().enumerate().filter(|(i, _)| !gone.contains(i));
        let (n, wide) = kept.fold((0, Pixels::ZERO), |(n, wide), (_, step)| (n + 1, wide + step.least));
        let (n, wide) = if gone.is_empty() {
            (n, wide)
        } else {
            (n + 1, wide + tokens::H_PILL)
        };
        wide + arrow_w() * (n as f32 - 1.) <= room + tokens::LINE / 2.
    };
    let last = steps.len().saturating_sub(2);
    let middle = (1..=last.max(1)).map(|to| 1..to);
    let fold = middle.chain((last > 0).then_some(0..last)).find(|gone| fits(gone));
    fold.map_or((0..last, false), |gone| (gone, true))
}

impl RenderOnce for Breadcrumbs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(hooks().strings.path)
            .flex()
            .items_center()
            .min_w_0()
            .h(tokens::H_CONTROL)
            .text_size(tokens::TEXT_SMALL)
            .child(Path(self.steps))
    }
}

// The focus in a path, which stays when a step is opened or has no room.
#[derive(Clone)]
struct PathFocus {
    steps: Vec<(SharedString, FocusHandle)>,
    // Those in the menu.
    gone: Range<usize>,
    // Around the button of the menu and the open menu.
    menu: FocusHandle,
    button: FocusHandle,
    // The step that had the focus when it went in the menu.
    folded: Option<FocusHandle>,
    // Whether a step was chosen in the menu and its page has yet to open.
    chosen: bool,
}

impl PathFocus {
    fn new(cx: &App) -> Self {
        Self {
            steps: vec![],
            gone: 0..0,
            menu: cx.focus_handle(),
            button: cx.focus_handle(),
            folded: None,
            chosen: false,
        }
    }

    // Goes on with these steps, of which `gone` are in the menu. Says what gets the focus of a part that goes.
    fn go_on(&mut self, names: &[SharedString], gone: Range<usize>, window: &Window, cx: &App) -> Option<FocusHandle> {
        let before = std::mem::take(&mut self.steps);
        let opened = !before.iter().map(|(name, _)| name).eq(names);
        let was_gone = std::mem::replace(&mut self.gone, gone.clone());
        self.steps = kept_focus(before.clone(), names, cx);
        let place = |focus: &FocusHandle| self.steps.iter().position(|(_, step)| step == focus);
        let shows = |focus: &FocusHandle| place(focus).is_some_and(|i| !gone.contains(&i));
        let here = self.steps.last().map(|(_, focus)| focus.clone());

        if let Some((_, had)) = before.iter().find(|(_, focus)| focus.is_focused(window)) {
            self.chosen = false;
            self.folded = place(had).filter(|i| gone.contains(i)).map(|_| had.clone());
            return if self.folded.is_some() {
                Some(self.button.clone())
            } else if shows(had) {
                None
            } else {
                here
            };
        }
        let on_button = self.button.is_focused(window);
        if !on_button && !self.menu.contains_focused(window, cx) {
            (self.chosen, self.folded) = (false, None);
            return None;
        }
        self.chosen &= on_button;
        if self.chosen && opened {
            (self.chosen, self.folded) = (false, None);
            return here;
        }
        if !gone.is_empty() {
            return None;
        }
        let first = before.into_iter().skip(was_gone.start).take(was_gone.len());
        let first = first.map(|(_, focus)| focus);
        self.folded.take().into_iter().chain(first).find(shows).or(here)
    }
}

// The steps, laid out once their room is known.
struct Path(Vec<(SharedString, Option<Go>)>);

impl Path {
    // `has` says whether the step has the focus now.
    fn step(
        i: usize,
        (name, go): (SharedString, Option<Go>),
        least: Option<Pixels>,
        (focus, has): (FocusHandle, bool),
        c: &Colors,
    ) -> AnyElement {
        let (strong, ring) = (c.fg_strong, c.focus);
        let link = go.is_some();
        let whole = least.is_some() && name.chars().count() <= SHORT;
        let step = placed(div(), None)
            .id(i)
            .min_w(least.unwrap_or_default())
            .when(whole, |d| d.flex_none())
            .px(tokens::SPACE_4)
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(transparent_black())
            .aria_label(name.clone())
            .debug_selector({
                let name = name.clone();
                move || name.into()
            })
            // This page's step only keeps the focus it got as a link, and Tab goes on from there.
            .when(link || has, |d| {
                d.track_focus(&focus.tab_index(0).tab_stop(link))
                    .focus_visible(move |d| d.border_color(ring))
            })
            .child(kit::cut_named(name));
        match go {
            Some(go) => step
                .role(Role::Link)
                .text_color(c.fg_muted)
                .cursor_pointer()
                .hover(move |d| d.text_color(strong))
                .on_click(move |_, w, cx| go(w, cx)),
            None => step.role(Role::Label).text_color(strong),
        }
        .into_any_element()
    }

    fn row(&mut self, rooms: &[StepRoom], room: Pixels, window: &mut Window, cx: &mut App) -> Div {
        let c = &Theme::of(cx).c.clone();
        let (gone, fits) = folded(rooms, room);
        let names: Vec<_> = self.0.iter().map(|(name, _)| name.clone()).collect();
        let kept = window.use_keyed_state("focus", cx, |_, cx| PathFocus::new(cx));
        let mut now = kept.read(cx).clone();
        if let Some(focus) = now.go_on(&names, gone.clone(), window, cx) {
            // Before the row is drawn, so that no frame is without the focus.
            focus.focus(window, cx);
        }
        kept.update(cx, |kept, _| kept.clone_from(&now));
        let mut entries = vec![];
        let mut parts = vec![];
        for (i, (step, (_, focus))) in std::mem::take(&mut self.0).into_iter().zip(now.steps).enumerate() {
            if gone.contains(&i) {
                let (name, go) = step;
                let kept = kept.clone();
                entries.push(Entry::new(name, "", move |w, cx| {
                    kept.update(cx, |kept, _| kept.chosen = true);
                    if let Some(go) = &go {
                        go(w, cx);
                    }
                }));
                if i + 1 == gone.end {
                    let more = menu::steps(std::mem::take(&mut entries), now.button.clone());
                    let more = div().track_focus(&now.menu).flex_none().w(tokens::H_PILL).child(more);
                    parts.push(more.into_any_element());
                }
            } else {
                let has = focus.is_focused(window);
                parts.push(Self::step(i, step, fits.then_some(rooms[i].least), (focus, has), c));
            }
        }
        let parts = parts.into_iter().enumerate().flat_map(|(i, part)| {
            let arrow = (i > 0).then(|| icon("chevron-right", tokens::ICON_SMALL, c.fg_muted).into_any_element());
            arrow.into_iter().chain([part])
        });
        div()
            .flex()
            .items_center()
            .size_full()
            .gap(tokens::SPACE_2)
            .children(parts)
    }
}

impl Element for Path {
    type RequestLayoutState = Vec<StepRoom>;
    type PrepaintState = AnyElement;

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
        _: &mut App,
    ) -> (LayoutId, Vec<StepRoom>) {
        let sides = (tokens::SPACE_4 + tokens::LINE) * 2.;
        let rooms: Vec<_> = self
            .0
            .iter()
            .map(|(name, _)| {
                let line = name.replace('\n', " ").into();
                let whole = kit::line_width(line, tokens::TEXT_SMALL, window).ceil() + sides;
                let short = name.chars().count() <= SHORT;
                let least = if short { whole } else { whole.min(NAME_W) };
                StepRoom { whole, least }
            })
            .collect();
        let arrows = arrow_w() * rooms.len().saturating_sub(1) as f32;
        let whole = rooms.iter().fold(arrows, |wide, step| wide + step.whole);
        let mut style = Style::default();
        style.size.height = relative(1.).into();
        style.min_size.width = Pixels::ZERO.into();
        let id = window.request_measured_layout(style, move |known, room, _, _| {
            let wide = match room.width {
                AvailableSpace::MinContent => Pixels::ZERO,
                _ => whole,
            };
            size(known.width.unwrap_or(wide), known.height.unwrap_or(tokens::H_CONTROL))
        });
        (id, rooms)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        rooms: &mut Vec<StepRoom>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let mut row = self.row(rooms, bounds.size.width, window, cx).into_any_element();
        row.prepaint_as_root(bounds.origin, bounds.size.map(AvailableSpace::Definite), window, cx);
        row
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<StepRoom>,
        row: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        row.paint(window, cx);
    }
}

/// The pages of a long list: the first, the last, and those around the one that shows. Without room for all, there are fewer
/// numbers, down to the page that shows.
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

// How many numbers and dots the row can have. The most that fit are shown, whatever the page is.
const PLACES: [usize; 4] = [7, 5, 3, 1];

// The pages to show in so many places, from 0, with None where some are left out.
fn shown(at: usize, pages: usize, places: usize) -> Vec<Option<usize>> {
    if pages <= places {
        return (0..pages).map(Some).collect();
    }
    let last = pages - 1;
    let at = at.min(last);
    let half = places / 2;
    if places < 5 {
        // No room for the first and the last.
        let from = at.saturating_sub(half).min(pages - places);
        return (from..from + places).map(Some).collect();
    }
    // Those in a row at an end, or the ones around `at` in the middle.
    let row = places - 2;
    if at <= half {
        (0..row).map(Some).chain([None, Some(last)]).collect()
    } else if at + half >= last {
        let row = (pages - row..pages).map(Some);
        [Some(0), None].into_iter().chain(row).collect()
    } else {
        let beside = half - 2;
        let row = (at - beside..=at + beside).map(Some);
        let start = [Some(0), None].into_iter().chain(row);
        start.chain([None, Some(last)]).collect()
    }
}

// How wide each place is, for any page that can come to it, so that nothing moves as the page changes. `widest` is the
// width of the largest number.
fn place_widths(pages: usize, places: usize, widest: Pixels) -> Vec<Pixels> {
    if pages <= places {
        return vec![tokens::H_CONTROL; pages];
    }
    // The first page, and the second or dots.
    let small = if places < 5 { 0 } else { 2 };
    let width = |i| if i < small { tokens::H_CONTROL } else { widest };
    (0..places).map(width).collect()
}

// The width of a row with these places and a button at both sides.
fn row_width(places: &[Pixels]) -> Pixels {
    let numbers = places.iter().fold(Pixels::ZERO, |wide, place| wide + *place);
    numbers + tokens::H_CONTROL * 2. + tokens::SPACE_2 * (places.len().max(1) + 1) as f32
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
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id.clone())
            .role(Role::Navigation)
            .aria_label(hooks().strings.pages)
            .flex()
            .items_center()
            .text_size(tokens::TEXT_SMALL)
            .font_features(tokens::even_digits())
            .child(Pages(self))
    }
}

// The buttons and as many numbers as fit, laid out once their room is known.
struct Pages(Pagination);

impl Pages {
    // The places of each row that can be shown, the widest first.
    fn rows(&self, window: &mut Window) -> Vec<Vec<Pixels>> {
        let pages = self.0.pages;
        // The number that shows has this weight.
        let chosen = TextStyleRefinement {
            font_weight: Some(FontWeight::MEDIUM),
            ..Default::default()
        };
        let digits = pages.to_string().len();
        let number = window.with_text_style(Some(chosen), |window| {
            let each = ('0'..='9').map(|digit| digit.to_string().repeat(digits).into());
            each.map(|number| kit::line_width(number, tokens::TEXT_SMALL, window))
                .fold(Pixels::ZERO, Pixels::max)
        });
        let widest = (number.ceil() + (tokens::SPACE_4 + tokens::LINE) * 2.).max(tokens::H_CONTROL);
        PLACES.map(|places| place_widths(pages, places, widest)).into()
    }
}

// The first of the rows that fits, or the last.
fn fitting(rows: &[Vec<Pixels>], room: Pixels) -> &[Pixels] {
    let fits = |row: &&Vec<Pixels>| row_width(row) <= room + tokens::LINE / 2.;
    rows.iter().find(fits).or(rows.last()).map_or(&[], Vec::as_slice)
}

impl Element for Pages {
    type RequestLayoutState = Vec<Vec<Pixels>>;
    type PrepaintState = AnyElement;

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
        _: &mut App,
    ) -> (LayoutId, Vec<Vec<Pixels>>) {
        let rows = self.rows(window);
        let known_rows = rows.clone();
        let id = window.request_measured_layout(Style::default(), move |known, room, _, _| {
            let room = match room.width {
                AvailableSpace::MinContent => Pixels::ZERO,
                AvailableSpace::MaxContent => Pixels::MAX,
                AvailableSpace::Definite(room) => room,
            };
            let wide = || row_width(fitting(&known_rows, room));
            size(
                known.width.unwrap_or_else(wide),
                known.height.unwrap_or(tokens::H_CONTROL),
            )
        });
        (id, rows)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        rows: &mut Vec<Vec<Pixels>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let row = PageRow {
            of: self.0.clone(),
            places: fitting(rows, bounds.size.width).to_vec(),
        };
        let mut row = row.into_any_element();
        row.prepaint_as_root(bounds.origin, bounds.size.map(AvailableSpace::Definite), window, cx);
        row
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<Vec<Pixels>>,
        row: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        row.paint(window, cx);
    }
}

// The numbers of a row, each with its focus.
type Numbers = Vec<(usize, FocusHandle)>;

// The focus of each number that shows now. When the one that has it goes, the page that shows gets it.
fn number_focus(of: &Pagination, now: &[Option<usize>], window: &mut Window, cx: &mut App) -> Numbers {
    let id = ElementId::from((of.id.clone(), "numbers"));
    let kept = window.use_keyed_state(id, cx, |_, _| Numbers::new());
    let before = kept.read(cx).clone();
    let find = |numbers: &Numbers, page| numbers.iter().find(|n| n.0 == page).map(|n| n.1.clone());
    let numbers = now.iter().flatten();
    let numbers: Numbers = numbers
        .map(|page| (*page, find(&before, *page).unwrap_or_else(|| cx.focus_handle())))
        .collect();
    let had = before.iter().find(|(_, focus)| focus.is_focused(window));
    if had.is_some_and(|(page, _)| find(&numbers, *page).is_none())
        && let Some(focus) = find(&numbers, of.at.min(of.pages.saturating_sub(1)))
    {
        // Before the row is drawn, so that no frame is without the focus.
        focus.focus(window, cx);
    }
    kept.update(cx, |kept, _| kept.clone_from(&numbers));
    numbers
}

#[derive(IntoElement)]
struct PageRow {
    of: Pagination,
    // How wide each place is.
    places: Vec<Pixels>,
}

impl RenderOnce for PageRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = hooks().strings;
        let Self { of, places } = self;
        let (at, last) = (of.at, of.pages.saturating_sub(1));
        let go = |to: usize| {
            let pick = of.pick.clone();
            move |_: &ClickEvent, w: &mut Window, cx: &mut App| {
                if let Some(pick) = &pick {
                    pick(&to, w, cx);
                }
            }
        };
        let now = shown(at, of.pages, places.len());
        let mut numbers = number_focus(&of, &now, window, cx).into_iter();
        let places = now.into_iter().zip(places).map(|(page, wide)| {
            let Some((page, focus)) = page.and_then(|_| numbers.next()) else {
                return div()
                    .flex_none()
                    .w(wide)
                    .text_center()
                    .text_color(c.fg_muted)
                    .child("…")
                    .into_any_element();
            };
            let (on, off) = (page == at, of.disabled);
            let number = div()
                .id(("page", page))
                .debug_selector(|| (words.page)(page + 1))
                .role(Role::Button)
                .aria_label((words.page)(page + 1))
                .aria_selected(on)
                .flex()
                .items_center()
                .justify_center()
                .h(tokens::H_CONTROL)
                .flex_none()
                .min_w(wide)
                .px(tokens::SPACE_4)
                .rounded(tokens::R_CONTROL)
                .border_1()
                .border_color(if on { c.border_strong } else { transparent_black() })
                .text_color(if on { c.fg_strong } else { c.fg_muted })
                .when(on, |d| d.bg(c.list_selected).font_weight(FontWeight::MEDIUM))
                .focus_visible(move |d| d.border_color(c.focus))
                .when(!off, |d| {
                    d.cursor_pointer()
                        .hover(move |d| d.bg(c.list_hover))
                        .active(pressed(c.list_hover, &c))
                        .on_click(go(page))
                })
                .child(format!("{}", page + 1));
            let key = ElementId::from((of.id.clone(), format!("page {page}")));
            tip_stop(number, &key, None, Some(focus), off, window, cx)
                .a11y_disabled(off)
                .into_any_element()
        });
        let off = of.disabled;
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_2)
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
    id: Option<ElementId>,
    title: SharedString,
    body: AnyElement,
    open: bool,
    disabled: bool,
}

/// Titles that open what is under them, in a card. It keeps by itself which are open, by their title or `part_id`, also
/// while a part is gone.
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
            id: None,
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

    /// An id for the part before it, so that it stays open and keeps the focus. For a title that changes, or that two parts
    /// have.
    pub fn part_id(mut self, id: impl Into<ElementId>) -> Self {
        if let Some(part) = self.parts.last_mut() {
            part.id = Some(id.into());
        }
        self
    }

    /// Opening a part closes the others.
    pub fn one_at_a_time(mut self) -> Self {
        self.one = true;
        self
    }
}

// The id of each part: its own, else its title. Equal ones go by their order.
fn part_ids(parts: &[Part]) -> Vec<ElementId> {
    let mut seen = HashMap::new();
    let ids = parts.iter().map(|part| {
        let n: &mut u64 = seen
            .entry((part.id.clone(), part.id.is_none().then(|| part.title.clone())))
            .or_default();
        *n += 1;
        match &part.id {
            Some(id) => ElementId::NamedChild(Arc::new(id.clone()), format!("part-{n}").into()),
            None => ElementId::NamedInteger(part.title.clone(), *n),
        }
    });
    ids.collect()
}

// Puts the parts that are new in `open`, as they say. With `one`, a part that stood open closes one that comes open.
fn settle(open: &mut HashMap<ElementId, bool>, ids: &[ElementId], parts: &[Part], one: bool) {
    let shown = || ids.iter().zip(parts).filter(|(_, part)| !part.disabled);
    let stood = shown().find(|(id, _)| open.get(id) == Some(&true));
    for (id, part) in shown() {
        open.entry(id.clone()).or_insert(part.open);
    }
    if one && let Some((keep, _)) = stood.or_else(|| shown().find(|(id, _)| open[*id])) {
        open.iter_mut().for_each(|(id, open)| *open = id == keep);
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let one = self.one;
        let n = self.parts.len();
        let ids = part_ids(&self.parts);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| HashMap::new());
        state.update(cx, |open, _| settle(open, &ids, &self.parts, one));
        let open = state.read(cx).clone();
        let own = self.id.clone();
        let parts = self.parts.into_iter().zip(ids).enumerate().map(|(i, (part, id))| {
            let on = !part.disabled && open.get(&id) == Some(&true);
            let state = state.clone();
            let off = part.disabled;
            let key = ElementId::from((own.clone(), format!("focus {id}")));
            let head = div()
                .id(id.clone())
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
                .text_color(faded(c.fg_strong, off))
                .child(icon(
                    if on { "chevron-down" } else { "chevron-right" },
                    tokens::ICON,
                    faded(c.fg_muted, off),
                ))
                .child(div().flex_1().min_w_0().child(part.title))
                .focus_visible(move |d| d.border_color(c.focus))
                .when(!off, |d| {
                    d.cursor_pointer()
                        .hover(move |d| d.bg(c.list_hover))
                        .active(pressed(c.list_hover, &c))
                        .on_click(move |_, _, cx| {
                            state.update(cx, |open, cx| {
                                if one {
                                    open.values_mut().for_each(|open| *open = false);
                                }
                                open.insert(id.clone(), !on);
                                cx.notify();
                            });
                        })
                });
            let head = kit::round_ends(head, i == 0, i + 1 == n && !on);
            let head = tip_stop(head, &key, None, None, off, window, cx);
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

/// A tree of rows with an icon each. The state is gpui-kit's, and it tells the app what is chosen. Tab stops at it once.
/// ↑ and ↓ move in it, → and ← open and close a folder, Home and End go to the ends, and letters go to the next row whose
/// name starts with them. A name that is cut shows in full in a tooltip, under the pointer and on the row the keys are on.
/// `icon_of` gives the codicon of an item, with whether it is open. Give it a height.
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
    let at = Rc::new(RefCell::new(None));
    let marked: At = at.clone();
    let kit = KitTree::new(state, move |i, entry, chosen, window, cx| {
        let c = Theme::of(cx).c;
        let item = entry.item();
        let open = entry.is_expanded();
        let arrow = match (entry.is_folder(), open) {
            (true, true) => icon("chevron-down", tokens::ICON_SMALL, c.fg_muted).into_any_element(),
            (true, false) => icon("chevron-right", tokens::ICON_SMALL, c.fg_muted).into_any_element(),
            _ => div().flex_none().size(tokens::ICON_SMALL).into_any_element(),
        };
        let keys = marked
            .borrow()
            .clone()
            .filter(|(at, _)| *at == i)
            .map(|(_, focus)| focus);
        let here = keys.is_some();
        let cut = Cut::default();
        let row = ListItem::new(i)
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
                    .child(kit::name_in(item.label.clone(), &cut).flex_1()),
            );
        // The focus stays on the tree.
        tip_row(row, item.label.clone(), cut, keys)
    });
    Tree {
        state: state.clone(),
        kit,
        style: StyleRefinement::default(),
        label: None,
        at,
    }
}

// The row that shows the focus, and the focus of the tree, for the rows as they are drawn.
type At = Rc<RefCell<Option<(usize, FocusHandle)>>>;

/// Folders and what is in them, made with [`tree`].
#[derive(IntoElement)]
#[must_use]
pub struct Tree {
    state: Entity<TreeState>,
    kit: KitTree,
    style: StyleRefinement,
    label: Option<SharedString>,
    at: At,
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
    letters: Letters,
}

fn entries(state: &TreeState) -> impl DoubleEndedIterator<Item = (usize, &TreeEntry)> {
    let len = (0..).take_while(|i| state.entry(*i).is_some()).count();
    (0..len)
        .filter_map(|i| Some((i, state.entry(i)?)))
        .filter(|(_, entry)| !entry.is_disabled())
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
            let now = cx.background_executor().now();
            let tree = state.read(cx);
            let names: Vec<_> = entries(tree)
                .map(|(i, entry)| (i, entry.item().label.clone()))
                .collect();
            let at = tree.selected_index();
            let found = keys.update(cx, |keys, _| {
                let typed = keys.letters.add(key, now)?;
                Some(find(names.into_iter(), typed, at))
            });
            let Some(to) = found else { return false };
            to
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
        at.replace(here.map(|here| (here, focus.clone())));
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
        for (places, pages) in PLACES
            .into_iter()
            .flat_map(|places| (0..20).map(move |pages| (places, pages)))
        {
            for at in 0..pages {
                let row = shown(at, pages, places);
                assert_eq!(row.len(), pages.min(places), "{at} of {pages}");
                assert_eq!(row.len(), place_widths(pages, places, tokens::H_CONTROL).len());
                assert!(row.contains(&Some(at)), "{at} of {pages}: {row:?}");
                if places >= 5 {
                    assert_eq!((row[0], row[row.len() - 1]), (Some(0), Some(pages - 1)));
                }
                let numbers: Vec<_> = row.iter().flatten().collect();
                assert!(numbers.is_sorted_by(|a, b| a < b), "{row:?}");
            }
        }
        // A page past the end, as after a filter.
        assert_eq!(shown(50, 9, 7)[6], Some(8));
    }
}
