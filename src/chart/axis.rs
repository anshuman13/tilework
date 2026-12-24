use std::cmp::Reverse;

use gpui_kit::{Bounds, Pixels, Point, point, px};

use super::series::date;
use crate::hooks::{DateForm, hooks};

fn ends(values: impl IntoIterator<Item = f64>) -> Option<(f64, f64)> {
    let (lo, hi) = values
        .into_iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
    (lo <= hi).then_some((lo, hi))
}

// The lowest and highest value the chart shows: 8% air around the values, which span at least 2% of their size.
pub(super) fn range(values: impl IntoIterator<Item = f64>, percent: bool) -> Option<(f64, f64)> {
    let (lo, hi) = ends(values)?;
    let size = lo.abs().max(hi.abs());
    let least = if percent || size == 0.0 { 2.0 } else { size * 0.02 };
    let room = (least - (hi - lo)).max(0.0) / 2.0;
    let air = (hi - lo + room * 2.0) * 0.08;
    Some((lo - room - air, hi + room + air))
}

// The ends an app asked for, with room around equal ones. None when one is no number, or not above 0 on a log scale.
pub(super) fn between((lo, hi): (f64, f64), percent: bool, log: bool) -> Option<(f64, f64)> {
    let fits = |v: f64| v.is_finite() && (!log || v > 0.0);
    match (fits(lo) && fits(hi)).then_some((lo, hi))? {
        ends if lo < hi => Some(ends),
        _ if log => log_range([lo, hi]),
        _ => range([lo, hi], percent),
    }
}

// `range` for a log scale, with the same air in its height; none when a value is not above 0.
pub(super) fn log_range(values: impl IntoIterator<Item = f64>) -> Option<(f64, f64)> {
    let (lo, hi) = ends(values).filter(|(lo, _)| *lo > 0.0)?;
    let span = (hi / lo).ln();
    let room = (1.02f64.ln() - span).max(0.0) / 2.0;
    let more = (room + (span + room * 2.0) * 0.08).exp();
    Some((lo / more, hi * more))
}

// Three values between `lo` and `hi` at the largest step of 1, 2, 2.5 or 5 times a power of ten that has three there.
// 0 is one of them when `zero` asks for it, else they are the middle ones.
pub(super) fn steps(lo: f64, hi: f64, zero: bool) -> Vec<f64> {
    let span = hi - lo;
    if span <= 0.0 || !span.is_finite() {
        return vec![];
    }
    let top = span.log10().floor() as i32;
    for power in [top, top - 1, top - 2] {
        for part in [5.0, 2.5, 2.0, 1.0] {
            let step = part * 10f64.powi(power);
            let (a, b) = ((lo / step).ceil() as i64, (hi / step).floor() as i64);
            let rank = |i: i64| (zero && i <= 0 && i + 2 >= 0, Reverse((2 * i + 2 - a - b).abs()));
            if let Some(i) = (a..=b - 2).max_by_key(|i| rank(*i)) {
                return (i..=i + 2).map(|k| k as f64 * step).collect();
            }
        }
    }
    vec![]
}

// Three values for a log scale: the first and last of 1, 2 and 5 times a power of ten, with the one closest to halfway
// in height. A range too short for three takes even steps.
pub(super) fn log_steps(lo: f64, hi: f64) -> Vec<f64> {
    let (from, to) = (lo.log10().floor() as i32, hi.log10().floor() as i32);
    let round: Vec<f64> = (from..=to)
        .flat_map(|power| [1.0, 2.0, 5.0].map(|n| n * 10f64.powi(power)))
        .filter(|v| (lo..=hi).contains(v))
        .collect();
    if let [first, inner @ .., last] = &round[..] {
        let gap = |v: f64| (v / *first).min(*last / v);
        if let Some(half) = inner.iter().max_by(|a, b| gap(**a).total_cmp(&gap(**b))) {
            return vec![*first, *half, *last];
        }
    }
    steps(lo, hi, false)
}

// Up to `n` evenly spread days from the first to the last with their words, each word once in a row.
pub(super) fn dates(first: i64, last: i64, n: usize) -> Vec<(i64, String)> {
    let span = last - first;
    let part = |i: usize| i as f64 / (n.max(2) - 1) as f64;
    let mut days: Vec<i64> = (0..n).map(|i| first + (span as f64 * part(i)).round() as i64).collect();
    days.dedup();
    let axis_date = hooks().axis_date;
    let words = |form: DateForm| -> Vec<(i64, String)> {
        days.iter()
            .map(|d| (*d, axis_date(&date(*d).to_string(), form)))
            .collect()
    };
    let mut out = match span {
        ..=93 => words(DateForm::Day),
        94..=732 => words(DateForm::Month),
        _ => words(DateForm::Year),
    };
    // The same month of two years.
    if (94..=732).contains(&span) && out.windows(2).any(|w| w[0].1 == w[1].1 && w[1].0 - w[0].0 > 31) {
        out = words(DateForm::MonthYear);
    }
    out.dedup_by(|b, a| a.1 == b.1);
    out
}

// How many heights of the plot a value is drawn away from it at most, so that each has a place: 0 has none on a log scale.
const FAR: f64 = 100.0;

// Where days and values lie in the plot.
#[derive(Clone, Copy)]
pub(super) struct Scale {
    pub plot: Bounds<Pixels>,
    pub first: i64,
    pub last: i64,
    pub lo: f64,
    pub hi: f64,
    pub log: bool,
}

impl Scale {
    pub fn at(&self, day: f64, value: f64) -> Point<Pixels> {
        let x = if self.last > self.first {
            (day - self.first as f64) / (self.last - self.first) as f64
        } else {
            0.5
        };
        let height = |v: f64| match self.log {
            true if v <= 0.0 => f64::NEG_INFINITY,
            true => v.ln(),
            false => v,
        };
        let y = (height(self.hi) - height(value)) / (height(self.hi) - height(self.lo));
        let y = y.clamp(-FAR, FAR);
        point(
            self.plot.left() + self.plot.size.width * x as f32,
            self.plot.top() + self.plot.size.height * y as f32,
        )
    }

    // The edge that a value lies past.
    pub fn past(&self, value: f64) -> Option<Edge> {
        if value > self.hi {
            Some(Edge::Top)
        } else {
            (value < self.lo).then_some(Edge::Foot)
        }
    }

    pub fn day(&self, x: Pixels) -> f64 {
        let part = (x - self.plot.left()) / self.plot.size.width.max(px(1.));
        self.first as f64 + f64::from(part) * (self.last - self.first) as f64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
    Top,
    Foot,
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use gpui_kit::size;

    use super::super::series::number;
    use super::*;

    fn words(first: &str, last: &str, n: usize) -> Vec<String> {
        let day = |d| number(d).unwrap();
        dates(day(first), day(last), n).into_iter().map(|d| d.1).collect()
    }

    #[test]
    fn the_value_lines_are_three_round_steps() {
        assert_eq!(steps(390_000., 510_000., false), [400_000., 450_000., 500_000.]);
        assert_eq!(steps(-6.4, 86.4, false), [25., 50., 75.]);
        assert_eq!(steps(173.2, 181., false), [175., 177.5, 180.]);
        assert_eq!(steps(-31., 116., false), [0., 50., 100.]);
        assert_eq!(steps(-5., 36., false), [10., 20., 30.]);
        assert_eq!(steps(-5., 36., true), [0., 10., 20.]);
        assert!(steps(5., 5., false).is_empty());
        for (lo, hi) in [
            (1., 9.9),
            (0.3, 1.3),
            (173.2, 181.),
            (-0.02, 0.013),
            (99_000., 1_020_000.),
        ] {
            let s = steps(lo, hi, false);
            assert_eq!(s.len(), 3, "{lo} to {hi}");
            assert!(s[0] >= lo && s[2] <= hi, "{lo} to {hi}");
        }
    }

    #[test]
    fn a_log_scale_has_equal_heights_for_equal_percentages() {
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        let plot = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(240.)));
        let (first, last) = (0, 10);
        let scale = |lo, hi, log| Scale {
            plot,
            first,
            last,
            lo,
            hi,
            log,
        };
        let y = |s: &Scale, v| f64::from(s.at(0., v).y);
        assert!((y(&scale(10., 1000., true), 100.) - 120.).abs() < 0.01);
        assert!((y(&scale(10., 1000., false), 505.) - 120.).abs() < 0.01);
        // 8% of the height above and below, also where 8% of the span would go under 0.
        let (lo, hi) = log_range([10., 1000.]).unwrap();
        assert!(lo > 0. && near(lo * hi, 10_000.));
        assert!(near((10. / lo).ln(), 100f64.ln() * 0.08));
        let (lo, hi) = log_range([100., 100.]).unwrap();
        assert!(hi / lo > 1.02);
        assert_eq!(log_range([0., 5.]), None);
        assert_eq!(log_range([]), None);
    }

    #[test]
    fn the_ends_asked_for_hold_on_a_log_scale_when_both_are_above_0() {
        assert_eq!(between((1., 100.), false, true), Some((1., 100.)));
        assert_eq!(between((0., 100.), false, true), None);
        assert_eq!(between((0., 100.), false, false), Some((0., 100.)));
        assert_eq!(between((1., f64::NAN), false, true), None);
        let (lo, hi) = between((5., 5.), false, true).unwrap();
        assert!(lo > 0. && lo < 5. && hi > 5.);
        let plot = Bounds::new(point(px(0.), px(0.)), size(px(100.), px(200.)));
        let (first, last, lo, hi, log) = (0, 10, 1., 100., true);
        let scale = Scale {
            plot,
            first,
            last,
            lo,
            hi,
            log,
        };
        assert!((f32::from(scale.at(0., 10.).y) - 100.).abs() < 0.01);
        for v in [0., -5., f64::MIN_POSITIVE] {
            assert_eq!(scale.past(v), Some(Edge::Foot));
            let y = f32::from(scale.at(0., v).y);
            assert!(y > 200. && y.is_finite(), "{v}: {y}");
        }
        assert_eq!(scale.past(180.), Some(Edge::Top));
        assert_eq!((scale.past(1.), scale.past(100.)), (None, None));
    }

    #[test]
    fn a_log_scale_has_three_round_value_lines() {
        let is = |lo, hi, want: [f64; 3]| {
            let got = log_steps(lo, hi);
            let same = got.len() == 3 && got.iter().zip(want).all(|(a, b)| (a / b - 1.).abs() < 1e-9);
            assert!(same, "{lo} to {hi}: {got:?}");
        };
        is(9., 1100., [10., 100., 1000.]);
        is(0.4, 6., [0.5, 2., 5.]);
        is(47., 213., [50., 100., 200.]);
        // Too short for three of 1, 2 and 5.
        is(60., 230., [100., 150., 200.]);
        is(173.2, 181., [175., 177.5, 180.]);
    }

    #[test]
    fn equal_values_and_tiny_changes_do_not_fill_the_height() {
        let (lo, hi) = range([100., 100.], false).unwrap();
        assert!((hi - lo - 2.32).abs() < 1e-9 && (hi + lo - 200.).abs() < 1e-9);
        let (lo, hi) = range([100., 100.1], false).unwrap();
        assert!(hi - lo > 2.3);
        assert_eq!(range([0., 0.], false), Some((-1.16, 1.16)));
        assert_eq!(range([], false), None);
        assert_eq!(range([100., 200.], false), Some((92., 208.)));
    }

    #[test]
    fn dates_are_worded_by_the_length_of_the_period() {
        assert_eq!(words("2026-11-22", "2026-12-22", 3), ["22 Nov", "7 Dec", "22 Dec"]);
        assert_eq!(
            words("2025-12-22", "2026-12-22", 5),
            ["Dec", "Mar", "Jun", "Sep", "Dec"]
        );
        assert_eq!(
            words("2024-12-22", "2026-12-22", 3),
            ["Dec 2024", "Dec 2025", "Dec 2026"]
        );
        assert_eq!(words("2024-06-01", "2026-12-22", 5), ["2024", "2025", "2026"]);
        assert_eq!(words("2026-08-01", "2026-11-20", 5), ["Aug", "Sep", "Oct", "Nov"]);
        assert_eq!(words("2026-12-21", "2026-12-22", 5), ["21 Dec", "22 Dec"]);
        assert_eq!(words("2026-12-22", "2026-12-22", 5), ["22 Dec"]);
    }
}
