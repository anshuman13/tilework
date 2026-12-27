// What can be done with the rows that are picked, in a bar that floats over the foot of their list.
use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::button::IconButton;
use crate::hooks::hooks;
use crate::said::news;
use crate::theme::Theme;
use crate::tokens;
use crate::toolbar::toolbar;

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// What can be done with the rows that are picked, in a bar that floats over the foot of the page. It says how many they
/// are and shows only while there are any. Put it last in a `relative` area around the list. A
/// [`Selection`](crate::Selection) holds the picked rows.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(picked: &Selection) -> impl IntoElement {
/// ActionBar::new("picked", picked.len(), |_, _, _| println!("none"))
///     .child(Button::new("move", "Move").quiet().icon("folder"))
///     .child(Button::new("archive", "Archive").primary())
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct ActionBar {
    id: SharedString,
    n: usize,
    none: Click,
    actions: Vec<AnyElement>,
}

impl fmt::Debug for ActionBar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActionBar")
            .field("id", &self.id)
            .field("n", &self.n)
            .finish_non_exhaustive()
    }
}

impl ActionBar {
    /// A bar for `n` picked rows. `none` runs when its close button is pressed: pick none then.
    pub fn new(
        id: impl Into<SharedString>,
        n: usize,
        none: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            n,
            none: Rc::new(none),
            actions: vec![],
        }
    }
}

impl ParentElement for ActionBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for ActionBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.n == 0 {
            return div();
        }
        let Theme { c, shape, .. } = *Theme::of(cx);
        let s = shape.action_bar;
        let strings = hooks().strings;
        let words = (strings.picked)(self.n);
        let none = self.none;
        let cross = IconButton::new(
            SharedString::from(format!("{}-none", self.id)),
            strings.pick_none,
            "close",
        )
        .on_click(move |e, w, cx| none(e, w, cx));
        let cross = if s.round_cross { cross.plain() } else { cross };
        let bar = toolbar(self.id, words.clone(), &c)
            // It may take a second line, so its ends are as round as those of one line.
            .rounded(s.radius)
            .min_h(s.height)
            .border_1()
            .border_color(c.border_strong)
            .bg(c.surf_overlay)
            .shadow_lg()
            .occlude()
            .gap(s.gap)
            .py(tokens::SPACE_6)
            .pl(s.start)
            .pr(s.end)
            .text_size(s.text)
            .text_color(c.fg_strong)
            .child(
                div()
                    .flex_none()
                    .pr(s.words_gap)
                    .when_some(s.weight, |d, weight| d.font_weight(weight))
                    .child(news(words)),
            )
            .children(self.actions)
            .child(cross);
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(s.foot)
            .px(tokens::SPACE_16)
            .flex()
            .justify_center()
            .child(bar)
    }
}
