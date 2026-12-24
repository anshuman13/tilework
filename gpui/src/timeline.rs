// What happened, one thing under the other, and what comes next.
use std::fmt;
use std::panic::Location;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::hooks::hooks;
use crate::kit::{WORDS_W, icon, line_width};
use crate::mark::Spinner;
use crate::said::{listed, said};
use crate::theme::Theme;
use crate::tokens;
use crate::tone::Tone;

enum Mark {
    Dot,
    Ring,
    Turning,
    Icon(SharedString),
}

/// One thing in a [`Timeline`].
#[must_use]
pub struct Moment {
    title: SharedString,
    when: Option<SharedString>,
    text: Option<SharedString>,
    mark: Mark,
    tone: Tone,
    more: Option<AnyElement>,
}

impl fmt::Debug for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Moment")
            .field("title", &self.title)
            .field("when", &self.when)
            .finish_non_exhaustive()
    }
}

impl Moment {
    /// Something that happened, with a dot before it.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            when: None,
            text: None,
            mark: Mark::Dot,
            tone: Tone::Neutral,
            more: None,
        }
    }

    /// The time or date, at the right, or below a title that it would leave too little room.
    pub fn when(mut self, when: impl Into<SharedString>) -> Self {
        self.when = Some(when.into());
        self
    }

    /// A muted line or more under the title.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// A codicon in place of the dot, by its name.
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.mark = Mark::Icon(name.into());
        self
    }

    /// What it is about, which gives the dot or icon its colour.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// It goes on now: a turning ring in place of the dot.
    pub fn running(mut self) -> Self {
        self.mark = Mark::Turning;
        self
    }

    /// It has not happened yet: muted, with an empty ring in place of the dot. A screen reader says that it has not started.
    pub fn ahead(mut self) -> Self {
        self.mark = Mark::Ring;
        self
    }

    /// Something of your own under the text, such as a button.
    pub fn child(mut self, el: impl IntoElement) -> Self {
        self.more = Some(el.into_any_element());
        self
    }
}

/// What happened to something, or the steps of a job, with a line from each to the next. A screen reader finds a list and is given
/// its number of moments.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Timeline::new([
///     Moment::new("Written").when("09:12").icon("check").tone(Tone::Ok),
///     Moment::new("Sending").running(),
///     Moment::new("Read").ahead(),
/// ])
/// # }
/// ```
#[derive(Debug, IntoElement)]
#[must_use]
pub struct Timeline {
    moments: Vec<Moment>,
    at: &'static Location<'static>,
}

impl Timeline {
    /// The moments from the top down.
    #[track_caller]
    pub fn new(moments: impl IntoIterator<Item = Moment>) -> Self {
        Self {
            moments: moments.into_iter().collect(),
            at: Location::caller(),
        }
    }
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let size = self.moments.len();
        let last = size.saturating_sub(1);
        let rows = self.moments.into_iter().enumerate().map(|(i, m)| {
            let line = m.title.replace('\n', " ").into();
            let least = line_width(line, tokens::TEXT_BODY, window).ceil().min(WORDS_W);
            let color = m.tone.color(&c);
            let ahead = matches!(m.mark, Mark::Ring);
            let words = if ahead {
                format!("{}, {}", m.title, hooks().strings.ahead).into()
            } else {
                m.title.clone()
            };
            let dot = || div().size(tokens::SPACE_8).rounded_full();
            let mark = match m.mark {
                Mark::Dot => dot().bg(color).into_any_element(),
                Mark::Ring => dot().border_1().border_color(c.fg_muted).into_any_element(),
                Mark::Turning => Spinner::new().color(c.accent).into_any_element(),
                Mark::Icon(name) => icon(&name, tokens::ICON, color).into_any_element(),
            };
            let rail = div()
                .flex()
                .flex_col()
                .flex_none()
                .items_center()
                .w(tokens::MARK)
                .child(div().flex().items_center().h(tokens::H_PILL).child(mark))
                .when(i < last, |d| {
                    d.child(div().flex_1().w(tokens::LINE).my(tokens::SPACE_2).bg(c.border_strong))
                });
            let head = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(tokens::SPACE_12)
                .line_height(tokens::H_PILL)
                .child(
                    div()
                        .flex_grow_1()
                        .flex_basis(least)
                        .min_w_0()
                        .text_color(if ahead { c.fg_muted } else { c.fg_strong })
                        .child(said(m.title).words(words)),
                )
                .children(m.when.map(|when| {
                    div()
                        .flex_none()
                        .max_w_full()
                        .text_size(tokens::TEXT_SMALL)
                        .text_color(c.fg_muted)
                        .font_features(tokens::even_digits())
                        .child(said(when))
                }));
            let body = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(tokens::SPACE_2)
                .when(i < last, |d| d.pb(tokens::SPACE_16))
                .child(head)
                .children(m.text.map(|text| {
                    div()
                        .text_size(tokens::TEXT_SMALL)
                        .text_color(c.fg_muted)
                        .child(said(text))
                }))
                .children(m.more.map(|el| div().flex().pt(tokens::SPACE_6).child(el)));
            div()
                .id(i)
                .role(Role::ListItem)
                .flex()
                .gap(tokens::SPACE_12)
                .child(rail)
                .child(body)
        });
        let body = div()
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .text_size(tokens::TEXT_BODY)
            .children(rows);
        listed(body, size, vec![], self.at)
    }
}
