use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::kit::ring_inside;
use crate::press::pressed_filled;
use crate::reveal::placed;
use crate::theme::Theme;
use crate::tip::tip;
use crate::{keys, tokens};

// Between two tiles.
const GAP: f64 = 2.;
// Before the first draw, when the width is not known yet.
const FIRST_W: f32 = 800.;
const LOWEST: f64 = 260.;
const HIGHEST: f64 = 440.;
const LEGEND_W: Pixels = px(280.);
const STEPS: f32 = 7.;
// Where the numbers of the legend are, in steps from its start.
const TICKS: [(f32, f64); 5] = [(1., -2.), (2., -1.), (3.5, 0.), (5., 1.), (6., 2.)];

type Open = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// One tile of a [`heat_map`].
#[derive(Clone, Debug)]
#[must_use]
pub struct HeatTile {
    key: SharedString,
    value: f64,
    short: SharedString,
    name: SharedString,
    change: Option<f64>,
}

impl HeatTile {
    /// A tile as large as `value` is among the others, with its name on it. One of 0 or less is left out. The map gives
    /// `key` back when the tile is opened.
    pub fn new(key: impl Into<SharedString>, value: f64, name: impl Into<SharedString>) -> Self {
        let name = name.into();
        Self {
            key: key.into(),
            value,
            short: name.clone(),
            name,
            change: None,
        }
    }

    /// A shorter name for the tile itself. The tooltip and a screen reader have the whole one.
    pub fn short(mut self, short: impl Into<SharedString>) -> Self {
        self.short = short.into();
        self
    }

    /// The change in percent, which is the colour of the tile and the number under its name.
    pub fn change(mut self, percent: impl Into<Option<f64>>) -> Self {
        self.change = percent.into().filter(|p| p.is_finite());
        self
    }

    fn change_text(&self) -> String {
        self.change.map_or("-".into(), super::percent_text)
    }
}

/// Tiles by size and change, made with [`heat_map`].
#[derive(IntoElement)]
pub struct HeatMap {
    id: ElementId,
    label: SharedString,
    tiles: Vec<HeatTile>,
    open: Option<Open>,
}

impl fmt::Debug for HeatMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeatMap")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("tiles", &self.tiles)
            .finish_non_exhaustive()
    }
}

/// A map of tiles over the width it gets: the size of a tile is its value and its colour the change. `label` is what a
/// screen reader calls it. Put a [`heat_legend`] with it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, HeatTile};
/// # fn example() -> impl IntoElement {
/// let tiles = vec![
///     HeatTile::new("beans", 40., "Beans").change(3.),
///     HeatTile::new("corn", 8., "Corn").change(-1.5),
/// ];
/// chart::heat_map("harvest", "Harvest by plant", tiles).on_open(|key, _, _| println!("open {key}"))
/// # }
/// ```
pub fn heat_map(id: impl Into<ElementId>, label: impl Into<SharedString>, tiles: Vec<HeatTile>) -> HeatMap {
    HeatMap {
        id: id.into(),
        label: label.into(),
        tiles,
        open: None,
    }
}

impl HeatMap {
    /// Makes each tile a button. The function gets the key of the tile.
    pub fn on_open(mut self, open: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.open = Some(Rc::new(open));
        self
    }
}

impl RenderOnce for HeatMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let width = window.use_keyed_state(ElementId::from((self.id.clone(), "width")), cx, |_, _| FIRST_W);
        let w = f64::from(*width.read(cx));
        let h = (w * 0.55).clamp(LOWEST, HIGHEST).round();
        let values: Vec<f64> = self.tiles.iter().map(|t| t.value).collect();
        let open = self.open;
        // Past the box by one gap, which each tile then gives up at its right and bottom.
        let tiles = squarify(&values, w + GAP, h + GAP)
            .into_iter()
            .map(|(i, r)| tile(&self.tiles[i], r, open.clone(), &c));
        let measure = canvas(
            move |b, _, cx| {
                let now = f32::from(b.size.width);
                if (now - *width.read(cx)).abs() > 0.5 {
                    cx.defer(move |cx| {
                        width.update(cx, |w, cx| {
                            *w = now;
                            cx.notify();
                        })
                    });
                }
            },
            |_, (), _, _| {},
        );
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .relative()
            .w_full()
            .h(px(h as f32))
            .rounded(tokens::R_CONTROL)
            .overflow_hidden()
            .child(measure.absolute().size_full())
            .children(tiles)
    }
}

fn tile(tile: &HeatTile, at: Rect, open: Option<Open>, c: &Colors) -> Stateful<Div> {
    let (w, h) = ((at.w - GAP).max(0.), (at.h - GAP).max(0.));
    let change = tile.change_text();
    let words = words(w, h, &tile.short, &change);
    let (fill, ink) = (heat(step(tile.change), c), c.heat_text);
    let lit = fill.blend(ink.opacity(tokens::TINT));
    let name: SharedString = format!("{}, {change}", tile.name).into();
    let el = div()
        .id(SharedString::from(format!("heat-{}", tile.key)))
        .aria_label(name.clone())
        .absolute()
        .left(px(at.x as f32))
        .top(px(at.y as f32))
        .w(px(w as f32))
        .h(px(h as f32))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(tokens::LINE)
        .overflow_hidden()
        .border_1()
        .border_color(fill)
        .bg(fill)
        .hover(move |d| d.bg(lit).border_color(lit))
        .text_size(tokens::TEXT_META)
        .text_color(ink)
        .font_features(tokens::even_digits())
        .when(words != Words::None, |d| {
            d.child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .whitespace_nowrap()
                    .child(tile.short.clone()),
            )
        })
        .when(words == Words::Both, |d| {
            d.child(div().whitespace_nowrap().child(change))
        });
    let el = match open {
        None => el.role(Role::Image),
        Some(open) => {
            let key = tile.key.clone();
            placed(el, None)
                .role(Role::Button)
                .tab_index(0)
                .key_context(keys::CONTROL)
                .focus_visible(ring_inside(fill, ink))
                .active(pressed_filled(fill, ink, c))
                .cursor_pointer()
                .on_click(move |_, window, cx| open(&key, window, cx))
        }
    };
    tip(el, name)
}

/// What the colours of a [`heat_map`] mean, from -2% to +2%.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart;
/// # fn example(c: &Colors) -> impl IntoElement {
/// chart::heat_legend(c)
/// # }
/// ```
pub fn heat_legend(c: &Colors) -> Div {
    let steps = (-3..=3).map(|s| div().flex_1().bg(heat(s, c)));
    let number = hooks().number_text;
    let ticks = TICKS.map(|(at, percent)| {
        let sign = if percent > 0. { "+" } else { "" };
        let unit = if percent == 0. { "" } else { "%" };
        div()
            .absolute()
            .left(relative((at - 0.5) / STEPS))
            .w(relative(1. / STEPS))
            .flex()
            .justify_center()
            .child(format!("{sign}{}{unit}", number(percent, 0, 0)))
    });
    div()
        .flex()
        .flex_col()
        .w(LEGEND_W)
        .max_w_full()
        .gap(tokens::SPACE_4)
        .child(
            div()
                .flex()
                .h(tokens::SPACE_8)
                .rounded(tokens::R_ROW)
                .overflow_hidden()
                .children(steps),
        )
        .child(
            div()
                .relative()
                .h(tokens::ICON)
                .text_size(tokens::TEXT_META)
                .text_color(c.fg_muted)
                .children(ticks),
        )
}

fn heat(step: i32, c: &Colors) -> Hsla {
    match step {
        -3 => c.heat_loss3,
        -2 => c.heat_loss2,
        -1 => c.heat_loss1,
        1 => c.heat_gain1,
        2 => c.heat_gain2,
        3 => c.heat_gain3,
        _ => c.heat0,
    }
}

// From -3 for a large fall to 3 for a large rise.
fn step(percent: Option<f64>) -> i32 {
    let p = percent.unwrap_or(0.);
    let far = match p.abs() {
        a if a < 0.25 => 0,
        a if a < 1. => 1,
        a if a < 2. => 2,
        _ => 3,
    };
    if p < 0. { -far } else { far }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Words {
    None,
    Name,
    Both,
}

// The name and the change where both fit whole, else the name, else nothing.
fn words(w: f64, h: f64, name: &str, change: &str) -> Words {
    let fits = |text: &str| w >= text.chars().count() as f64 * 7. + 8.;
    if w >= 56. && h >= 36. && fits(name) && fits(change) {
        Words::Both
    } else if w >= 32. && h >= 20. && fits(name) {
        Words::Name
    } else {
        Words::None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

// How far the longest tile of a row along `side` is from a square.
fn worst(row: &[f64], side: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    let max = row.iter().copied().fold(f64::MIN, f64::max);
    let min = row.iter().copied().fold(f64::MAX, f64::min);
    (side * side * max / (sum * sum)).max(sum * sum / (side * side * min))
}

// A squarified treemap: where each value above 0 goes, the largest first, by its place in `values`.
fn squarify(values: &[f64], width: f64, height: f64) -> Vec<(usize, Rect)> {
    let mut items: Vec<(usize, f64)> = values.iter().copied().enumerate().collect();
    items.retain(|(_, v)| v.is_finite() && *v > 0.);
    items.sort_by(|a, b| b.1.total_cmp(&a.1));
    let total: f64 = items.iter().map(|(_, v)| v).sum();
    let areas: Vec<f64> = items.iter().map(|(_, v)| v * width * height / total).collect();
    let mut left = Rect {
        x: 0.,
        y: 0.,
        w: width,
        h: height,
    };
    let (mut out, mut i) = (vec![], 0);
    while i < areas.len() {
        let side = left.w.min(left.h);
        let mut end = i + 1;
        while end < areas.len() && worst(&areas[i..=end], side) <= worst(&areas[i..end], side) {
            end += 1;
        }
        let thick = areas[i..end].iter().sum::<f64>() / side;
        let down = left.w >= left.h;
        let mut at = if down { left.y } else { left.x };
        for k in i..end {
            let long = areas[k] / thick;
            let rect = if down {
                Rect {
                    y: at,
                    w: thick,
                    h: long,
                    ..left
                }
            } else {
                Rect {
                    x: at,
                    w: long,
                    h: thick,
                    ..left
                }
            };
            out.push((items[k].0, rect));
            at += long;
        }
        if down {
            left.x += thick;
            left.w -= thick;
        } else {
            left.y += thick;
            left.h -= thick;
        }
        i = end;
    }
    out
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    // Each tile as its place in the values, x, y, width and height, in hundredths.
    fn laid(values: &[f64], w: f64, h: f64) -> Vec<(usize, [i64; 4])> {
        let round = |n: f64| (n * 100.).round() as i64;
        let tiles = squarify(values, w, h).into_iter();
        tiles.map(|(i, r)| (i, [r.x, r.y, r.w, r.h].map(round))).collect()
    }

    #[test]
    fn tiles_are_close_to_squares() {
        let got = laid(&[6., 6., 4., 3., 2., 2., 1.], 6., 4.);
        let expected = [
            (0, [0, 0, 300, 200]),
            (1, [0, 200, 300, 200]),
            (2, [300, 0, 171, 233]),
            (3, [471, 0, 129, 233]),
            (4, [300, 233, 120, 167]),
            (5, [420, 233, 120, 167]),
            (6, [540, 233, 60, 167]),
        ];
        assert_eq!(got, expected);
    }

    #[test]
    fn the_largest_is_first_and_nothing_has_no_tile() {
        let places = |values: &[f64]| -> Vec<usize> { laid(values, 300., 200.).iter().map(|t| t.0).collect() };
        assert_eq!(places(&[1., 10., 4.]), [1, 2, 0]);
        assert_eq!(places(&[3., 0., -1., f64::NAN, 1.]), [0, 4]);
        assert!(places(&[0.]).is_empty());
        // A tall box has its rows across the top.
        let tall = [
            (0, [0, 0, 10000, 15000]),
            (1, [0, 15000, 10000, 7500]),
            (2, [0, 22500, 10000, 7500]),
        ];
        assert_eq!(laid(&[2., 1., 1.], 100., 300.), tall);
    }

    #[test]
    fn a_colour_says_how_far_it_moved() {
        let steps = [-2., -1., -0.3, -0.2, 0., 0.25, 1.9, 5.].map(|p| step(Some(p)));
        assert_eq!(steps, [-3, -2, -1, 0, 0, 1, 2, 3]);
        assert_eq!(step(None), 0);
    }

    #[test]
    fn words_show_only_where_they_fit() {
        assert_eq!(words(80., 40., "Beans", "+3.0%"), Words::Both);
        assert_eq!(words(50., 40., "Beans", "+3.0%"), Words::Name);
        assert_eq!(words(80., 24., "Beans", "+3.0%"), Words::Name);
        assert_eq!(words(30., 40., "Beans", "+3.0%"), Words::None);
    }
}
