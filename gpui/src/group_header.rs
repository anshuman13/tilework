// The line over the rows that have the same state.
use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::IconButton;
use crate::kit::{self, icon};
use crate::press::pressed;
use crate::shape::{Place, Tint};
use crate::theme::Theme;
use crate::tip::{Cut, tip_if, tip_stop};
use crate::tokens;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The line over rows that have something in common, such as their state: its mark, its name and how many they are, on a
/// quiet ground. In a long list without cards it parts the groups better than a [`kit::section`](crate::kit::section).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// GroupHeader::new("booked", "Booked")
///     .mark("mark-done", c.ok)
///     .count(3)
///     .on_add("New booking", |_, _, _| println!("new"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct GroupHeader {
    id: SharedString,
    label: SharedString,
    mark: Option<(SharedString, Hsla)>,
    count: Option<usize>,
    tinted: bool,
    add: Option<(SharedString, Click)>,
    fold: Option<(bool, Click)>,
}

impl fmt::Debug for GroupHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GroupHeader")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("count", &self.count)
            .finish_non_exhaustive()
    }
}

impl GroupHeader {
    /// A line with this name.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            mark: None,
            count: None,
            tinted: false,
            add: None,
            fold: None,
        }
    }

    /// The icon of what the rows have in common, in its colour.
    pub fn mark(mut self, name: impl Into<SharedString>, color: Hsla) -> Self {
        self.mark = Some((name.into(), color));
        self
    }

    /// How many rows there are. A screen reader says it after the name.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }

    /// Tints the ground in the colour of the mark, all of it or from the left, as the [shape](crate::shape) of the theme
    /// says.
    pub fn tinted(mut self) -> Self {
        self.tinted = true;
        self
    }

    /// Adds a button at the end that makes a new row in this group. `label` is what it does, such as "New task".
    pub fn on_add(
        mut self,
        label: impl Into<SharedString>,
        add: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.add = Some((label.into(), Rc::new(add)));
        self
    }

    /// A press closes the group or opens it again. Draw its rows only while it is `open`. An arrow shows which it is.
    pub fn on_fold(mut self, open: bool, fold: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.fold = Some((open, Rc::new(fold)));
        self
    }
}

impl RenderOnce for GroupHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let s = shape.group_header;
        let ground = (s.ground)(&c);
        let cut = Cut::default();
        let id = ElementId::from(self.id.clone());
        let around = SharedString::from(format!("{}-around", self.id));
        let tint = self.mark.as_ref().filter(|_| self.tinted).map(|(_, color)| {
            let color = color.opacity(s.tint_part);
            match s.tint {
                Tint::Flat => Background::from(color),
                Tint::Fading => {
                    // Without a ground the tint fades to nothing.
                    let (from, to) = if ground.is_transparent() {
                        (color, color.opacity(0.))
                    } else {
                        (ground.blend(color), ground)
                    };
                    linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, 1.))
                }
            }
        });
        let arrow = self.fold.as_ref().map(|(open, _)| {
            let name = if *open { s.arrow_open } else { s.arrow_shut };
            div()
                .flex_none()
                .mr(s.arrow_gap)
                .opacity(s.arrow_rest)
                .group_hover(around.clone(), |d| d.opacity(1.))
                .child(icon(name, s.arrow_size, c.fg_muted))
        });
        let (first, last) = match s.arrow {
            Place::Start => (arrow, None),
            Place::End => (None, arrow),
        };
        let name = div()
            .id(id.clone())
            .aria_label(kit::counted(&self.label, self.count))
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(s.gap)
            .h_full()
            .pl(s.start)
            .pr(tokens::SPACE_8)
            .rounded(s.radius)
            .border_1()
            .border_color(transparent_black())
            .children(first)
            .children(self.mark.map(|(name, color)| icon(&name, s.icon, color)))
            .child(
                kit::name_in(self.label.clone(), &cut)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color((s.text)(&c)),
            )
            .children(
                self.count
                    .map(|n| div().flex_none().text_color(c.fg_muted).child(n.to_string())),
            );
        let name = tip_if(name, self.label, cut);
        let name = match self.fold {
            None => name.role(Role::Heading).into_any_element(),
            Some((open, fold)) => {
                let hover = (s.hover)(&c);
                let name = name
                    .role(Role::Button)
                    .aria_expanded(open)
                    .cursor_pointer()
                    .hover(|d| d.bg(hover))
                    .active(pressed(hover, &c))
                    .focus_visible(move |d| d.border_color(c.focus))
                    .children(last)
                    .on_click(move |e, w, cx| fold(e, w, cx));
                tip_stop(name, &id, None, None, false, window, cx).into_any_element()
            }
        };
        let add = self.add.map(|(label, add)| {
            let button = IconButton::new(SharedString::from(format!("{}-add", self.id)), label, "add");
            if s.small_button { button.small() } else { button }.on_click(move |e, w, cx| add(e, w, cx))
        });
        let line = div()
            .absolute()
            .bottom_0()
            .left_0()
            .right_0()
            .h(tokens::LINE)
            .bg((s.line)(&c));
        div()
            .group(around)
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .min_w_0()
            .gap(s.button_gap)
            .h(s.height)
            .pr(if add.is_some() { s.button_end } else { s.end })
            .rounded(s.radius)
            .bg(ground)
            .when_some(tint, |d, tint| d.bg(tint))
            .text_size(tokens::TEXT_SMALL)
            .child(name)
            .children(add)
            .child(line)
    }
}
