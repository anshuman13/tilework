// A page: its scroll, column, titles and sections.
use std::fmt;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::button::icon_still;
use super::text::{WORDS_W, full, shortened};
use crate::colours::Colors;
use crate::reveal::follow_focus;
use crate::said::{heading as title_of, said};
use crate::swipe::Swipe;
use crate::theme::Theme;
use crate::tokens;

/// The widest a page's column gets.
pub const COLUMN_W: Pixels = tokens::W_COLUMN;

/// The root of a window, with the colours and the font of everything in it. Its children are side by side.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::root(c).child(kit::side(px(260.), c)).child(kit::page("page", kit::column()))
/// # }
/// ```
pub fn root(c: &Colors) -> Div {
    div()
        .relative()
        .flex()
        .size_full()
        .bg(c.surf_bg)
        .text_color(c.fg)
        .font_family(tokens::FONT_UI)
        .text_size(tokens::TEXT_BODY)
}

/// The list at the left of a window, from top to bottom, in the first place of a `root`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::side(px(260.), c).p(tokens::SPACE_12).child(kit::section("Notes", c))
/// # }
/// ```
pub fn side(width: Pixels, c: &Colors) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(width)
        .h_full()
        .bg(c.surf_sidebar)
        .border_r_1()
        .border_color(c.border)
}

/// A page that scrolls, made with [`page`](crate::kit::page).
#[derive(IntoElement)]
#[must_use]
pub struct Page {
    id: ElementId,
    area: Stateful<Div>,
    scroll: Option<ScrollHandle>,
}

impl fmt::Debug for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Page").field("id", &self.id).finish_non_exhaustive()
    }
}

impl Styled for Page {
    fn style(&mut self) -> &mut StyleRefinement {
        self.area.style()
    }
}

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.area.extend(elements);
    }
}

impl InteractiveElement for Page {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.area.interactivity()
    }
}

impl StatefulInteractiveElement for Page {
    fn track_scroll(mut self, scroll: &ScrollHandle) -> Self {
        self.scroll = Some(scroll.clone());
        self
    }
}

impl RenderOnce for Page {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let own = window.use_keyed_state(ElementId::from((self.id, "scroll")), cx, |_, _| ScrollHandle::new());
        let scroll = self.scroll.unwrap_or_else(|| own.read(cx).clone());
        follow_focus(self.area.overflow_y_scroll().track_scroll(&scroll), &scroll)
    }
}

/// The scrolling page and its centred column. It scrolls to a control that Tab reaches.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::page("page", kit::column().child(kit::title_bar("Notes", None, c)))
/// # }
/// ```
pub fn page(id: impl Into<ElementId>, column: Div) -> Page {
    let id = id.into();
    let area = div().id(id.clone()).size_full().restrict_scroll_to_axis().child(column);
    Page { id, area, scroll: None }
}

/// Marks what scrolls sideways, so a swipe over it moves it and goes back or forward only from its end.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(scroll: &ScrollHandle) -> impl IntoElement {
/// kit::sideways(div().id("wide").overflow_x_scroll().track_scroll(scroll), scroll)
/// # }
/// ```
pub fn sideways(el: Stateful<Div>, scroll: &ScrollHandle) -> Stateful<Div> {
    let at = scroll.clone();
    el.track_scroll(scroll)
        .on_scroll(move |_, _, cx| cx.default_global::<Swipe>().over(&at))
}

/// The arrow a swipe shows at the window's edge once it is far enough to go back or forward.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// div().relative().size_full().child(kit::swipe_arrow(true, c))
/// # }
/// ```
pub fn swipe_arrow(back: bool, c: &Colors) -> Div {
    let arrow = icon_still(
        "swipe-arrow",
        if back { "arrow-left" } else { "arrow-right" },
        c.fg_muted,
    )
    .rounded_full()
    .bg(c.surf_bg)
    .border_1()
    .border_color(c.border_card);
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .map(|d| {
            if back {
                d.left(tokens::SPACE_16)
            } else {
                d.right(tokens::SPACE_16)
            }
        })
        .child(arrow)
}

/// The centred column of a page that scrolls as a whole, its parts 32px apart. Pass it to `page`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// kit::page("page", kit::column().child("One part").child("Another"))
/// # }
/// ```
pub fn column() -> Div {
    div()
        .flex()
        .flex_col()
        .w_full()
        .max_w(COLUMN_W)
        .mx_auto()
        .px(tokens::SPACE_32)
        .pt(tokens::SPACE_32)
        .pb(tokens::SPACE_48)
        .gap(tokens::SPACE_32)
}

/// A page whose header stays while the rest scrolls: `head` in the page's column over `body`, a `page` or a long list.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::held(kit::title_bar("Notes", None, c), kit::page("page", kit::body().child("The notes")))
/// # }
/// ```
pub fn held(head: impl IntoElement, body: impl IntoElement) -> Div {
    let head = div()
        .flex_none()
        .w_full()
        .max_w(COLUMN_W)
        .mx_auto()
        .px(tokens::SPACE_32)
        .pt(tokens::SPACE_24)
        .pb(tokens::SPACE_16)
        .child(head);
    div()
        .flex()
        .flex_col()
        .size_full()
        .child(head)
        .child(div().flex_1().min_h_0().child(body))
}

/// The column of a page under a held header.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// kit::held("The header", kit::page("page", kit::body().child("The notes")))
/// # }
/// ```
pub fn body() -> Div {
    column().pt(tokens::SPACE_4)
}

/// A large title of at most two lines over an optional muted line; actions go on the right with `.child`, or below in a
/// narrow page. A screen reader finds the title as a heading of level 1.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::title_bar("Notes", Some("12 notes".into()), c).child(kit::primary("add", "New note", "add", c))
/// # }
/// ```
pub fn title_bar(title: impl Into<SharedString>, sub: Option<String>, c: &Colors) -> Div {
    div().flex().flex_wrap().items_center().gap(tokens::SPACE_8).child(
        div()
            .flex()
            .flex_col()
            // An action that leaves the title less room goes below it.
            .flex_grow_1()
            .flex_basis(WORDS_W)
            .min_w_0()
            .gap(tokens::SPACE_2)
            .child(
                div()
                    .text_size(tokens::TEXT_LARGE_TITLE)
                    .line_height(tokens::LINE_TITLE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(page_title(title.into())),
            )
            .children(
                sub.filter(|s| !s.is_empty())
                    .map(|s| div().text_size(tokens::TEXT_BODY).text_color(c.fg_muted).child(said(s))),
            ),
    )
}

/// The bar over a page about one thing: [`Breadcrumbs`](crate::Breadcrumbs) at the left, its actions at the right. The
/// title is an [`item_title`] in the column under it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let way = Breadcrumbs::new("way").step("Trips", |_, _| println!("back")).here("Oslo");
/// kit::page_bar(c).child(way).child(Button::new("share", "Share"))
/// # }
/// ```
pub fn page_bar(c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(tokens::SPACE_8)
        .h(tokens::H_BAR)
        .px(tokens::SPACE_16)
        .border_b_1()
        .border_color(c.border)
}

/// The title of one thing that fills its page, on at most two lines. A screen reader finds it as a heading of level 1.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::item_title("Four days in Oslo", c)
/// # }
/// ```
pub fn item_title(title: impl Into<SharedString>, c: &Colors) -> Div {
    div()
        .text_size(tokens::TEXT_PAGE_TITLE)
        .line_height(tokens::LINE_TITLE)
        .font_weight(FontWeight::MEDIUM)
        .text_color(c.fg_strong)
        .child(page_title(title.into()))
}

/// The head of a page that has its own list beside it: what the page is, a line under it when there is
/// something to tell, and its actions on the right with `.child`, or below in a narrow page. A screen reader finds it as a
/// heading of level 1.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::heading("Notebooks", Some("Where your notes are kept".into()), c).child(kit::button("add", "New", c))
/// # }
/// ```
pub fn heading(title: impl Into<SharedString>, sub: Option<String>, c: &Colors) -> Div {
    div().flex().flex_wrap().items_center().gap(tokens::SPACE_12).child(
        div()
            .flex()
            .flex_col()
            // As in `title_bar`.
            .flex_grow_1()
            .flex_basis(WORDS_W)
            .min_w_0()
            .gap(tokens::SPACE_4)
            .child(
                div()
                    .text_size(tokens::TEXT_TITLE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(title_of(title, 1)),
            )
            .children(sub.map(|s| div().text_size(tokens::TEXT_BODY).text_color(c.fg).child(said(s)))),
    )
}

/// A section: its label row over its body, 8px apart. Actions go on the right with `.child`, or below in a narrow page. A screen reader finds the label as a heading of level 2.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::section("Today", c).child(kit::button("add", "Add", c))
/// # }
/// ```
pub fn section(label: impl Into<SharedString>, c: &Colors) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(tokens::SPACE_8)
        .min_h(px(24.))
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_muted)
        .child(SectionLabel(label.into()))
}

// The label takes the room beside the actions, which go below it where they would cut it to less than `WORDS_W`.
#[derive(IntoElement)]
struct SectionLabel(SharedString);

impl RenderOnce for SectionLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut style = window.text_style();
        style.font_weight = FontWeight::SEMIBOLD;
        let line = SharedString::from(self.0.replace('\n', " "));
        let run = style.to_run(line.len());
        let shaped = window.text_system().shape_line(line, tokens::TEXT_BODY, &[run], None);
        div()
            .flex_grow_1()
            .flex_basis(shaped.width().ceil().min(WORDS_W))
            .min_w_0()
            .text_size(tokens::TEXT_BODY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(Theme::of(cx).c.fg_strong)
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .child(title_of(self.0.clone(), 2))
            .child(full(self.0))
    }
}

/// A `section` label over its card or list.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::group(kit::section("Today", c), kit::empty("Nothing planned", c))
/// # }
/// ```
pub fn group(head: Div, body: impl IntoElement) -> Div {
    div().flex().flex_col().gap(tokens::SPACE_8).child(head).child(body)
}

// A page's title on at most two lines.
fn page_title(text: SharedString) -> Stateful<Div> {
    let too_long = |text: &SharedString, room: Pixels, window: &mut Window| {
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let run = style.to_run(text.len());
        let shaped = window
            .text_system()
            .shape_text(text.clone(), size, &[run], Some(room), None);
        shaped.is_ok_and(|lines| lines.iter().map(|l| l.wrap_boundaries().len() + 1).sum::<usize>() > 2)
    };
    shortened("page-title", text.clone(), title_of(text, 1), too_long).line_clamp(2)
}

/// A page and its note, which takes a strip of its own at the foot, so it hides no row and nothing above it moves.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(saved: bool, c: &Colors) -> impl IntoElement {
/// let note = saved.then(|| kit::note("Saved", c.ok, vec![], c));
/// kit::noted(kit::page("page", kit::column()), note)
/// # }
/// ```
pub fn noted(page: impl IntoElement, note: Option<Div>) -> Div {
    let note = note.map(|n| n.relative().bottom_0().flex_none().py(tokens::SPACE_8));
    div()
        .flex()
        .flex_col()
        .size_full()
        .child(div().flex_1().min_h_0().child(page))
        .children(note)
}
