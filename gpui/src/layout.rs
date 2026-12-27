// Whole pages, laid out by what they are for.
use std::fmt;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::kit;
use crate::nav::Breadcrumbs;

use crate::theme::Theme;
use crate::tokens;

// The least width of what a detail page says. With less room its facts stand over that, under the title.
const WORDS_W: Pixels = px(420.);
// The facts beside it.
const FACTS_W: Pixels = px(220.);
const NAME_W: Pixels = px(72.);
// Both, the space between them and the edges.
const DETAIL_W: Pixels = px(1012.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    List,
    Board,
    Detail,
    Settings,
}

/// A whole page with its title, actions and content in their places. Pick the shape by what people do there:
/// [`list`](Self::list) to find and open one of many, [`board`](Self::board) to move work along,
/// [`detail`](Self::detail) to read and change one thing, [`settings`](Self::settings) to set how something works.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::prelude::*;
/// # fn example() -> impl IntoElement {
/// PageLayout::list("trips", "Trips")
///     .action(Button::new("new", "New trip").primary())
///     .tool(Choices::pills("view", "View", ["All", "Mine"], 0))
///     .child(GroupHeader::new("booked", "Booked").count(2))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct PageLayout {
    id: SharedString,
    title: SharedString,
    shape: Shape,
    about: Option<SharedString>,
    way: Option<Breadcrumbs>,
    actions: Vec<AnyElement>,
    tools: Vec<AnyElement>,
    facts: Vec<(SharedString, AnyElement)>,
    parts: Vec<AnyElement>,
}

impl fmt::Debug for PageLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PageLayout")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("shape", &self.shape)
            .finish_non_exhaustive()
    }
}

impl ParentElement for PageLayout {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.extend(elements);
    }
}

impl PageLayout {
    fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, shape: Shape) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            shape,
            about: None,
            way: None,
            actions: Vec::new(),
            tools: Vec::new(),
            facts: Vec::new(),
            parts: Vec::new(),
        }
    }

    /// Many things of one kind. The rows fill the page from edge to edge and scroll under the title. Put a
    /// [`GroupHeader`](crate::GroupHeader) over those with the same state.
    pub fn list(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title, Shape::List)
    }

    /// Work that moves from one state to the next. Its child is a [`Board`](crate::Board), which fills the page and scrolls
    /// by itself.
    pub fn board(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title, Shape::Board)
    }

    /// One thing: its title and content to read, and its [`fact`](Self::fact)s beside them, or under the title in a narrow page.
    pub fn detail(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title, Shape::Detail)
    }

    /// Groups of settings in a column in the middle. Each child is a [`kit::group`](crate::kit::group).
    pub fn settings(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self::new(id, title, Shape::Settings)
    }

    /// One muted line under the title of a detail or settings page.
    pub fn about(mut self, text: impl Into<SharedString>) -> Self {
        self.about = Some(text.into());
        self
    }

    /// The way back, in the bar over the page. A list or board shows it in place of its title.
    pub fn way(mut self, way: Breadcrumbs) -> Self {
        self.way = Some(way);
        self
    }

    /// Adds a button at the right of the bar. The main one comes last.
    pub fn action(mut self, el: impl IntoElement) -> Self {
        self.actions.push(el.into_any_element());
        self
    }

    /// Adds something to the line under the bar that changes what a list or board shows: its views as
    /// [`Choices::pills`](crate::Choices::pills), or a [`FilterBar`](crate::FilterBar).
    pub fn tool(mut self, el: impl IntoElement) -> Self {
        self.tools.push(el.into_any_element());
        self
    }

    /// Adds a fact about the one thing of a detail page, such as its state, with a [`Prop`](crate::Prop) that changes it.
    pub fn fact(mut self, name: impl Into<SharedString>, value: impl IntoElement) -> Self {
        self.facts.push((name.into(), value.into_any_element()));
        self
    }
}

impl RenderOnce for PageLayout {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let fills = matches!(self.shape, Shape::List | Shape::Board);
        let title = self.title;
        let start = match self.way {
            Some(way) => Some(way.into_any_element()),
            None if fills => Some(
                kit::cut_heading(title.clone())
                    .text_size(tokens::TEXT_TITLE)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .into_any_element(),
            ),
            None => None,
        };
        let mut actions = self.actions;
        // A settings page has no bar of its own, so its actions stand beside the title.
        let beside = if start.is_none() {
            std::mem::take(&mut actions)
        } else {
            Vec::new()
        };
        let bar = start.map(|start| {
            kit::page_bar(&c)
                .when(!self.tools.is_empty(), |d| d.border_b_0())
                .child(div().flex_1().min_w_0().child(start))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(tokens::SPACE_8)
                        .children(actions),
                )
        });
        let tools = (!self.tools.is_empty()).then(|| {
            div()
                .flex()
                .flex_none()
                .flex_wrap()
                .items_center()
                .gap(tokens::SPACE_8)
                .px(tokens::SPACE_16)
                .pb(tokens::SPACE_12)
                .border_b_1()
                .border_color(c.border)
                .children(self.tools.into_iter().map(|tool| div().max_w_full().child(tool)))
        });
        let id = self.id;
        let body = match self.shape {
            Shape::Board => div()
                .size_full()
                .p(tokens::SPACE_12)
                .children(self.parts)
                .into_any_element(),
            Shape::List => kit::page(
                id.clone(),
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .p(tokens::SPACE_8)
                    .gap(tokens::SPACE_2)
                    .children(self.parts),
            )
            .into_any_element(),
            Shape::Settings => {
                let head = kit::title_bar(title, self.about.map(Into::into), &c).children(beside);
                kit::page(id.clone(), kit::column().child(head).children(self.parts)).into_any_element()
            }
            Shape::Detail => {
                let head = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(kit::item_title(title, &c))
                            .children(self.about.map(|t| div().text_color(c.fg_muted).child(t))),
                    )
                    .children(beside);
                let words = div()
                    .flex()
                    .flex_col()
                    .flex_grow_1()
                    .flex_basis(WORDS_W)
                    .min_w_0()
                    .max_w(tokens::W_READING)
                    .gap(tokens::SPACE_24)
                    .children(self.parts);
                let facts = (!self.facts.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .w(FACTS_W)
                        .max_w_full()
                        .gap(tokens::SPACE_4)
                        .children(self.facts.into_iter().map(|(name, value)| {
                            div()
                                .flex()
                                .items_center()
                                .min_h(tokens::H_LIST)
                                .gap(tokens::SPACE_8)
                                .child(
                                    div()
                                        .flex_none()
                                        .w(NAME_W)
                                        .text_size(tokens::TEXT_SMALL)
                                        .text_color(c.fg_muted)
                                        .child(kit::cut(name)),
                                )
                                .child(div().flex().flex_1().min_w_0().child(value))
                        }))
                });
                // Lines of a reversed wrap start at the bottom, so the facts come over the words when they have no room
                // beside them.
                let both = div()
                    .flex()
                    .flex_wrap_reverse()
                    .items_end()
                    .gap_x(tokens::SPACE_48)
                    .gap_y(tokens::SPACE_24)
                    .child(words)
                    .children(facts);
                let all = div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .max_w(DETAIL_W)
                    .mx_auto()
                    .px(tokens::SPACE_32)
                    .pt(tokens::SPACE_32)
                    .pb(tokens::SPACE_48)
                    .gap(tokens::SPACE_24)
                    .child(head)
                    .child(both);
                kit::page(id.clone(), all).into_any_element()
            }
        };
        div()
            .id(ElementId::from((ElementId::from(id), "layout")))
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .children(bar)
            .children(tools)
            .child(div().flex_1().min_h_0().min_w_0().child(body))
    }
}
