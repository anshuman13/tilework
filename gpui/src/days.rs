// The keys of the calendar under a date field. gpui-kit draws the calendar and keeps it to itself: it never gives it the
// focus, shows no day the keys are on and leaves it out of the accessibility tree. So while it is open, an unseen part
// behind the field has the focus. That part moves the calendar's own state and is what a screen reader finds.
use gpui_kit::accesskit;
use gpui_kit::base::actions::Cancel;
use gpui_kit::base::{CalendarState, Date, LayoutDirection};
use gpui_kit::component::date_picker::DatePickerState;
use gpui_kit::component::input::Delete;
use gpui_kit::prelude::*;
use gpui_kit::*;
use jiff::Span;
use jiff::civil;

use crate::held::{once, repeats};
use crate::hooks::hooks;

pub(crate) const CONTEXT: &str = "Days";
// How many days in a row can be disabled before the keys stop looking for the next one.
const FAR: usize = 800;

#[derive(Clone, Copy, PartialEq)]
enum Key {
    Left,
    Right,
    Up,
    Down,
    MonthBefore,
    MonthAfter,
    Close,
    Clear,
    Next,
    Back,
}

#[derive(Clone, PartialEq, Action)]
#[action(namespace = tilework, no_json, no_register)]
struct Press(Key);

// Every calendar there is. The one of a field is found among them by where it is drawn.
#[derive(Default)]
struct Calendars(Vec<WeakEntity<CalendarState>>);

impl Global for Calendars {}

pub(crate) fn init(cx: &mut App) {
    let keys = [
        ("left", Key::Left),
        ("right", Key::Right),
        ("up", Key::Up),
        ("down", Key::Down),
        ("pageup", Key::MonthBefore),
        ("pagedown", Key::MonthAfter),
        ("escape", Key::Close),
        ("delete", Key::Clear),
        ("backspace", Key::Clear),
        ("tab", Key::Next),
        ("shift-tab", Key::Back),
    ];
    cx.bind_keys(keys.map(|(key, does)| KeyBinding::new(key, Press(does), Some(CONTEXT))));
    // The day hears them itself, because a binding does not tell a held key from a new press.
    cx.bind_keys(["enter", "space"].map(|key| KeyBinding::new(key, NoAction {}, Some(CONTEXT))));
    cx.observe_new::<CalendarState>(|_, _, cx| {
        let new = cx.weak_entity();
        let all = &mut cx.default_global::<Calendars>().0;
        all.retain(|calendar| calendar.upgrade().is_some());
        all.push(new);
    })
    .detach();
}

#[derive(Clone, Copy)]
enum Step {
    Days(i64),
    Months(i64),
}

impl Step {
    fn from(self, day: civil::Date) -> Option<civil::Date> {
        let span = match self {
            Self::Days(n) => Span::new().days(n),
            Self::Months(n) => Span::new().months(n),
        };
        day.checked_add(span).ok()
    }
}

// The day a step leads to. It passes by the disabled ones, and stays when there is no other.
fn step(from: civil::Date, by: Step, off: impl Fn(civil::Date) -> bool) -> civil::Date {
    let on = |start: Option<civil::Date>, n: i64| {
        std::iter::successors(start, move |day| Step::Days(n).from(*day)).take(FAR)
    };
    let to = by.from(from);
    let found = match by {
        Step::Days(n) => on(to, n).find(|day| !off(*day)),
        // Also a day between here and there, when all days after it are disabled.
        Step::Months(n) => on(to, n.signum()).find(|day| !off(*day)).or_else(|| {
            on(to, -n.signum())
                .take_while(|day| *day != from)
                .find(|day| !off(*day))
        }),
    };
    found.unwrap_or(from)
}

// The day itself, or the nearest one that can be chosen, first of those that come.
fn open_day(day: civil::Date, off: impl Fn(civil::Date) -> bool) -> civil::Date {
    if !off(day) {
        return day;
    }
    let next = step(day, Step::Days(1), &off);
    if next != day {
        next
    } else {
        step(day, Step::Days(-1), &off)
    }
}

fn is_off(calendar: &CalendarState, day: civil::Date) -> bool {
    calendar.disabled_matcher_ref().is_some_and(|off| off.matched(&day))
}

fn in_view(calendar: &CalendarState, day: civil::Date) -> bool {
    let from = calendar.current_year() * 12 + i32::from(calendar.current_month());
    let month = i32::from(day.year()) * 12 + i32::from(day.month()) - from;
    usize::try_from(month).is_ok_and(|n| n < calendar.number_of_months().max(1))
}

fn view(calendar: &mut CalendarState, year: i32, month: u8) {
    calendar.select_year(year);
    calendar.select_month(month);
}

// What the calendar holds while the keys are on `day`: gpui-kit marks no day but the chosen ones, so that day is marked
// as if it was chosen. A period shows up to it.
fn marked(chosen: Date, day: civil::Date) -> Date {
    match chosen {
        Date::Single(_) => Date::Single(Some(day)),
        Date::Range(Some(first), None) if day >= first => Date::Range(Some(first), Some(day)),
        Date::Range(..) => Date::Range(Some(day), None),
    }
}

pub(crate) struct Days {
    focus: FocusHandle,
    calendar: Option<WeakEntity<CalendarState>>,
    open: bool,
    // The day the keys are on, once they moved.
    day: Option<civil::Date>,
    // What is chosen, while the calendar marks the day of the keys in its place.
    chosen: Option<Date>,
}

impl Days {
    pub(crate) fn of(picker: &Entity<DatePickerState>, window: &mut Window, cx: &mut App) -> Entity<Self> {
        window.use_keyed_state(("days", picker.entity_id()), cx, |_, cx| Self {
            focus: cx.focus_handle(),
            calendar: None,
            open: false,
            day: None,
            chosen: None,
        })
    }

    pub(crate) fn has_keys(&self, window: &Window) -> bool {
        self.open && self.focus.is_focused(window)
    }

    fn calendar(&self) -> Option<Entity<CalendarState>> {
        self.calendar.as_ref()?.upgrade()
    }

    fn here(&self, calendar: &CalendarState) -> civil::Date {
        let first = i16::try_from(calendar.current_year())
            .ok()
            .and_then(|year| civil::Date::new(year, calendar.current_month().cast_signed(), 1).ok());
        let chosen = self.chosen.unwrap_or(calendar.date()).start();
        [self.day, chosen, Some(calendar.today())]
            .into_iter()
            .flatten()
            .find(|day| in_view(calendar, *day))
            .or(first)
            .unwrap_or_else(|| calendar.today())
    }

    fn go(&mut self, day: civil::Date, cx: &mut Context<Self>) {
        let Some(calendar) = self.calendar() else { return };
        self.day = Some(day);
        calendar.update(cx, |calendar, cx| {
            let chosen = *self.chosen.get_or_insert(calendar.date());
            let (year, month) = (calendar.current_year(), calendar.current_month());
            calendar.apply_date(marked(chosen, day));
            view(calendar, year, month);
            if !in_view(calendar, day) {
                view(calendar, day.year().into(), day.month().unsigned_abs());
            }
            cx.notify();
        });
        cx.notify();
    }

    fn step(&mut self, by: Step, cx: &mut Context<Self>) {
        let Some(calendar) = self.calendar() else { return };
        let calendar = calendar.read(cx);
        let day = step(self.here(calendar), by, |day| is_off(calendar, day));
        self.go(day, cx);
    }

    // Gives the calendar back what is chosen.
    fn unmark(&mut self, cx: &mut Context<Self>) {
        if let Some((calendar, chosen)) = self.calendar().zip(self.chosen.take()) {
            calendar.update(cx, |calendar, cx| {
                let (year, month) = (calendar.current_year(), calendar.current_month());
                calendar.apply_date(chosen);
                view(calendar, year, month);
                cx.notify();
            });
        }
    }

    fn choose(&mut self, cx: &mut Context<Self>) {
        let Some(calendar) = self.calendar() else { return };
        let day = self.here(calendar.read(cx));
        if is_off(calendar.read(cx), day) {
            return;
        }
        self.unmark(cx);
        self.day = Some(day);
        calendar.update(cx, |calendar, cx| {
            let (year, month) = (calendar.current_year(), calendar.current_month());
            calendar.activate_date(day, cx);
            view(calendar, year, month);
        });
        cx.notify();
    }
}

fn press(key: Key, days: &Entity<Days>, picker: &Entity<DatePickerState>, window: &mut Window, cx: &mut App) {
    let field = picker.focus_handle(cx);
    let step = |by: Step, cx: &mut App| days.update(cx, |days, cx| days.step(by, cx));
    let (before, after) = if LayoutDirection::global(cx).is_rtl() {
        (1, -1)
    } else {
        (-1, 1)
    };
    match key {
        Key::Left => step(Step::Days(before), cx),
        Key::Right => step(Step::Days(after), cx),
        Key::Up => step(Step::Days(-7), cx),
        Key::Down => step(Step::Days(7), cx),
        Key::MonthBefore => step(Step::Months(-1), cx),
        Key::MonthAfter => step(Step::Months(1), cx),
        Key::Close | Key::Back => {
            field.focus(window, cx);
            field.dispatch_action(&Cancel, window, cx);
        }
        Key::Clear => {
            field.focus(window, cx);
            field.dispatch_action(&Delete, window, cx);
        }
        Key::Next => {
            if to_time(&field, window, cx) {
                return;
            }
            // The window's own Tab goes on from the field.
            field.focus(window, cx);
            field.dispatch_action(&Cancel, window, cx);
            cx.propagate();
        }
    }
}

// Goes to the time under the calendar, if there is one. It is drawn over the page, so it comes last in the Tab order.
fn to_time(field: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    field.focus(window, cx);
    for _ in 0..FAR {
        window.focus_next(cx);
        if field.is_focused(window) {
            return false;
        }
        if field.contains_focused(window, cx) {
            return true;
        }
    }
    false
}

// Runs after each frame: gpui-kit does not tell when the calendar opens and closes.
fn follow(days: &Entity<Days>, picker: &Entity<DatePickerState>, window: &mut Window, cx: &mut App) {
    let field = picker.focus_handle(cx);
    let drawn = |calendar: &Entity<CalendarState>, cx: &App| field.contains(&calendar.read(cx).focus_handle, window);
    let known = days.read(cx).calendar();
    let calendar = known.filter(|calendar| drawn(calendar, cx)).or_else(|| {
        let all = cx.try_global::<Calendars>()?;
        all.0
            .iter()
            .filter_map(WeakEntity::upgrade)
            .find(|calendar| drawn(calendar, cx))
    });
    let was = days.read(cx).open;
    let focus = days.read(cx).focus.clone();
    let Some(calendar) = calendar else {
        if was {
            let chosen = picker.read(cx).date();
            days.update(cx, |days, cx| {
                days.open = false;
                days.day = None;
                // Also without the first day of a period that was not finished.
                days.chosen = Some(chosen);
                days.unmark(cx);
                cx.notify();
            });
            if focus.is_focused(window) {
                field.focus(window, cx);
            }
        }
        return;
    };
    if !was {
        days.update(cx, |days, cx| {
            days.open = true;
            days.calendar = Some(calendar.downgrade());
            let state = calendar.read(cx);
            let day = state.date().start().unwrap_or_else(|| state.today());
            let day = open_day(day, |day| is_off(state, day));
            if window.last_input_was_keyboard() {
                days.go(day, cx);
            } else {
                calendar.update(cx, |calendar, cx| {
                    view(calendar, day.year().into(), day.month().unsigned_abs());
                    cx.notify();
                });
            }
            cx.notify();
        });
    }
    if field.is_focused(window) || calendar.read(cx).focus_handle.is_focused(window) {
        focus.focus(window, cx);
    }
}

/// `control` is the picker of gpui-kit, and `name` what a screen reader calls it.
pub(crate) fn with_keys(
    control: impl IntoElement,
    picker: &Entity<DatePickerState>,
    name: SharedString,
    off: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let days = Days::of(picker, window, cx);
    if off && days.read(cx).open {
        // `follow` gives the focus back to the field.
        let field = picker.focus_handle(cx);
        window.defer(cx, move |window, cx| field.dispatch_action(&Cancel, window, cx));
    }
    let part = days.read(cx).open.then(|| grid(&days, picker, name, cx)).flatten();
    let (seen, state) = (days.clone(), picker.clone());
    let watch = canvas(
        |_, _, _| {},
        move |_, (), window, cx| {
            let days = seen.clone();
            window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                // The pointer chooses by what is chosen, not by the day of the keys.
                if phase == DispatchPhase::Capture && days.read(cx).chosen.is_some() {
                    days.update(cx, |days, cx| {
                        days.unmark(cx);
                        days.day = None;
                        cx.notify();
                    });
                }
            });
            window.defer(cx, move |window, cx| follow(&seen, &state, window, cx));
        },
    );
    let field = if off { div() } else { once(div(), "") };
    field
        .relative()
        .child(watch.absolute().size_0())
        .children(part)
        .child(control)
        .into_any_element()
}

fn grid(
    days: &Entity<Days>,
    picker: &Entity<DatePickerState>,
    name: SharedString,
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let words = hooks().strings;
    let state = days.read(cx);
    let calendar = state.calendar()?;
    let calendar = calendar.read(cx);
    let day = state.here(calendar);
    let chosen = state.chosen.unwrap_or(calendar.date());
    let month = |id: &'static str, name: &'static str, by: i64| {
        let days = days.clone();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(name)
            .absolute()
            .size_0()
            .on_a11y_action(accesskit::Action::Click, move |_, _, cx| {
                days.update(cx, |days, cx| days.step(Step::Months(by), cx));
            })
    };
    let (days, picker) = (days.clone(), picker.clone());
    let chosen_by = days.clone();
    let cell = div()
        // Another part for each day, so that a screen reader says the day as the focus comes to it.
        .id(SharedString::from(day.to_string()))
        .role(Role::GridCell)
        .aria_label((words.day)(day))
        .aria_selected(chosen.is_active(&day) || chosen.is_in_range(&day))
        .size_full()
        .key_context(CONTEXT)
        .track_focus(&state.focus)
        .on_key_down(move |e, window, cx| {
            let key = &e.keystroke;
            if !key.modifiers.modified() && matches!(key.key.as_str(), "enter" | "space") {
                cx.stop_propagation();
                if !repeats(e, window) {
                    chosen_by.update(cx, |days, cx| days.choose(cx));
                }
            }
        })
        .on_action(move |key: &Press, window, cx| press(key.0, &days, &picker, window, cx));
    Some(
        div()
            .id("days")
            .role(Role::Grid)
            .aria_label(name)
            .absolute()
            .inset_0()
            .child(month("month-before", words.month_before, -1))
            .child(cell)
            .child(month("month-after", words.month_after, 1)),
    )
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use jiff::civil::{Weekday, date};

    use super::*;

    fn weekend(day: civil::Date) -> bool {
        matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday)
    }

    #[test]
    fn a_step_passes_by_disabled_days() {
        let friday = date(2027, 5, 14);
        assert_eq!(step(friday, Step::Days(1), weekend), date(2027, 5, 17));
        assert_eq!(step(date(2027, 5, 17), Step::Days(-1), weekend), friday);
        // 14 August is a Saturday.
        assert_eq!(step(date(2027, 7, 14), Step::Months(1), weekend), date(2027, 8, 16));
        assert_eq!(open_day(date(2027, 5, 15), weekend), date(2027, 5, 17));
    }

    #[test]
    fn a_step_stops_at_the_last_day_that_can_be_chosen() {
        let last = date(2027, 5, 20);
        let after = |day| day > last;
        assert_eq!(step(last, Step::Days(1), after), last);
        assert_eq!(step(date(2027, 5, 14), Step::Days(7), after), date(2027, 5, 14));
        assert_eq!(step(date(2027, 5, 14), Step::Months(1), after), last);
        assert_eq!(open_day(date(2027, 6, 1), after), last);
        assert_eq!(step(last, Step::Months(1), |_| true), last);
    }

    #[test]
    fn a_month_ends_on_its_last_day() {
        let to = step(date(2027, 1, 31), Step::Months(1), |_| false);
        assert_eq!(to, date(2027, 2, 28));
    }
}
