// What an app can answer for the components. Kept per thread and not in a global, since a tooltip and a day's text are
// made without a `cx`; all drawing is on the thread that calls `init`.
use std::cell::Cell;
use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::component::highlighter::HighlightTheme;
use gpui_kit::{AnyElement, SharedString};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use crate::colours::Colors;
use crate::highlight::highlight_theme;
use crate::strings::{ENGLISH, Strings};

/// How much of a date shows under a chart, by the length of its period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DateForm {
    /// "22 Dec", up to three months.
    Day,
    /// "Dec", up to two years.
    Month,
    /// "Dec 2025", where the same month would show twice.
    MonthYear,
    /// "2025", for longer periods.
    Year,
}

/// What the components ask the app. Pass it to [`init_with`](crate::init_with) with the ones your app answers itself:
/// `Hooks { now_ms: my_clock, ..Hooks::default() }`. End with the default, since hooks are added in minor versions.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(cx: &mut App) {
/// let hooks = Hooks {
///     number_text: |n, _, most| format!("{n:.most$}").replace('.', ","),
///     strings: Strings { cancel: "Avbryt", close: "Lukk", ..Strings::default() },
///     ..Hooks::default()
/// };
/// init_with(hooks, cx);
/// # }
/// ```
#[derive(Clone, Copy)]
pub struct Hooks {
    /// The colours of code, for these colours and whether they are dark. The default uses the `syn_*` colours.
    pub highlight_theme: fn(&Colors, bool) -> Arc<HighlightTheme>,
    /// How a YYYY-MM-DD day is written, with the time now. The default writes "22 Dec", with the year when it is
    /// another.
    pub day_text: fn(&str, i64) -> String,
    /// How a YYYY-MM-DD day is written under a chart. The default is English.
    pub axis_date: fn(&str, DateForm) -> String,
    /// How a number is written, with the fewest and the most decimals. The default writes "1,234.5".
    pub number_text: fn(f64, usize, usize) -> String,
    /// Which of two names comes first from A to Z, for [`Sort::words`](crate::table::Sort::words). The default compares digits
    /// by their value, so "Day 2" is before "Day 10", and ignores capitals. Letters such as É and Å come after Z: where they
    /// belong depends on the language, so give the order of yours. Yours compares the digits too.
    pub word_order: fn(&str, &str) -> Ordering,
    /// The time now in milliseconds since 1970. Set it to draw the same picture every day.
    pub now_ms: fn() -> i64,
    /// An extra child for an element with this tooltip, so a test can find the element by it. The default adds none.
    pub tooltip_mark: fn(&SharedString) -> Option<AnyElement>,
    /// What [`kit::failed`](crate::kit::failed) says of a failure: the line, and the reason that goes behind Details when
    /// it means nothing to the user. The default hides the words of decoders, status codes and the system. An app that
    /// knows its own reasons can hide all others.
    pub failure: fn(&str) -> (String, Option<String>),
    /// The words components show by themselves. The default is English.
    pub strings: Strings,
}

impl fmt::Debug for Hooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hooks")
            .field("strings", &self.strings)
            .finish_non_exhaustive()
    }
}

const DEFAULT: Hooks = Hooks {
    highlight_theme,
    day_text,
    axis_date,
    number_text,
    word_order,
    now_ms,
    tooltip_mark: |_| None,
    failure: crate::kit::plain,
    strings: ENGLISH,
};

impl Default for Hooks {
    fn default() -> Self {
        DEFAULT
    }
}

thread_local! {
    static HOOKS: Cell<Hooks> = const { Cell::new(DEFAULT) };
}

pub(crate) fn set(hooks: Hooks) {
    HOOKS.set(hooks);
}

pub(crate) fn hooks() -> Hooks {
    HOOKS.get()
}

fn day_text(text: &str, now: i64) -> String {
    let Ok(day) = text.parse::<Date>() else {
        return text.to_owned();
    };
    let now = Timestamp::from_millisecond(now).unwrap_or(Timestamp::UNIX_EPOCH);
    let this_year = now.to_zoned_datetime(TimeZone::system()).year();
    let form = if day.year() == this_year { "%-d %b" } else { "%-d %b %Y" };
    day.strftime(form).to_string()
}

fn axis_date(text: &str, form: DateForm) -> String {
    let Ok(day) = text.parse::<Date>() else {
        return text.to_owned();
    };
    let form = match form {
        DateForm::Day => "%-d %b",
        DateForm::Month => "%b",
        DateForm::MonthYear => "%b %Y",
        DateForm::Year => "%Y",
    };
    day.strftime(form).to_string()
}

fn number_text(n: f64, least: usize, most: usize) -> String {
    if !n.is_finite() {
        return n.to_string();
    }
    let fixed = format!("{:.*}", most, n.abs());
    let (int, frac) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let frac = format!("{:0<least$}", frac.trim_end_matches('0'));
    let mut out = String::new();
    if n < 0.0 && fixed.contains(|c| ('1'..='9').contains(&c)) {
        out.push('−');
    }
    for (i, digit) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    if !frac.is_empty() {
        out.push('.');
        out.push_str(&frac);
    }
    out
}

fn word_order(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let (mut a, mut b) = (a.as_str(), b.as_str());
    loop {
        let (a_text, b_text) = (after_digits(a), after_digits(b));
        let order = if a_text.len() < a.len() && b_text.len() < b.len() {
            // Without zeros in front the longer one is larger, so no number type has to hold them.
            let x = a[..a.len() - a_text.len()].trim_start_matches('0');
            let y = b[..b.len() - b_text.len()].trim_start_matches('0');
            (a, b) = (a_text, b_text);
            x.len().cmp(&y.len()).then_with(|| x.cmp(y))
        } else {
            let (mut x, mut y) = (a.chars(), b.chars());
            let (first, second) = (x.next(), y.next());
            if first.is_none() && second.is_none() {
                return Ordering::Equal;
            }
            (a, b) = (x.as_str(), y.as_str());
            first.cmp(&second)
        };
        if order.is_ne() {
            return order;
        }
    }
}

fn after_digits(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_ascii_digit())
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;

    #[test]
    fn a_number_has_groups_and_the_decimals_it_needs() {
        assert_eq!(number_text(1_234_567.5, 0, 2), "1,234,567.5");
        assert_eq!(number_text(-999.0, 2, 2), "−999.00");
        assert_eq!(number_text(-0.001, 0, 2), "0");
        assert_eq!(number_text(100.0, 0, 0), "100");
    }

    #[cfg(feature = "charts")]
    #[test]
    fn a_chart_writes_numbers_and_dates_as_the_app_does() {
        set(Hooks {
            day_text: |day, _| format!("day {day}"),
            number_text: |n, least, most| format!("{n} in {least} to {most}"),
            ..DEFAULT
        });
        let texts = (crate::chart::day_text(0), crate::chart::percent_text(1.46));
        set(DEFAULT);
        assert_eq!(texts, ("day 1970-01-01".into(), "+1.5 in 1 to 1%".into()));
    }
}
