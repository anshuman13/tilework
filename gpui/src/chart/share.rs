use std::fmt;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::kit::cut_named;
use crate::tokens;

// The longest name in the legend of a split bar. One that is longer is cut and has a tooltip.
const NAME: Pixels = px(200.);

/// One part of a [`split_bar`], with its name and value for the [`split_legend`].
#[derive(Clone, Debug)]
#[must_use]
pub struct Part {
    name: SharedString,
    value: f64,
    color: Hsla,
}

impl Part {
    /// A part of 0 or less is left out. Take a chart colour, such as `c.chart1`, another one for each part.
    pub fn new(name: impl Into<SharedString>, value: f64, color: Hsla) -> Self {
        Self {
            name: name.into(),
            value,
            color,
        }
    }

    fn shown(&self) -> bool {
        self.value.is_finite() && self.value > 0.
    }
}

/// How a whole is split: one bar with a piece for each part, as wide as its share. A screen reader does not find it, so
/// put the [`split_legend`] or the numbers beside it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, Part};
/// # fn example(c: &Colors) -> impl IntoElement {
/// let parts = [Part::new("Photos", 6., c.chart1), Part::new("Music", 3., c.chart2)];
/// chart::split_bar(&parts)
/// # }
/// ```
pub fn split_bar(parts: &[Part]) -> Div {
    let parts: Vec<&Part> = parts.iter().filter(|p| p.shown()).collect();
    let sum: f64 = parts.iter().map(|p| p.value).sum();
    let last = parts.len().saturating_sub(1);
    let pieces = parts.iter().enumerate().map(|(i, part)| {
        div()
            .h_full()
            .w(relative((part.value / sum) as f32))
            .min_w(tokens::SPACE_2)
            .bg(part.color)
            .when(i == 0, |d| d.rounded_l(tokens::R_ROW))
            .when(i == last, |d| d.rounded_r(tokens::R_ROW))
    });
    div()
        .flex()
        .w_full()
        .h(tokens::SPACE_12)
        .gap(tokens::SPACE_2)
        .children(pieces)
}

/// The dot of a series or part in its colour, for a legend or a row of your own.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart;
/// # fn example(c: &Colors) -> impl IntoElement {
/// div().flex().items_center().gap(tokens::SPACE_6).child(chart::swatch(c.chart1)).child("Photos")
/// # }
/// ```
pub fn swatch(color: Hsla) -> Div {
    div().flex_none().size(tokens::SPACE_8).rounded_full().bg(color)
}

/// What the pieces of a [`split_bar`] are: the colour, name and value of each. `format` writes the value.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, Part};
/// # fn example(c: &Colors) -> impl IntoElement {
/// let parts = [Part::new("Photos", 6., c.chart1), Part::new("Music", 3., c.chart2)];
/// chart::split_legend(&parts, |gb| format!("{gb} GB"), c)
/// # }
/// ```
pub fn split_legend(parts: &[Part], format: impl Fn(f64) -> String, c: &Colors) -> Div {
    let items = parts.iter().enumerate().filter(|(_, p)| p.shown()).map(|(i, part)| {
        div()
            .id(i)
            .flex()
            .items_center()
            .max_w_full()
            .gap(tokens::SPACE_6)
            .child(swatch(part.color))
            .child(cut_named(part.name.clone()).min_w_0().max_w(NAME))
            .child(div().flex_none().text_color(c.fg_strong).child(format(part.value)))
    });
    div()
        .flex()
        .flex_wrap()
        .gap_x(tokens::SPACE_16)
        .gap_y(tokens::SPACE_4)
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_muted)
        .font_features(tokens::even_digits())
        .children(items)
}

/// The scale that the bars of a list share, from the lowest to the highest of their values and always with 0 in it.
#[derive(Clone, Copy, PartialEq)]
pub struct Scale {
    // Where 0 is and how long a bar of 1 is, in parts of the width.
    zero: f64,
    one: f64,
    below: bool,
}

impl fmt::Debug for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scale")
            .field("zero", &self.zero)
            .field("one", &self.one)
            .finish_non_exhaustive()
    }
}

impl Scale {
    /// The scale of these values. What is not a finite number is left out.
    pub fn of(values: impl IntoIterator<Item = f64>) -> Self {
        let (lo, hi) = values
            .into_iter()
            .filter(|v| v.is_finite())
            .fold((0_f64, 0_f64), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let span = hi - lo;
        let flat = span <= 0.;
        Self {
            zero: if flat { 0. } else { -lo / span },
            one: if flat { 0. } else { 1. / span },
            below: lo < 0.,
        }
    }

    // Where a bar starts and how long it is, in parts of the width.
    fn place(self, value: f64) -> (f64, f64) {
        if !value.is_finite() {
            return (self.zero, 0.);
        }
        let long = value.abs() * self.one;
        (if value < 0. { self.zero - long } else { self.zero }, long)
    }
}

/// The bar of one row in a list: to the right for a value above 0, to the left for one below, with a line at 0 when the
/// list has both. A screen reader does not find it, so put the number beside it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, Scale};
/// # fn example(c: &Colors) -> impl IntoElement {
/// let days = [("Monday", 8.), ("Tuesday", 5.)];
/// let scale = Scale::of(days.map(|(_, km)| km));
/// div().children(days.map(|(_, km)| chart::bar(km, scale, c.accent, c)))
/// # }
/// ```
pub fn bar(value: f64, scale: Scale, color: Hsla, c: &Colors) -> Div {
    let (from, long) = scale.place(value);
    let line = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(relative(scale.zero as f32))
        .w(tokens::LINE)
        .bg(c.chart_grid);
    let bar = div()
        .absolute()
        .top(tokens::SPACE_4)
        .bottom(tokens::SPACE_4)
        .left(relative(from as f32))
        .w(relative(long as f32))
        .bg(color)
        .map(|d| match value < 0. {
            true => d.rounded_l(tokens::R_ROW),
            false => d.rounded_r(tokens::R_ROW),
        })
        .when(!scale.below, |d| d.rounded(tokens::R_ROW));
    div()
        .relative()
        .flex_1()
        .h(tokens::LINE_SMALL)
        .when(scale.below, |d| d.child(line))
        .when(long > 0., |d| d.child(bar.min_w(tokens::SPACE_2)))
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn gains_and_losses_share_one_scale() {
        let both = Scale::of([300., -100., f64::NAN]);
        assert_eq!(both.place(300.), (0.25, 0.75));
        assert_eq!(both.place(-100.), (0., 0.25));
        assert_eq!(both.place(f64::NAN), (0.25, 0.));
        let up = Scale::of([4., 2.]);
        assert_eq!((up.place(4.), up.below), ((0., 1.), false));
        assert_eq!(Scale::of([-4.]).place(-4.), (0., 1.));
        assert_eq!(Scale::of([0.]).place(0.), (0., 0.));
    }
}
