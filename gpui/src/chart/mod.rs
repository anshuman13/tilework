//! The line chart: series over real dates with three value lines, a hovered day, and the arrow keys. Also the number
//! over a chart, and the small line of a table row. The page that shows a chart holds its [`Cursor`], so the number can
//! follow the day under the mouse. The bars of a list, a bar split in shares and a heat map are here too.

mod axis;
mod heat;
mod plot;
mod series;
mod share;

use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

pub use heat::{HeatMap, HeatTile, heat_legend, heat_map};
use plot::Plot;
pub use plot::spark;
pub use series::{Reading, Series, Stroke};
use series::{date, days, nearest, number, strokes, walk};
pub use share::{Part, Scale, bar, split_bar, split_legend, swatch};

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::kit::cut_named;
use crate::reveal::placed;
use crate::said::{news, said};
use crate::theme::Theme;
use crate::tokens;

actions!(
    tilework,
    [
        /// Points at the day before.
        DayBefore,
        /// Points at the next day.
        DayAfter,
        /// Points about a week back, or at the value before when that is further.
        WeekBefore,
        /// Points about a week on, or at the next value when that is further.
        WeekAfter,
        /// Points at no day.
        Leave
    ]
);

/// The key context of a chart, for an app that binds other keys to its actions.
pub const CONTEXT: &str = "Chart";

pub(crate) fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("left", DayBefore, Some(CONTEXT)),
        KeyBinding::new("right", DayAfter, Some(CONTEXT)),
        KeyBinding::new("shift-left", WeekBefore, Some(CONTEXT)),
        KeyBinding::new("shift-right", WeekAfter, Some(CONTEXT)),
        KeyBinding::new("escape", Leave, Some(CONTEXT)),
    ]);
}

/// "14 Dec", or "14 Dec 2025", as `Hooks::day_text` writes it: the text beside a hovered day's number. `day` counts
/// from 1970, as in [`Cursor::day`](crate::chart::Cursor::day); one outside the calendar is written as the first.
pub fn day_text(day: i64) -> String {
    let hooks = hooks();
    (hooks.day_text)(&date(day).to_string(), (hooks.now_ms)())
}

/// A value with at most two decimals, as `Hooks::number_text` writes it. Pass it to [`chart`] as the
/// format.
pub fn number_text(value: f64) -> String {
    (hooks().number_text)(value, 0, 2)
}

/// A change such as "+1.5%", for the format of a chart that is `percent` and for the change in `head`.
pub fn percent_text(value: f64) -> String {
    let value = tenths(value);
    let sign = if value > 0.0 { "+" } else { "" };
    format!("{sign}{}%", (hooks().number_text)(value, 1, 1))
}

fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// The day a chart points at. One per chart on screen: two at once would clear each other's.
#[derive(Debug)]
pub struct Cursor {
    focus: FocusHandle,
    day: Option<i64>,
    // Set by the keys, so it stays while the mouse is elsewhere.
    keys: bool,
}

/// A cursor for the page that shows the chart, which draws again when the day changes.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart;
/// # fn example() {
/// struct Page {
///     pointed: Entity<chart::Cursor>,
/// }
///
/// let page = |cx: &mut Context<Page>| Page { pointed: chart::cursor(cx) };
/// # }
/// ```
pub fn cursor<T: 'static>(cx: &mut Context<T>) -> Entity<Cursor> {
    let cursor = cx.new(|cx| Cursor {
        focus: cx.focus_handle().tab_index(0).tab_stop(true),
        day: None,
        keys: false,
    });
    cx.observe(&cursor, |_, _, cx| cx.notify()).detach();
    cursor
}

impl Cursor {
    /// The pointed day as days since 1970, for [`Series::read`](crate::chart::Series::read).
    pub fn day(&self) -> Option<i64> {
        self.day
    }

    fn set(&mut self, day: Option<i64>, keys: bool, cx: &mut Context<Self>) {
        if (self.day, self.keys) != (day, keys) {
            (self.day, self.keys) = (day, keys);
            cx.notify();
        }
    }
}

/// A line chart, made with [`chart`].
#[derive(IntoElement)]
pub struct Chart {
    id: ElementId,
    cursor: Entity<Cursor>,
    series: Vec<Series>,
    format: fn(f64) -> String,
    percent: bool,
    baseline: Option<f64>,
    within: Option<(f64, f64)>,
    log: bool,
    marks: Vec<(i64, bool)>,
}

impl fmt::Debug for Chart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Chart")
            .field("id", &self.id)
            .field("series", &self.series)
            .field("percent", &self.percent)
            .field("baseline", &self.baseline)
            .field("within", &self.within)
            .field("log", &self.log)
            .finish_non_exhaustive()
    }
}

/// The chart of one or more series. `format` writes a value beside a line and in the legend, with the decimals it
/// needs: [`number_text`], [`percent_text`] or your own.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, Series};
/// # fn example(cursor: &Entity<chart::Cursor>, c: &Colors) -> impl IntoElement {
/// let points = [("2026-12-20", 120.), ("2026-12-21", 180.), ("2026-12-22", 90.)];
/// let line = Series::new("Words", c.accent, points.map(|(day, n)| (day.to_owned(), n)));
/// chart::chart("words", cursor, vec![line], chart::number_text).baseline(100.)
/// # }
/// ```
pub fn chart(
    id: impl Into<ElementId>,
    cursor: &Entity<Cursor>,
    series: Vec<Series>,
    format: fn(f64) -> String,
) -> Chart {
    Chart {
        id: id.into(),
        cursor: cursor.clone(),
        series,
        format,
        percent: false,
        baseline: None,
        within: None,
        log: false,
        marks: vec![],
    }
}

impl Chart {
    /// The values are percentages of change: 0% is drawn, and the area lies between it and the line.
    pub fn percent(mut self) -> Self {
        self.percent = true;
        self.baseline = Some(0.0);
        self
    }

    /// A value that is always in view, with a line. `within` can leave it out.
    pub fn baseline(mut self, value: f64) -> Self {
        self.baseline = Some(value);
        self
    }

    /// The lowest and highest value it shows, whatever the values are: a share of a limit is read against the whole. A
    /// line that goes past an end is cut there, with an arrow, and the number of the day stays the true one. Equal ends
    /// get room around them.
    pub fn within(mut self, lo: f64, hi: f64) -> Self {
        self.within = Some((lo, hi));
        self
    }

    /// Equal heights are equal percentages. Values at or under 0 keep the even scale. With `within` its ends decide: when
    /// both are above 0 the scale is by percentage and a value at or under 0 is past the lower end, else it is even.
    pub fn log(mut self, on: bool) -> Self {
        self.log = on;
        self
    }

    /// Trades on the first series, by YYYY-MM-DD day: true points up for a buy, false down for a sell. One on
    /// a day without a value is on the next day that has one.
    pub fn marks(mut self, trades: impl IntoIterator<Item = (String, bool)>) -> Self {
        self.marks = trades
            .into_iter()
            .filter_map(|(d, up)| Some((number(&d)?, up)))
            .collect();
        self
    }
}

impl RenderOnce for Chart {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let days: Rc<[i64]> = days(&self.series).into();
        let (focus, day, keys) = {
            let k = self.cursor.read(cx);
            (k.focus.clone(), k.day, k.keys)
        };
        let day = day.and_then(|d| nearest(&days, d as f64)).map(|i| days[i]);
        let strokes = strokes(&self.series);
        let legend = (self.series.len() > 1).then(|| legend(&self.series, &strokes, day, self.format, &c));
        let go = |by: i64| {
            let (cursor, days) = (self.cursor.clone(), days.clone());
            move |cx: &mut App| {
                cursor.update(cx, |k, cx| {
                    let day = walk(&days, k.day, by);
                    k.set(day, true, cx);
                })
            }
        };
        let (day_back, day_on, week_back, week_on) = (go(-1), go(1), go(-7), go(7));
        let leave = self.cursor.clone();
        let names: Vec<_> = self
            .series
            .iter()
            .map(|s| s.name.as_ref())
            .filter(|n| !n.is_empty())
            .collect();
        let names = names.join(", ");
        let marks = placed_marks(&self.series, &self.marks);
        let mut about = ends(&self.series, self.format);
        if !marks.is_empty() {
            about = format!("{about}. {}", (hooks().strings.marks)(marks.len()));
        }
        // The day the keys point at. Under the mouse it would be read out with every move.
        let pointed = day.filter(|_| keys).map(|day| {
            let mut words = format!("{}: {}", day_text(day), values_at(&self.series, day, self.format));
            for (_, up) in marks.iter().filter(|m| m.0 == day) {
                let strings = hooks().strings;
                words = format!("{words}, {}", if *up { strings.mark_up } else { strings.mark_down });
            }
            div().absolute().size_0().overflow_hidden().child(news("").words(words))
        });
        placed(div(), None)
            .id(self.id)
            .role(Role::Image)
            .when(!names.is_empty(), |d| d.aria_label(names))
            .aria_description(about)
            .key_context(CONTEXT)
            .track_focus(&focus)
            .on_action(move |_: &DayBefore, _, cx| day_back(cx))
            .on_action(move |_: &DayAfter, _, cx| day_on(cx))
            .on_action(move |_: &WeekBefore, _, cx| week_back(cx))
            .on_action(move |_: &WeekAfter, _, cx| week_on(cx))
            .on_action(move |_: &Leave, _, cx| {
                let shown = leave.read(cx).day.is_some();
                if shown {
                    leave.update(cx, |k, cx| k.set(None, false, cx));
                } else {
                    cx.propagate();
                }
            })
            .flex()
            .flex_col()
            .flex_none()
            .w_full()
            .gap(tokens::SPACE_8)
            .rounded(tokens::R_CONTROL)
            .relative()
            .focus_visible(|d| d.bg(c.list_hover))
            .children(pointed)
            .children(legend)
            .child(Plot {
                cursor: self.cursor,
                series: self.series,
                strokes,
                days,
                day,
                format: self.format,
                percent: self.percent,
                baseline: self.baseline,
                within: self.within,
                log: self.log,
                marks,
                c,
            })
    }
}

// The marks on the days where they are drawn: the first series' next value. One after its last value is not drawn.
fn placed_marks(series: &[Series], marks: &[(i64, bool)]) -> Vec<(i64, bool)> {
    let points = series.first().map_or(&[][..], |s| &s.points);
    let next = |day: i64| points.get(points.partition_point(|p| p.0 < day)).map(|p| p.0);
    marks.iter().filter_map(|(day, up)| Some((next(*day)?, *up))).collect()
}

// A text with the name of its series, when there are more.
fn named(s: &Series, of: usize, text: String) -> String {
    if of < 2 || s.name.is_empty() {
        text
    } else {
        format!("{} {text}", s.name)
    }
}

// What each series says on a day, for a screen reader: "Train 14, Plane -6".
fn values_at(series: &[Series], day: i64, format: fn(f64) -> String) -> String {
    let values = series
        .iter()
        .filter_map(|s| Some(named(s, series.len(), format(s.at(day)?.1))));
    values.collect::<Vec<_>>().join(", ")
}

// Where each series starts and ends, for a screen reader: "Train 1 Jan: 0, 22 Dec: 14".
fn ends(series: &[Series], format: fn(f64) -> String) -> String {
    let ends = series.iter().filter_map(|s| {
        let (first, last) = (s.points.first()?, s.points.last()?);
        let mut told = vec![first];
        if last.0 != first.0 {
            told.push(last);
        }
        let told: Vec<_> = told
            .iter()
            .map(|p| format!("{}: {}", day_text(p.0), format(p.1)))
            .collect();
        Some(named(s, series.len(), told.join(", ")))
    });
    let ends = ends.collect::<Vec<_>>().join(". ");
    if ends.is_empty() {
        hooks().strings.no_values.to_owned()
    } else {
        ends
    }
}

// A piece of each line with its name and value, at the pointed day with its date, else at the end.
fn legend(series: &[Series], strokes: &[Stroke], day: Option<i64>, format: fn(f64) -> String, c: &Colors) -> Div {
    let items = series.iter().zip(strokes).enumerate().map(|(i, (s, stroke))| {
        let value = match day {
            Some(d) => s.at(d),
            None => s.points.last().copied(),
        };
        div()
            .id(i)
            .flex()
            .items_center()
            .max_w_full()
            .gap(tokens::SPACE_6)
            .child(plot::key(*stroke, s.color))
            .child(cut_named(s.name.clone()).min_w_0())
            .child(
                div()
                    .flex_none()
                    .text_color(c.fg_strong)
                    .child(value.map_or("-".into(), |p| format(p.1))),
            )
    });
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_16)
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_muted)
        .font_features(tokens::even_digits())
        .children(items)
        .children(day.map(day_text))
}

/// The number over a chart with its change and the period, which become the pointed day's value, change and date.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart;
/// # fn example(c: &Colors) -> impl IntoElement {
/// chart::head("1,240", Some(("+1.5%".into(), c.gain)), "past year", c)
/// # }
/// ```
pub fn head(
    value: impl Into<SharedString>,
    change: Option<(String, Hsla)>,
    when: impl Into<SharedString>,
    c: &Colors,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_2)
        .font_features(tokens::even_digits())
        .child(
            div()
                .text_size(tokens::TEXT_LARGE_TITLE)
                .line_height(px(32.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_strong)
                .child(said(value)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(tokens::SPACE_8)
                .children(change.map(|(text, color)| div().text_color(color).child(said(text))))
                .child(div().text_color(c.fg_muted).child(said(when))),
        )
}

/// The `head` of a chart of one line, which follows its cursor: `when` names the whole period, such as "past year".
/// None when the line has no values.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// use tilework_gpui::chart::{self, Series};
/// # fn example(cursor: &Entity<chart::Cursor>, c: &Colors, cx: &App) -> impl IntoElement {
/// let points = [("2026-12-20", 120.), ("2026-12-21", 180.), ("2026-12-22", 90.)];
/// let line = Series::new("Words", c.accent, points.map(|(day, n)| (day.to_owned(), n)));
/// let head = chart::head_of(&line, cursor, "past week", chart::number_text, cx);
/// div().children(head).child(chart::chart("words", cursor, vec![line], chart::number_text))
/// # }
/// ```
pub fn head_of(
    line: &Series,
    cursor: &Entity<Cursor>,
    when: impl Into<SharedString>,
    format: fn(f64) -> String,
    cx: &App,
) -> Option<Div> {
    let c = Theme::of(cx).c;
    let read = line.read(cursor.read(cx).day())?;
    Some(head(
        format(read.value),
        read.pct.map(|p| (percent_text(p), tone(p, &c))),
        read.day.map_or_else(|| when.into(), |d| day_text(d).into()),
        &c,
    ))
}

// The colour of a change in percent, by the number as `percent_text` writes it.
fn tone(pct: f64, c: &Colors) -> Hsla {
    match tenths(pct) {
        0.0 => c.fg_muted,
        p if p < 0.0 => c.loss,
        _ => c.gain,
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use gpui_kit::test::TestWindowExt;

    use super::*;
    use crate::table::{self, Column, Sort, table};

    const COLUMNS: &[Column] = &[Column::first("Name", "name"), Column::new("Today", "day", px(72.))];

    struct Page {
        chart: Entity<Cursor>,
        sort: Sort,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let c = Theme::of(cx).c;
            let points = [("2026-03-02", 1.), ("2026-03-03", 3.), ("2026-03-04", 2.)];
            let line = Series::new("", c.chart1, points.map(|(day, v)| (day.to_string(), v)));
            let page = cx.entity();
            let pick =
                move |&sort: &Sort, _: &mut Window, cx: &mut App| page.update(cx, |p: &mut Self, _| p.sort = sort);
            let row = move |i: usize, _: &mut Window, _: &mut App| table::Row {
                frame: div().id(i),
                cells: vec![
                    div().child("Apples").into_any_element(),
                    table::number("3", c.fg, None, &c),
                ],
            };
            div()
                .w(px(400.))
                .child(chart("chart", &self.chart, vec![line], number_text))
                .child(table("table", COLUMNS, self.sort, pick, 2, row))
        }
    }

    #[gpui_kit::test]
    fn the_keys_and_the_mouse_point_at_a_day(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, cx| Page {
            chart: cursor(cx),
            sort: Sort::down("day"),
        });
        cx.run_until_parked();
        let chart = page.read_with(cx, |p, _| p.chart.clone());
        let pointed = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            chart.read_with(cx, |k, _| k.day()).map(|d| date(d).to_string())
        };
        cx.update(|window, cx| chart.read(cx).focus.clone().focus(window, cx));
        cx.simulate_keystrokes("right left");
        assert_eq!(pointed(cx).as_deref(), Some("2026-03-03"));
        cx.simulate_keystrokes("escape");
        assert_eq!(pointed(cx), None);
        cx.simulate_mouse_move(point(px(2.), px(50.)), None, Modifiers::default());
        assert_eq!(pointed(cx).as_deref(), Some("2026-03-02"));
        cx.simulate_mouse_move(point(px(2.), px(700.)), None, Modifiers::default());
        assert_eq!(pointed(cx), None);
    }

    #[gpui_kit::test]
    fn a_screen_reader_is_told_the_ends_and_the_pointed_day(cx: &mut TestAppContext) {
        struct Words(Entity<Cursor>);
        impl Render for Words {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let points = [("2026-03-02", 1.), ("2026-03-03", 3.), ("2026-03-04", 2.)];
                let points = points.map(|(day, v)| (day.to_string(), v));
                let line = Series::new("Words", Theme::of(cx).c.chart1, points);
                div()
                    .w(px(400.))
                    .child(chart("words", &self.0, vec![line], number_text))
            }
        }
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, cx| Words(cursor(cx)));
        cx.simulate_accessibility_activation();
        let chart = page.read_with(cx, |p, _| p.0.clone());
        cx.update(|window, cx| chart.read(cx).focus.clone().focus(window, cx));
        cx.simulate_keystrokes("left left");
        cx.run_until_parked();
        let tree = cx.update(|window, cx| {
            window.render_frame(cx);
            window.debug_a11y_tree_json().unwrap()
        });
        let day = |d: &str| day_text(number(d).unwrap());
        let ends = format!("{}: 1, {}: 2", day("2026-03-02"), day("2026-03-04"));
        let pointed = format!("{}: 3", day("2026-03-03"));
        for words in ["Words", ends.as_str(), pointed.as_str()] {
            assert!(tree.contains(&format!("{words:?}")), "no {words}: {tree}");
        }
    }

    #[gpui_kit::test]
    fn a_screen_reader_is_told_the_marks(cx: &mut TestAppContext) {
        struct Marked(Entity<Cursor>, Vec<(&'static str, bool)>);
        impl Render for Marked {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let points = [("2026-03-02", 1.), ("2026-03-03", 3.), ("2026-03-06", 2.)];
                let points = points.map(|(day, v)| (day.to_string(), v));
                let line = Series::new("Words", Theme::of(cx).c.chart1, points);
                let marks = self.1.iter().map(|(day, up)| (day.to_string(), *up));
                div()
                    .w(px(400.))
                    .child(chart("words", &self.0, vec![line], number_text).marks(marks))
            }
        }
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (page, cx) = cx.add_window_view(|_, cx| Marked(cursor(cx), vec![]));
        cx.simulate_accessibility_activation();
        let chart = page.read_with(cx, |p, _| p.0.clone());
        cx.update(|window, cx| chart.read(cx).focus.clone().focus(window, cx));
        let day = |d: &str| day_text(number(d).unwrap());
        let (first, second, last) = (day("2026-03-02"), day("2026-03-03"), day("2026-03-06"));
        let ends = format!("{first}: 1, {last}: 2");
        // The marks, the keys to the day from no day, and what the chart and that day say.
        let cases = [
            (
                vec![("2026-03-03", true)],
                "left left",
                ". 1 mark",
                format!("{second}: 3, mark up"),
            ),
            (
                vec![("2026-03-03", false)],
                "left left",
                ". 1 mark",
                format!("{second}: 3, mark down"),
            ),
            (
                vec![("2026-03-03", true), ("2026-03-03", false)],
                "left left",
                ". 2 marks",
                format!("{second}: 3, mark up, mark down"),
            ),
            (
                vec![("2026-03-04", true)],
                "left",
                ". 1 mark",
                format!("{last}: 2, mark up"),
            ),
            (
                vec![("2026-03-04", true)],
                "left left",
                ". 1 mark",
                format!("{second}: 3"),
            ),
            // After the last value nothing is drawn.
            (vec![("2026-03-07", true)], "left", "", format!("{last}: 2")),
            (vec![], "left left", "", format!("{second}: 3")),
        ];
        for (marks, keys, count, pointed) in cases {
            page.update(cx, |p, cx| {
                p.1 = marks;
                p.0.update(cx, |k, cx| k.set(None, false, cx));
                cx.notify();
            });
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            let tree = cx.update(|window, cx| {
                window.render_frame(cx);
                window.debug_a11y_tree_json().unwrap()
            });
            for words in [format!("{ends}{count}"), pointed] {
                assert!(tree.contains(&format!("{words:?}")), "no {words}: {tree}");
            }
            assert!(!count.is_empty() || !tree.contains(" mark"), "{tree}");
        }
    }

    #[gpui_kit::test]
    fn a_change_has_the_colour_of_its_number_as_written(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
            let c = Theme::of(cx).c;
            let told = |from: f64, to: f64| {
                let points = [("2026-03-02", from), ("2026-03-03", to)].map(|(day, v)| (day.to_string(), v));
                let pct = Series::new("", c.chart1, points).read(None).unwrap().pct.unwrap();
                (percent_text(pct), tone(pct, &c))
            };
            assert_eq!(told(100., 102.), ("+2.0%".to_owned(), c.gain));
            assert_eq!(told(100., 98.).1, c.loss);
            for to in [100_000., 99_999., 100_001.] {
                assert_eq!(told(100_000., to), ("0.0%".to_owned(), c.fg_muted), "{to}");
            }
            assert_eq!(told(1000., 999.).1, c.loss);
        });
    }

    #[test]
    fn a_monthly_line_beside_a_daily_one_has_a_value_each_day() {
        let line = |name: &'static str, points: Vec<(String, f64)>| Series::new(name, hsla(0., 0., 0., 1.), points);
        let months = (1..=6).map(|m| (format!("2026-{m:02}-01"), f64::from(m)));
        let days = (1..=31).map(|d| (format!("2026-03-{d:02}"), f64::from(d) * 100.));
        let lines = [line("Budget", months.collect()), line("Spent", days.collect())];
        let told = |day| values_at(&lines, number(day).unwrap(), |v| v.to_string());
        assert_eq!(told("2026-03-20"), "Budget 3, Spent 2000");
        assert_eq!(told("2026-03-31"), "Budget 3, Spent 3100");
    }

    // A place that is no number panics in the path of a debug build.
    #[gpui_kit::test]
    fn values_without_a_place_are_drawn_without_a_panic(cx: &mut TestAppContext) {
        struct Odd(Entity<Cursor>);
        impl Render for Odd {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let c = Theme::of(cx).c;
                let points = || [("2026-03-02", 1.), ("2026-03-03", 3.)].map(|(day, v)| (day.to_string(), v));
                let within = |id: &'static str, lo, hi| {
                    chart(id, &self.0, vec![Series::new("", c.chart1, points())], number_text).within(lo, hi)
                };
                div()
                    .w(px(400.))
                    .child(spark(&[1., f64::NAN, 2., f64::INFINITY, 3.], None, &c))
                    .child(spark(&[f64::MIN, f64::MAX], None, &c))
                    .child(within("equal", 5., 5.))
                    .child(within("zero", 0., 0.))
                    .child(within("nan", f64::NAN, 5.))
            }
        }
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::init(cx);
        });
        let (_, cx) = cx.add_window_view(|_, cx| Odd(cursor(cx)));
        cx.run_until_parked();
    }
}
