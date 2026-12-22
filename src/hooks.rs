// What an app can answer for the components. Kept per thread and not in a global, since a tooltip and a day's text are
// made without a `cx`; all drawing is on the thread that calls `init`.
use std::cell::Cell;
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

/// What the components ask the app. Pass it to `init_with` with the ones your app answers itself:
/// `Hooks { now_ms: my_clock, ..Hooks::default() }`.
#[derive(Clone, Copy)]
pub struct Hooks {
    /// The colours of code, for these colours and whether they are dark. The default uses the `syn_*` colours.
    pub highlight_theme: fn(&Colors, bool) -> Arc<HighlightTheme>,
    /// How a YYYY-MM-DD day is written, with the time now. The default writes "22 Dec", with the year when it is another.
    pub day_text: fn(&str, i64) -> String,
    /// The time now in milliseconds since 1970. Set it to draw the same picture every day.
    pub now_ms: fn() -> i64,
    /// An extra child for an element with this tooltip, so a test can find the element by it. The default adds none.
    pub tooltip_mark: fn(&SharedString) -> Option<AnyElement>,
    /// The words components show by themselves. The default is English.
    pub strings: Strings,
}

const DEFAULT: Hooks = Hooks {
    highlight_theme,
    day_text,
    now_ms,
    tooltip_mark: |_| None,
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
    let this_year = now.to_zoned(TimeZone::system()).year();
    let form = if day.year() == this_year { "%-d %b" } else { "%-d %b %Y" };
    day.strftime(form).to_string()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
