// Cards in columns, one column for each state.
use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::IconButton;
use crate::keys;
use crate::kit::{self, icon};
use crate::press::pressed;
use crate::prop::Prop;
use crate::reveal::{follow_focus, follow_focus_sideways};
use crate::theme::Theme;
use crate::tokens;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Put = Rc<dyn Fn(&str, &str, &mut Window, &mut App)>;

const CONTEXT: &str = "Board";
// The least a column is wide. More than fit scroll sideways.
const LANE_W: Pixels = px(220.);

/// A card of a [`Lane`]: a title on at most three lines, a muted line over it and what is known of it under it.
///
/// ```
/// # use tilework_gpui::*;
/// # fn example() -> BoardCard {
/// BoardCard::new("cabin", "Book the cabin")
///     .meta("Before 3 May")
///     .prop(Prop::new("cabin-trip", "Lofoten").icon("hexagon"))
///     .on_click(|_, _, _| println!("opened"))
/// # }
/// ```
#[must_use]
pub struct BoardCard {
    id: SharedString,
    title: SharedString,
    meta: Option<SharedString>,
    props: Vec<Prop>,
    on: bool,
    click: Option<Click>,
}

impl fmt::Debug for BoardCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoardCard")
            .field("id", &self.id)
            .field("title", &self.title)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl BoardCard {
    /// A card with this title. Its id is its own in the whole board.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            meta: None,
            props: vec![],
            on: false,
            click: None,
        }
    }

    /// Muted text over the title, such as a date.
    pub fn meta(mut self, text: impl Into<SharedString>) -> Self {
        self.meta = Some(text.into());
        self
    }

    /// One thing that is known of it, under the title.
    pub fn prop(mut self, prop: Prop) -> Self {
        self.props.push(prop);
        self
    }

    /// Whether this is the card that is open.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// What a press does: open what the card stands for.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }

    fn draw(self, board: &SharedString, moves: bool, cx: &App) -> AnyElement {
        let c = Theme::of(cx).c;
        let on = self.on;
        let card = div()
            .id(self.id.clone())
            .role(Role::ListItem)
            .aria_label(self.title.clone())
            .aria_selected(on)
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .gap(tokens::SPACE_4)
            .p(tokens::SPACE_12)
            .rounded(tokens::R_CONTROL)
            .border_1()
            .border_color(if on { c.accent } else { c.border_card })
            .bg(c.background_lane_card)
            .overflow_hidden()
            .text_size(tokens::TEXT_SMALL)
            .children(
                self.meta
                    .map(|meta| div().text_size(tokens::TEXT_META).text_color(c.fg_muted).child(meta)),
            )
            .child(
                div()
                    .line_clamp(3)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(self.title.clone()),
            )
            .when(!self.props.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .pt(tokens::SPACE_4)
                        .gap(tokens::SPACE_4)
                        .children(self.props),
                )
            })
            .when(moves, |d| {
                let held = Held {
                    board: board.clone(),
                    card: self.id,
                };
                let title = self.title;
                d.on_drag(held, move |_, _, _, cx| cx.new(|_| kit::Dragged::new(title.clone())))
            });
        let Some(click) = self.click else {
            return card.into_any_element();
        };
        let card = card
            .cursor_pointer()
            .hover(|d| d.bg(c.card_hover))
            .active(pressed(c.card_hover, &c));
        kit::stop_on(card, on, &c, cx)
            .on_click(move |e, w, cx| click(e, w, cx))
            .into_any_element()
    }
}

// What is dragged. A card goes only into a column of its own board.
#[derive(Clone)]
struct Held {
    board: SharedString,
    card: SharedString,
}

/// A column of a [`Board`] with the cards of one state.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> Lane {
/// Lane::new("booked", "Booked")
///     .mark("mark-done", c.ok)
///     .count(12)
///     .cards([BoardCard::new("train", "Night train to Bodø")])
/// # }
/// ```
#[must_use]
pub struct Lane {
    id: SharedString,
    label: SharedString,
    mark: Option<(SharedString, Hsla)>,
    count: Option<usize>,
    add: Option<(SharedString, Click)>,
    cards: Vec<BoardCard>,
    foot: Option<AnyElement>,
}

impl fmt::Debug for Lane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Lane")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("cards", &self.cards)
            .finish_non_exhaustive()
    }
}

impl Lane {
    /// An empty column with this name.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            mark: None,
            count: None,
            add: None,
            cards: vec![],
            foot: None,
        }
    }

    /// The icon of its state, in its colour.
    pub fn mark(mut self, name: impl Into<SharedString>, color: Hsla) -> Self {
        self.mark = Some((name.into(), color));
        self
    }

    /// How many there are, also of those that do not show.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }

    /// Adds a button that makes a new card in this column. `label` is what it does, such as "New task".
    pub fn on_add(
        mut self,
        label: impl Into<SharedString>,
        add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.add = Some((label.into(), Rc::new(add)));
        self
    }

    /// Its cards, from the top.
    pub fn cards(mut self, cards: impl IntoIterator<Item = BoardCard>) -> Self {
        self.cards.extend(cards);
        self
    }

    /// What stands under the cards, such as a [`nav::load_more`](crate::nav::load_more).
    pub fn foot(mut self, el: impl IntoElement) -> Self {
        self.foot = Some(el.into_any_element());
        self
    }

    fn draw(self, board: &SharedString, put: Option<Put>, window: &mut Window, cx: &mut App) -> AnyElement {
        let c = Theme::of(cx).c;
        let own = ElementId::from(SharedString::from(format!("{board}-{}", self.id)));
        let kept = window.use_keyed_state(own.clone(), cx, |_, cx| (ScrollHandle::new(), cx.focus_handle()));
        let (scroll, focus) = kept.read(cx).clone();
        let name = kit::counted(&self.label, self.count);
        let add = self.add.map(|(label, add)| {
            IconButton::new(SharedString::from(format!("{board}-{}-add", self.id)), label, "add")
                .on_click(move |e, w, cx| add(e, w, cx))
        });
        let head = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_8)
            .h(tokens::ROW_H)
            .pl(tokens::SPACE_12)
            .pr(tokens::SPACE_4)
            .children(self.mark.map(|(name, color)| icon(&name, tokens::ICON_ROW, color)))
            .child(
                div()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.fg_strong)
                    .child(kit::cut(self.label)),
            )
            .children(
                self.count
                    .map(|n| div().flex_none().text_color(c.fg_muted).child(n.to_string())),
            )
            .child(div().flex_1())
            .children(add);
        let moves = put.is_some();
        let cards: Vec<_> = self.cards.into_iter().map(|card| card.draw(board, moves, cx)).collect();
        let list = div()
            .id("cards")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(tokens::SPACE_6)
            .px(tokens::SPACE_6)
            .pb(tokens::SPACE_12)
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&scroll)
            .children(cards)
            .children(self.foot);
        let (to, here) = (self.id, board.clone());
        let lane = div()
            .id(own)
            .role(Role::List)
            .aria_label(name)
            .flex()
            .flex_col()
            .flex_1()
            .min_w(LANE_W)
            .h_full()
            .rounded(tokens::R_CONTROL)
            .bg(c.background_lane)
            .text_size(tokens::TEXT_SMALL)
            .child(head)
            .child(follow_focus(list, &scroll))
            .when_some(put, |d, put| {
                let over = here.clone();
                d.can_drop(move |held, _, _| held.downcast_ref::<Held>().is_some_and(|held| held.board == here))
                    .drag_over::<Held>(move |d, held, _, _| if held.board == over { d.bg(c.list_hover) } else { d })
                    .on_drop(move |held: &Held, window, cx| put(&held.card, &to, window, cx))
            });
        keys::over_own(lane, CONTEXT, &scroll, &focus).into_any_element()
    }
}

/// Cards in columns, one for each state. Each column scrolls by itself, and more columns than fit scroll sideways. It is as
/// high as what it is in. Tab goes from column to column, the arrow keys move over the cards and Enter opens one.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(planned: Lane, booked: Lane) -> impl IntoElement {
/// Board::new("trip", "The trip")
///     .lane(planned)
///     .lane(booked)
///     .on_move(|card, lane, _, _| println!("{card} goes to {lane}"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Board {
    id: SharedString,
    label: SharedString,
    lanes: Vec<Lane>,
    put: Option<Put>,
}

impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Board")
            .field("id", &self.id)
            .field("lanes", &self.lanes)
            .finish_non_exhaustive()
    }
}

impl Board {
    /// An empty board. `label` is what a screen reader calls it.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            lanes: vec![],
            put: None,
        }
    }

    /// One more column, at the right.
    pub fn lane(mut self, lane: Lane) -> Self {
        self.lanes.push(lane);
        self
    }

    /// Cards can be dragged to another column. It gets the ids of the card and of the column. Let the user do the same
    /// without a mouse, such as in the menu of what the card opens.
    pub fn on_move(mut self, put: impl Fn(&str, &str, &mut Window, &mut App) + 'static) -> Self {
        self.put = Some(Rc::new(put));
        self
    }
}

impl RenderOnce for Board {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        let (id, put) = (self.id, self.put);
        let lanes: Vec<_> = self
            .lanes
            .into_iter()
            .map(|lane| lane.draw(&id, put.clone(), window, cx))
            .collect();
        let row = div()
            .id(id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex()
            .gap(tokens::SPACE_6)
            .size_full()
            .min_w_0()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .children(lanes);
        follow_focus_sideways(kit::sideways(row, &scroll), &scroll)
    }
}
