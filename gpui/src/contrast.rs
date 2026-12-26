//! The contrast rules (WCAG) of the palettes. Check your own colours with them in a test of your app.
use std::fmt;

use gpui_kit::{Hsla, Rgba};

use crate::colours::{Colors, PAIRS};
use crate::theme::follow_accent;

// One rule of tokens/colours.json: `text` on `base`, or on `percent` of `top` over `base`.
pub(crate) struct Pair {
    pub min: f32,
    pub text: &'static str,
    pub top: &'static str,
    pub percent: u8,
    pub base: &'static str,
}

/// A pair of colours that is hard to read. `text` and `on` are fields of [`Colors`]; `on` can be a wash, "ok 16% over
/// card".
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Low {
    /// The colour of the text.
    pub text: &'static str,
    /// The colour behind it.
    pub on: String,
    /// The ratio it reaches, rounded down to two decimals.
    pub got: f32,
    /// The ratio it needs.
    pub min: f32,
}

impl fmt::Display for Low {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} on {} is {:.2}, needs {}", self.text, self.on, self.got, self.min)
    }
}

/// The pairs of `c` below their minimum: empty when the colours are fine, as [`dark()`](crate::dark) and
/// [`light()`](crate::light) are.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// let colors = Colors { accent: rgb(0x333333).into(), ..dark() };
/// for low in contrast::check(&colors) {
///     println!("{low}"); // accent on surf_bg is 1.39, needs 4.5
/// }
/// assert!(!contrast::check(&colors).is_empty());
/// ```
pub fn check(c: &Colors) -> Vec<Low> {
    // As `Theme::set` will show them.
    let c = &follow_accent(c);
    PAIRS
        .iter()
        .filter_map(|p| {
            let (text, on) = p.colours(c);
            let got = ratio(text, on);
            (got < f64::from(p.min)).then(|| Low {
                text: p.text,
                on: if p.percent == 100 {
                    p.base.into()
                } else {
                    format!("{} {}% over {}", p.top, p.percent, p.base)
                },
                got: ((got * 100.).floor() / 100.) as f32,
                min: p.min,
            })
        })
        .collect()
}

type Bytes = [u8; 3];

impl Pair {
    // The text and the surface as they show, see-through ones over what is under them.
    fn colours(&self, c: &Colors) -> (Bytes, Bytes) {
        let base = blend(c.named(self.base), 1., bytes(c.surf_bg));
        let on = if self.percent == 100 {
            base
        } else {
            blend(c.named(self.top), f64::from(self.percent) / 100., base)
        };
        (blend(c.named(self.text), 1., on), on)
    }
}

/// The one of `texts` that is easier to read on `fill`, the first when it reaches `min`.
pub(crate) fn clearer(fill: Hsla, texts: [Hsla; 2], min: f64) -> Hsla {
    let [first, second] = texts.map(|t| ratio(bytes(t), bytes(fill)));
    if first >= min || first >= second {
        texts[0]
    } else {
        texts[1]
    }
}

/// Whether text in `ink` is easy enough to read on `fill`.
pub(crate) fn reads(ink: Hsla, fill: Hsla) -> bool {
    ratio(bytes(ink), bytes(fill)) >= 4.5
}

/// Whether a chosen row in `row` is easy to see on `surface`, as tokens/colours.json asks.
pub(crate) fn shows(row: Hsla, surface: Hsla) -> bool {
    ratio(bytes(row), bytes(surface)) >= 1.25
}

fn bytes(h: Hsla) -> Bytes {
    let c = Rgba::from(h);
    [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8)
}

// `top` at `amount` over the opaque `base`.
fn blend(top: Hsla, amount: f64, base: Bytes) -> Bytes {
    let (t, amount) = (bytes(top), amount * f64::from(top.a));
    std::array::from_fn(|i| (f64::from(t[i]) * amount + f64::from(base[i]) * (1. - amount)).round() as u8)
}

fn ratio(a: Bytes, b: Bytes) -> f64 {
    let lum = |c: Bytes| {
        let [r, g, b] = c.map(|v| {
            let x = f64::from(v) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use gpui_kit::rgb;

    use super::*;
    use crate::colours::{dark, light};

    #[test]
    fn both_palettes_pass() {
        assert_eq!(check(&dark()), []);
        assert_eq!(check(&light()), []);
    }

    #[test]
    fn a_grey_accent_is_too_low() {
        let accent = rgb(0x777777).into();
        for c in [Colors { accent, ..dark() }, Colors { accent, ..light() }] {
            let low = check(&c);
            assert!(low.iter().any(|l| l.text == "accent" && l.on == "surf_bg"), "{low:?}");
            // The focus ring goes with the accent.
            let of_accent = |l: &Low| {
                [
                    "accent",
                    "primary",
                    "on_primary",
                    "text_primary",
                    "border_strong_primary",
                ]
                .contains(&l.text)
                    || l.on.contains("accent")
                    || l.on.contains("focus")
                    || l.on.contains("selected")
            };
            assert!(low.iter().all(of_accent), "{low:?}");
        }
    }

    #[test]
    fn ratios_are_those_of_wcag() {
        assert_eq!(ratio([0; 3], [255; 3]), 21.);
        assert!((ratio([0x77; 3], [255; 3]) - 4.478).abs() < 0.001);
    }
}
