// One thing that is known of a row or card, such as its project.
use std::f32::consts::TAU;
use std::fmt;
use std::rc::Rc;

use gpui_kit::component::Selectable;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::kit::{self, icon};
use crate::press::pressed;
use crate::theme::Theme;
use crate::tip::{Cut, tip_if, tip_stop};
use crate::tokens;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

// The most a chip is wide before its text is cut, and the line of its ring.
const MOST_W: Pixels = px(200.);
const RING: Pixels = px(1.5);
// Between the size of small text and that of a note.
const TEXT: Pixels = px(12.5);
const END: Pixels = px(9.);

/// One thing that is known of a row or card, such as its project, in a small outlined chip. It only tells, until it has an
/// `on_click` or opens a [`SearchMenu`](crate::SearchMenu) to change it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// div()
///     .flex()
///     .gap(tokens::SPACE_4)
///     .child(Prop::new("steps", "2 of 4").done(0.5))
///     .child(Prop::new("trip", "Lofoten").icon("hexagon"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Prop {
    id: ElementId,
    text: SharedString,
    icon: Option<(SharedString, Option<Hsla>)>,
    done: Option<f32>,
    click: Option<Click>,
    open: bool,
    // Whether what it opens is open, for one that opens something.
    expanded: Option<bool>,
}

impl fmt::Debug for Prop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Prop")
            .field("id", &self.id)
            .field("text", &self.text)
            .field("done", &self.done)
            .finish_non_exhaustive()
    }
}

impl Prop {
    /// A chip with this text. A long one is cut and shows in full in a tooltip.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            icon: None,
            done: None,
            click: None,
            open: false,
            expanded: None,
        }
    }

    /// A codicon before the text that says what is told.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some((name.into(), None));
        self
    }

    /// An icon in a colour of its own, such as the mark of a state.
    pub fn mark(mut self, name: impl Into<SharedString>, color: Hsla) -> Self {
        self.icon = Some((name.into(), Some(color)));
        self
    }

    /// A ring before the text, filled as far as this part of 1.
    pub fn done(mut self, part: f32) -> Self {
        self.done = Some(part.clamp(0., 1.));
        self
    }

    /// Makes it a button that changes what it tells.
    pub fn on_click(mut self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(click));
        self
    }
}

impl Selectable for Prop {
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

// A ring that is filled from the top, clockwise.
fn ring(part: f32, line: Hsla, fill: Hsla) -> Div {
    let size = tokens::ICON;
    let whole = part > 0.995;
    let base = div()
        .flex_none()
        .size(size)
        .rounded_full()
        .border(RING)
        .border_color(if whole { fill } else { line });
    if whole || part <= 0. {
        return base;
    }
    let arc = canvas(
        |_, _, _| (),
        move |b, (), window, _| {
            let r = (b.size.width - RING) / 2.;
            let (middle, angle) = (b.center(), part * TAU);
            let end = middle + point(r * angle.sin(), -r * angle.cos());
            let mut path = PathBuilder::stroke(RING);
            path.move_to(middle - point(px(0.), r));
            path.arc_to(point(r, r), px(0.), part > 0.5, true, end);
            if let Ok(path) = path.build() {
                window.paint_path(path, fill);
            }
        },
    );
    // A border is painted over what is inside it, so the arc stands beside the ring.
    div()
        .relative()
        .flex_none()
        .size(size)
        .child(base)
        .child(arc.absolute().inset_0())
}

impl RenderOnce for Prop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let opens = self.expanded.is_some();
        let presses = opens || self.click.is_some();
        let lit = self.open || self.expanded == Some(true);
        let cut = Cut::default();
        let chip = div()
            .id(self.id.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(tokens::SPACE_6)
            .h(tokens::HEIGHT_SMALL)
            .max_w(MOST_W)
            .pl(tokens::SPACE_8)
            .pr(END)
            .rounded_full()
            .border_1()
            .border_color(c.border_card)
            .text_size(TEXT)
            .font_weight(FontWeight::MEDIUM)
            .text_color(c.fg_muted)
            .when(lit, |d| d.bg(c.list_hover))
            .children(self.done.map(|part| ring(part, c.border_strong, c.accent)))
            .children(
                self.icon
                    .map(|(name, color)| icon(&name, tokens::ICON, color.unwrap_or(c.fg_muted))),
            )
            .child(kit::name_in(self.text.clone(), &cut));
        if !presses {
            return tip_if(chip, self.text, cut).into_any_element();
        }
        let chip = chip
            .role(Role::Button)
            .aria_label(self.text.clone())
            .when_some(self.expanded, |d, open| d.aria_expanded(open))
            .cursor_pointer()
            .hover(|d| d.bg(c.list_hover))
            .active(pressed(c.list_hover, &c))
            .focus_visible(move |d| d.border_color(c.focus))
            .when_some(self.click, |d, click| {
                d.on_click(move |e, w, cx| {
                    // Not a press on the row around it too.
                    cx.stop_propagation();
                    click(e, w, cx);
                })
            });
        let chip = tip_stop(chip, &self.id, None, None, false, window, cx);
        tip_if(chip, self.text, cut).into_any_element()
    }
}
