use gpui_kit::{Hsla, SharedString};
use jiff::civil::Date;

// So many days between two points are never a hole in the line.
const WEEK: i64 = 7;
const EPOCH: Date = jiff::civil::date(1970, 1, 1);

// The day a YYYY-MM-DD names, as days since 1970.
pub(super) fn number(day: &str) -> Option<i64> {
    let day: Date = day.parse().ok()?;
    Some(day.duration_since(EPOCH).as_hours() / 24)
}

pub(super) fn date(day: i64) -> Date {
    // A day outside the calendar comes only from an app's own number.
    let span = jiff::Span::new().try_days(day);
    span.and_then(|s| EPOCH.checked_add(s)).unwrap_or(EPOCH)
}

/// How a line of a chart is drawn, so that it is known without its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stroke {
    /// A line without gaps.
    Solid,
    /// Long dashes, such as for a budget or a forecast.
    Dashed,
    /// Dots.
    Dotted,
    /// A dash and a dot in turn.
    DashDotted,
}

impl Stroke {
    const ALL: [Self; 4] = [Self::Solid, Self::Dashed, Self::Dotted, Self::DashDotted];

    // How long each dash and the gap after it are. Each fills `KEY_W` from the start of a dash to the end of one. The
    // line over a hole has dashes of 4, so these are longer or shorter.
    pub(super) fn pattern(self) -> &'static [f32] {
        match self {
            Self::Solid => &[],
            Self::Dashed => &[11., 6.],
            Self::Dotted => &[2., 4.5],
            Self::DashDotted => &[9., 4., 2., 4.],
        }
    }
}

// The stroke of each line: its own, else the first that the fewest others have.
pub(super) fn strokes(series: &[Series]) -> Vec<Stroke> {
    let mut used: Vec<Stroke> = series.iter().filter_map(|s| s.stroke).collect();
    let mut free = || {
        let times = |stroke: &Stroke| used.iter().filter(|u| *u == stroke).count();
        let next = Stroke::ALL.into_iter().min_by_key(times).unwrap_or(Stroke::Solid);
        used.push(next);
        next
    };
    series.iter().map(|s| s.stroke.unwrap_or_else(&mut free)).collect()
}

/// A line of a chart: its name for the legend of two or more, its colour, and its points by day.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::Series;
/// # fn example(c: &Colors) {
/// let points = [("2026-12-20", 120.), ("2026-12-21", 180.), ("2026-12-22", 90.)];
/// let line = Series::new("Words", c.accent, points.map(|(day, n)| (day.to_owned(), n)));
/// let end = line.read(None).map(|r| r.value);
/// assert_eq!(end, Some(90.));
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Series {
    pub(super) name: SharedString,
    pub(super) color: Hsla,
    pub(super) stroke: Option<Stroke>,
    pub(super) points: Vec<(i64, f64)>,
    // More days than this between two points is a hole in the line.
    gap: i64,
}

/// What a series says at the pointed day, or at its end without one, for the number over a chart.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Reading {
    /// The day as days since 1970, for [`day_text`](crate::chart::day_text); none at the end of the series.
    pub day: Option<i64>,
    /// The value that day.
    pub value: f64,
    /// How much it changed since the first point.
    pub change: f64,
    /// The same in percent, or none when the first value is 0.
    pub pct: Option<f64>,
}

impl Series {
    /// `points` are YYYY-MM-DD days with their values, in any order. Two that are more than a
    /// week apart, and more than one and a half times the usual distance, have a hole in the line between them.
    pub fn new(name: impl Into<SharedString>, color: Hsla, points: impl IntoIterator<Item = (String, f64)>) -> Self {
        let mut points: Vec<(i64, f64)> = points
            .into_iter()
            .filter(|(_, v)| v.is_finite())
            .filter_map(|(d, v)| Some((number(&d)?, v)))
            .collect();
        points.sort_by_key(|p| p.0);
        points.dedup_by_key(|p| p.0);
        Self {
            name: name.into(),
            color,
            stroke: None,
            gap: gap(&points),
            points,
        }
    }

    /// How the line is drawn. Without it a line alone is solid, and each of several has a stroke of its own.
    pub fn stroke(mut self, stroke: Stroke) -> Self {
        self.stroke = Some(stroke);
        self
    }

    /// The value and change on the day of [`Cursor::day`](crate::chart::Cursor::day), or at the end without one.
    pub fn read(&self, day: Option<i64>) -> Option<Reading> {
        let days: Vec<i64> = self.points.iter().map(|p| p.0).collect();
        let (_, first) = *self.points.first()?;
        let (at, value) = match day {
            Some(d) => self.points[nearest(&days, d as f64)?],
            None => *self.points.last()?,
        };
        Some(Reading {
            day: day.map(|_| at),
            value,
            change: value - first,
            pct: (first != 0.0).then(|| (value - first) / first.abs() * 100.0),
        })
    }

    // The point on `day`, or the last one before it when the series has no value that day.
    pub(super) fn at(&self, day: i64) -> Option<(i64, f64)> {
        let i = self.points.partition_point(|p| p.0 <= day).checked_sub(1)?;
        Some(self.points[i]).filter(|p| day - p.0 <= self.gap)
    }

    // The points in runs without a hole.
    pub(super) fn runs(&self) -> impl Iterator<Item = &[(i64, f64)]> {
        self.points.chunk_by(|a, b| b.0 - a.0 <= self.gap)
    }
}

// Every day any of the series has a value.
pub(super) fn days(series: &[Series]) -> Vec<i64> {
    let mut days: Vec<i64> = series.iter().flat_map(|s| s.points.iter().map(|p| p.0)).collect();
    days.sort_unstable();
    days.dedup();
    days
}

// The index of the day closest to `at`, the earlier of two as close.
pub(super) fn nearest(days: &[i64], at: f64) -> Option<usize> {
    let after = days.partition_point(|d| (*d as f64) < at);
    match (after.checked_sub(1), days.get(after)) {
        (Some(b), Some(a)) if *a as f64 - at < at - days[b] as f64 => Some(after),
        (Some(b), _) => Some(b),
        (None, a) => a.map(|_| after),
    }
}

// Where the keys go from `at`: the next day with a value, or about a week on. The last day when nothing is pointed at.
pub(super) fn walk(days: &[i64], at: Option<i64>, by: i64) -> Option<i64> {
    let last = days.len().checked_sub(1)?;
    let Some(at) = at else { return Some(days[last]) };
    let i = nearest(days, at as f64)?;
    let next = if by < 0 { i.saturating_sub(1) } else { (i + 1).min(last) };
    if by.abs() == 1 {
        return Some(days[next]);
    }
    let far = nearest(days, (days[i] + by) as f64)?;
    Some(days[if by < 0 { far.min(next) } else { far.max(next) }])
}

// The day the mouse points at: a trade within `reach` days of it, else the nearest day with a value.
pub(super) fn pointed(days: &[i64], trades: &[i64], at: f64, reach: f64) -> Option<i64> {
    let far = |day: i64| (day as f64 - at).abs();
    let near = trades.iter().copied().filter(|d| far(*d) <= reach);
    near.min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .or_else(|| nearest(days, at).map(|i| days[i]))
}

// The longest distance between two points that is no hole: half more than the usual one, the median. Of two in the
// middle the shorter counts, so that three points can have a hole. Two points have nothing to compare and none.
fn gap(points: &[(i64, f64)]) -> i64 {
    let mut apart: Vec<i64> = points.windows(2).map(|w| w[1].0 - w[0].0).collect();
    apart.sort_unstable();
    let usual = apart.get(apart.len().saturating_sub(1) / 2).copied().unwrap_or(0);
    WEEK.max(usual + usual / 2)
}

// A run's outline on one side of `base`: what lies on the other side is flat on it.
pub(super) fn one_side(run: &[(i64, f64)], base: f64, up: bool) -> Vec<(f64, f64)> {
    let mut out = vec![];
    let mut before: Option<(f64, f64)> = None;
    for (day, v) in run.iter().map(|p| (p.0 as f64, p.1)) {
        if let Some((d, w)) = before.filter(|b| (b.1 - base) * (v - base) < 0.0) {
            out.push((d + (day - d) * (base - w) / (v - w), base));
        }
        out.push((day, if up { v.max(base) } else { v.min(base) }));
        before = Some((day, v));
    }
    out
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use gpui_kit::hsla;
    use jiff::ToSpan;

    use super::*;

    fn series(points: &[(&str, f64)]) -> Series {
        Series::new(
            "",
            hsla(0., 0., 0., 1.),
            points.iter().map(|(d, v)| (d.to_string(), *v)),
        )
    }

    #[test]
    fn each_line_has_a_stroke_of_its_own() {
        let lines = |own: &[Option<Stroke>]| {
            let line = |stroke: &Option<Stroke>| Series {
                stroke: *stroke,
                ..series(&[])
            };
            strokes(&own.iter().map(line).collect::<Vec<_>>())
        };
        use Stroke::{DashDotted, Dashed, Dotted, Solid};
        assert_eq!(lines(&[None]), [Solid]);
        assert_eq!(lines(&[None; 4]), [Solid, Dashed, Dotted, DashDotted]);
        assert_eq!(lines(&[None, Some(Dotted), None]), [Solid, Dotted, Dashed]);
        assert_eq!(lines(&[Some(Dashed), None]), [Dashed, Solid]);
        assert_eq!(lines(&[Some(Dashed), Some(Dashed)]), [Dashed, Dashed]);
        assert_eq!(lines(&[None; 5])[4], Solid);
        assert_eq!(series(&[]).stroke(Dashed).stroke, Some(Dashed));
    }

    #[test]
    fn a_day_outside_the_calendar_does_not_panic() {
        assert_eq!((date(i64::MAX), date(i64::MIN)), (EPOCH, EPOCH));
        assert_eq!(date(1), jiff::civil::date(1970, 1, 2));
    }

    #[test]
    fn a_trade_close_to_the_mouse_is_the_pointed_day() {
        let days = [10, 11, 14, 21, 30];
        assert_eq!(pointed(&days, &[14, 21], 12.4, 2.), Some(14));
        assert_eq!(pointed(&days, &[14, 21], 12.4, 1.), Some(11));
        assert_eq!(pointed(&days, &[14, 21], 18., 5.), Some(21));
        assert_eq!(pointed(&days, &[], 29., 5.), Some(30));
        assert_eq!(pointed(&[], &[], 29., 5.), None);
    }

    #[test]
    fn the_nearest_day_and_the_keys_land_on_days_with_values() {
        let days = [10, 11, 14, 21, 30];
        let near = |at| nearest(&days, at).map(|i| days[i]);
        assert_eq!(near(-5.), Some(10));
        assert_eq!(near(12.4), Some(11));
        assert_eq!(near(12.5), Some(11));
        assert_eq!(near(12.6), Some(14));
        assert_eq!(near(99.), Some(30));
        assert_eq!(nearest(&[], 1.), None);
        assert_eq!(walk(&days, None, -1), Some(30));
        assert_eq!(walk(&days, Some(14), -1), Some(11));
        assert_eq!(walk(&days, Some(30), 1), Some(30));
        assert_eq!(walk(&days, Some(14), 7), Some(21));
        assert_eq!(walk(&days, Some(21), 7), Some(30));
        assert_eq!(walk(&days, Some(30), -7), Some(21));
        assert_eq!(walk(&[], None, 1), None);
    }

    // How long each run is of a line with a value of 1 on these days.
    fn runs(days: impl IntoIterator<Item = Date>) -> Vec<usize> {
        let points = days.into_iter().map(|d| (d.to_string(), 1.));
        let line = Series::new("", hsla(0., 0., 0., 1.), points);
        line.runs().map(<[_]>::len).collect()
    }

    // `n` days from the last of January 2023 on, `step` apart, without the ones at `out`.
    fn every(step: jiff::Span, n: i64, out: std::ops::Range<i64>) -> impl Iterator<Item = Date> {
        let from = jiff::civil::date(2023, 1, 31);
        (0..n)
            .filter(move |i| !out.contains(i))
            .map(move |i| from + step.checked_mul(i).unwrap())
    }

    #[test]
    fn a_hole_is_longer_than_the_points_are_usually_apart() {
        for (name, step) in [
            ("days", 1.day()),
            ("weeks", 1.week()),
            ("months", 1.month()),
            ("years", 1.year()),
        ] {
            assert_eq!(runs(every(step, 26, 0..0)), [26], "{name}");
        }
        // Six days without a value are none, a week is one.
        assert_eq!(runs(every(1.day(), 30, 10..16)), [24]);
        assert_eq!(runs(every(1.day(), 30, 10..17)), [10, 13]);
        assert_eq!(runs(every(1.week(), 12, 5..6)), [5, 6]);
        assert_eq!(runs(every(1.year(), 12, 5..6)), [5, 6]);
        // Each month of a year, February with its short distance too.
        for out in 1..11 {
            assert_eq!(
                runs(every(1.month(), 12, out..out + 1)),
                [out as usize, 11 - out as usize]
            );
        }
    }

    #[test]
    fn a_few_points_have_a_hole_only_beside_a_shorter_distance() {
        assert_eq!(runs([]), [0; 0]);
        assert_eq!(runs(every(1.month(), 1, 0..0)), [1]);
        assert_eq!(runs(every(1.month(), 2, 0..0)), [2]);
        assert_eq!(runs(every(1.year(), 2, 0..0)), [2]);
        assert_eq!(runs(every(1.month(), 4, 1..2)), [1, 2]);
        assert_eq!(runs(every(1.month(), 4, 2..3)), [2, 1]);
    }

    #[test]
    fn a_value_holds_until_the_next_point_or_a_hole() {
        let day = |d| number(d).unwrap();
        let at = |s: &Series, d| s.at(day(d)).map(|p| p.1);
        let days = series(&[("2026-03-01", 1.), ("2026-03-02", 2.), ("2026-03-20", 3.)]);
        assert_eq!(at(&days, "2026-02-28"), None);
        assert_eq!(at(&days, "2026-03-09"), Some(2.));
        assert_eq!(at(&days, "2026-03-10"), None);
        let months = series(&[
            ("2026-01-01", 1.),
            ("2026-02-01", 2.),
            ("2026-03-01", 3.),
            ("2026-06-01", 6.),
        ]);
        assert_eq!(at(&months, "2026-01-31"), Some(1.));
        assert_eq!(at(&months, "2026-02-28"), Some(2.));
        assert_eq!(at(&months, "2026-03-31"), Some(3.));
        assert_eq!(at(&months, "2026-05-31"), None);
        assert_eq!(at(&months, "2026-06-30"), Some(6.));
    }

    #[test]
    fn a_reading_is_the_change_since_the_first_day() {
        let s = series(&[("2026-03-04", 150.), ("2026-03-02", 200.), ("2026-03-03", 210.)]);
        let end = s.read(None).unwrap();
        assert_eq!(
            (end.day, end.value, end.change, end.pct),
            (None, 150., -50., Some(-25.))
        );
        let day = number("2026-03-03");
        let at = s.read(day).unwrap();
        assert_eq!((at.day, at.value, at.change, at.pct), (day, 210., 10., Some(5.)));
        let one = series(&[("2026-03-02", 200.)]).read(None).unwrap();
        assert_eq!((one.value, one.change), (200., 0.));
        assert_eq!(series(&[]).read(None), None);
    }

    #[test]
    fn the_area_around_zero_is_cut_where_the_line_crosses_it() {
        let run = [(0, 2.), (4, -2.)];
        assert_eq!(one_side(&run, 0., true), [(0., 2.), (2., 0.), (4., 0.)]);
        assert_eq!(one_side(&run, 0., false), [(0., 0.), (2., 0.), (4., -2.)]);
    }
}
