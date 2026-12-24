// A control with its label over it and its help or error under it. The app keeps the state of the control, which is
// gpui-kit's; the look is ours.
use std::fmt;
use std::panic::Location;
use std::rc::Rc;

use gpui_kit::base::{A11yDisabledExt, OtpInput, OtpState, TimeField, TimeFieldState, TimeSegment};
use gpui_kit::component::combobox::{Combobox, ComboboxState};
use gpui_kit::component::date_picker::{DatePicker, DatePickerState};
use gpui_kit::component::input::{Input, InputState, NumberInput, Textarea, TextareaState};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::select::{SearchableVec, Select, SelectDelegate, SelectItem, SelectState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::{Disableable, Icon, IconName, Sizable, Size, StyleSized};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::days::{self, Days};
use crate::hooks::hooks;
use crate::kit::{NAME_W, cut_named, icon};
use crate::results::{Nothing, with_results};
use crate::said::{framed, numbered, plain, said};
use crate::select_keys::{close_list, in_list, text, with_keys};
use crate::slider::{Stops, room, slider, written};
use crate::swipe::watch_text;
use crate::theme::Theme;
use crate::tokens;

// What the control gets from its field.
struct Given {
    // The label, the unit, and that it must be filled in.
    name: SharedString,
    // The error, or the help.
    about: Option<SharedString>,
    placeholder: Option<SharedString>,
    before: Option<AnyElement>,
    after: Option<AnyElement>,
    disabled: bool,
    wrong: bool,
    // The colour of the frame.
    line: Hsla,
}

impl Given {
    // The name of the control. gpui-kit takes no description for an input, so what is under the field is in its name.
    fn said(&self) -> SharedString {
        with_about(&self.name, self.about.as_ref())
    }
}

type FindFocus = Box<dyn FnOnce(&mut Window, &mut App) -> FocusHandle>;
type FindKeys = Box<dyn FnOnce(&mut Window, &mut App) -> bool>;
type Draw = Box<dyn FnOnce(Given, &mut Window, &mut App) -> AnyElement>;

/// A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep
/// it in your view, and listen to its events there.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::input::InputState;
/// # fn example(name: &Entity<InputState>, name_missing: bool) -> impl IntoElement {
/// Field::text("Name", name).required().error(name_missing.then_some("Give it a name"))
/// # }
/// ```
#[derive(IntoElement)]
#[must_use]
pub struct Field {
    id: ElementId,
    // The call that made it, when its id is only its label.
    at: Option<&'static Location<'static>>,
    label: SharedString,
    label_hidden: bool,
    help: Option<SharedString>,
    error: Option<SharedString>,
    required: bool,
    disabled: bool,
    placeholder: Option<SharedString>,
    before: Option<AnyElement>,
    after: Option<AnyElement>,
    // What `after` says, when it is plain text.
    unit: Option<SharedString>,
    // Without a frame for a control that draws its own.
    framed: bool,
    // Read while drawing, since a field is made without a `cx`.
    find_focus: Option<FindFocus>,
    // Whether the keys are in what opened from the field, where the focus of the state does not reach.
    find_keys: Option<FindKeys>,
    draw: Draw,
}

impl fmt::Debug for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Field")
            .field("label", &self.label)
            .field("error", &self.error)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Field {
    fn made(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        framed: bool,
        draw: impl FnOnce(Given, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            at: None,
            label: label.into(),
            label_hidden: false,
            help: None,
            error: None,
            required: false,
            disabled: false,
            placeholder: None,
            before: None,
            after: None,
            unit: None,
            framed,
            find_focus: None,
            find_keys: None,
            draw: Box::new(draw),
        }
    }

    fn focused_by<S: Focusable>(mut self, state: &Entity<S>) -> Self {
        let state = state.clone();
        self.find_focus = Some(Box::new(move |_, cx| state.focus_handle(cx)));
        self
    }

    /// Any other control under a label, such as [`Choices`](crate::Choices) or a row of
    /// [`Checkbox`](crate::Checkbox)es. It shows by itself that it is disabled.
    #[track_caller]
    pub fn new(label: impl Into<SharedString>, control: impl IntoElement) -> Self {
        let (label, control) = (label.into(), control.into_any_element());
        Self {
            at: Some(Location::caller()),
            ..Self::made(ElementId::Name(label.clone()), label, false, move |_, _, _| control)
        }
    }

    /// A line of text. A state that is `masked` makes it a password field.
    pub fn text(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        let input = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, _, cx| {
            let (said, disabled) = (given.said(), given.disabled);
            stop(&input, disabled, cx);
            let draw = move |before, after| {
                let typed = Input::new(&input)
                    .appearance(false)
                    .small()
                    .aria_label(said)
                    .disabled(disabled)
                    .when_some(before, |i: Input, el: AnyElement| i.prefix(el))
                    .when_some(after, |i: Input, el: AnyElement| i.suffix(el));
                watched(typed, &input)
            };
            beside(given.before, given.after, Pixels::ZERO, INPUT_GAP, draw)
        })
        .focused_by(state)
    }

    /// Text over more lines. The state says how many it shows, with `rows` or `auto_grow`.
    pub fn area(label: impl Into<SharedString>, state: &Entity<TextareaState>) -> Self {
        let input = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, _, cx| {
            stop(&input, given.disabled, cx);
            Textarea::new(&input)
                .appearance(false)
                .small()
                .aria_label(given.said())
                .disabled(given.disabled)
                .into_any_element()
        })
        .focused_by(state)
    }

    /// A number with a button to make it smaller and one to make it larger. The state holds its step and its ends.
    pub fn number(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        let input = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, _, cx| {
            let (said, disabled) = (given.said(), given.disabled);
            stop(&input, disabled, cx);
            let draw = move |before, after| {
                let typed = NumberInput::new(&input)
                    .appearance(false)
                    .small()
                    .accessibility_label(said)
                    .disabled(disabled)
                    .when_some(before, |i: NumberInput, el: AnyElement| i.prefix(el))
                    .when_some(after, |i: NumberInput, el: AnyElement| i.suffix(el));
                watched(typed, &input)
            };
            beside(given.before, given.after, STEP_BUTTONS, Pixels::ZERO, draw)
        })
        .focused_by(state)
    }

    /// A code of a few signs, each in its own box.
    pub fn code(label: impl Into<SharedString>, state: &Entity<OtpState>) -> Self {
        let input = state.clone();
        Self::made(("field", state.entity_id()), label, false, move |given, window, cx| {
            let c = Theme::of(cx).c;
            let state = input.read(cx);
            // Also for the input in it, which has the same focus.
            let focus = state.focus_handle(cx).tab_index(0).tab_stop(!given.disabled);
            let typing = !given.disabled && focus.is_focused(window);
            let typed: Vec<char> = state.value().chars().collect();
            let next = typed.len().min(state.len().saturating_sub(1));
            let boxes = (0..state.len()).map(|at| {
                let here = typing && at == next;
                let line = if here || given.wrong || given.disabled {
                    given.line
                } else {
                    c.border_strong
                };
                let sign = typed.get(at).map(|sign| {
                    if state.is_masked() {
                        Icon::new(IconName::Asterisk).into_any_element()
                    } else {
                        sign.to_string().into_any_element()
                    }
                });
                let caret = here && sign.is_none() && state.cursor_visible(cx);
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(tokens::H_CONTROL)
                    .rounded(tokens::R_CONTROL)
                    .border_1()
                    .border_color(line)
                    .bg(c.field)
                    .text_size(tokens::TEXT_BODY)
                    .text_color(if given.disabled {
                        c.fg.opacity(tokens::OFF)
                    } else {
                        c.fg
                    })
                    .when(!given.disabled, |d| {
                        let focus = focus.clone();
                        d.on_mouse_down(MouseButton::Left, move |_, window, cx| focus.focus(window, cx))
                    })
                    .children(sign)
                    .when(caret, |d| {
                        let color = gpui_kit::component::Theme::global(cx).caret;
                        d.child(div().w(tokens::SPACE_2).h(tokens::TEXT_TITLE).bg(color))
                    })
            });
            let boxes = OtpInput::new(&input)
                .disabled(given.disabled)
                .flex()
                .gap(tokens::SPACE_4)
                .children(boxes);
            // The boxes have no name or place in the Tab order of their own.
            div()
                .id("code")
                .role(Role::TextInput)
                .aria_label(given.said())
                .when(!state.is_masked(), |d| d.aria_value(state.value().clone()))
                .when(!given.disabled || focus.is_focused(window), |d| d.track_focus(&focus))
                .child(boxes)
                .a11y_disabled(given.disabled)
                .into_any_element()
        })
        .focused_by(state)
    }

    /// One of a list that opens under the field. A state that is `searchable` has a search field in the list. Without it,
    /// letters find an entry whose value is a plain text.
    pub fn select<D>(label: impl Into<SharedString>, state: &Entity<SelectState<D>>) -> Self
    where
        D: SelectDelegate + 'static,
        <D::Item as SelectItem>::Value: PartialEq + Clone,
    {
        let select = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, window, cx| {
            let nothing = Nothing::default();
            let said = given.said();
            let list = Select::new(&select)
                .id(("select", select.entity_id()))
                .appearance(false)
                .small()
                .accessibility_label(given.said())
                .placeholder(given.placeholder.unwrap_or(hooks().strings.choose.into()))
                .search_placeholder(hooks().strings.search)
                .empty(nothing.drawn())
                .disabled(given.disabled)
                .when(given.disabled, |d| d.opacity(tokens::OFF));
            // gpui-kit lets go of the focus of a disabled one, so this part has it until the user moves it.
            let focus = select.focus_handle(cx);
            let kept = given.disabled && focus.is_focused(window) && !in_list("Select", window);
            let value = select.read(cx).selected_value().and_then(|value| text(value));
            with_keys(list, &select, given.disabled, window, cx)
                .child(nothing.tell(""))
                .id("select")
                .when(kept, |d| {
                    d.track_focus(&focus.tab_index(0).tab_stop(false))
                        .role(Role::ComboBox)
                        .aria_label(said)
                        .when_some(value, |d, value| d.aria_value(value))
                })
                .a11y_disabled(given.disabled)
                .into_any_element()
        })
        .focused_by(state)
    }

    /// One or several of a long list, found by typing.
    pub fn combobox<D>(label: impl Into<SharedString>, state: &Entity<ComboboxState<D>>) -> Self
    where
        D: SelectDelegate + 'static,
        <D::Item as SelectItem>::Value: PartialEq + Clone,
    {
        let combobox = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, window, cx| {
            let nothing = Nothing::default();
            let said = given.said();
            let list = Combobox::new(&combobox)
                .appearance(false)
                .small()
                .placeholder(given.placeholder.unwrap_or(hooks().strings.choose.into()))
                .search_placeholder(hooks().strings.search)
                .empty(nothing.drawn())
                .disabled(given.disabled)
                .when(given.disabled, |d| d.opacity(tokens::OFF));
            if given.disabled {
                close_list("Combobox", &combobox, window, cx);
            }
            // As in `select`.
            let focus = combobox.focus_handle(cx);
            let kept = given.disabled && focus.is_focused(window) && !in_list("Combobox", window);
            // The combobox cannot be named, so a group around it is.
            with_results(list, nothing, &combobox, given.disabled, window, cx)
                .id("combobox")
                .role(Role::Group)
                .aria_label(said)
                .when(kept, |d| d.track_focus(&focus.tab_index(0).tab_stop(false)))
                .a11y_disabled(given.disabled)
                .into_any_element()
        })
        .focused_by(state)
    }

    /// A day, or a period with `DatePickerState::range`, from a calendar that opens under the field. Make the state after
    /// [`init`](crate::init), or the keys do not reach its days.
    pub fn date(label: impl Into<SharedString>, state: &Entity<DatePickerState>) -> Self {
        let (date, open) = (state.clone(), state.clone());
        let mut field = Self::made(("field", state.entity_id()), label, true, move |given, window, cx| {
            let (name, said) = (given.name.clone(), given.said());
            let picker = DatePicker::new(&date)
                .appearance(false)
                .small()
                .cleanable(true)
                .accessibility_label(said)
                .placeholder(given.placeholder.unwrap_or(hooks().strings.choose_date.into()))
                .disabled(given.disabled)
                .when(given.disabled, |d| d.opacity(tokens::OFF));
            days::with_keys(picker, &date, name, given.disabled, window, cx)
        })
        .focused_by(state);
        field.find_keys = Some(Box::new(move |window, cx| {
            Days::of(&open, window, cx).read(cx).has_keys(window)
        }));
        field
    }

    /// A time of the day. The digits go to the hour and then to the minute, and the arrow keys change them. The state says
    /// whether it has seconds, or AM and PM.
    pub fn time(label: impl Into<SharedString>, state: &Entity<TimeFieldState>) -> Self {
        let time = state.clone();
        Self::made(("field", state.entity_id()), label, true, move |given, _, cx| {
            let c = Theme::of(cx).c;
            div()
                .id("time")
                .role(Role::Group)
                .aria_label(given.said())
                .text_size(tokens::TEXT_BODY)
                .text_color(c.fg_strong)
                .when(given.disabled, |d| d.opacity(tokens::OFF))
                .child(
                    TimeField::new(("time-of", time.entity_id()), &time)
                        .disabled(given.disabled)
                        .flex()
                        .items_center()
                        .h(tokens::H_CONTROL - tokens::LINE * 2.)
                        .px(tokens::SPACE_6)
                        .render_segment(move |part, state, _, _| {
                            // As wide as two zeros, so the parts stay in place while a digit changes.
                            part.min_w(tokens::H_PILL)
                                .text_center()
                                .rounded(tokens::R_ROW)
                                .when(state.segment() == TimeSegment::Period, |d| d.ml(tokens::SPACE_4))
                                .when(state.is_selected(), |d| d.bg(c.selection))
                                .into_any_element()
                        }),
                )
                .into_any_element()
        })
        .focused_by(state)
    }

    /// A number between two ends, or two of them, by dragging or with the keys. Tab stops at each handle.
    /// `number_text` writes it, and the track keeps its width at every value.
    pub fn slider(label: impl Into<SharedString>, state: &Entity<SliderState>) -> Self {
        let (shown, stops) = (state.clone(), state.clone());
        let mut field = Self::made(("field", state.entity_id()), label, false, move |given, window, cx| {
            let c = Theme::of(cx).c;
            let text = written(shown.read(cx).value());
            let room = room(&shown, window, cx);
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_12)
                .h(tokens::H_CONTROL)
                .when(given.disabled, |d| d.opacity(tokens::OFF))
                .child(slider(
                    &shown,
                    &given.name,
                    given.about.as_ref(),
                    given.disabled,
                    window,
                    cx,
                ))
                .child(
                    div()
                        .flex_none()
                        .w(room)
                        .text_right()
                        .whitespace_nowrap()
                        .text_size(tokens::TEXT_SMALL)
                        .text_color(c.fg_muted)
                        .font_features(tokens::even_digits())
                        .child(text),
                )
                .into_any_element()
        });
        let both = stops.clone();
        field.find_focus = Some(Box::new(move |window, cx| Stops::of(&stops, window, cx).first()));
        field.find_keys = Some(Box::new(move |window, cx| {
            Stops::of(&both, window, cx).has_keys(window)
        }));
        field
    }

    /// Leaves the label to the screen reader, where the page says already what the field is.
    pub fn label_hidden(mut self) -> Self {
        self.label_hidden = true;
        self
    }

    /// A muted line under the field, which a screen reader says after the label. An error takes its place.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the
    /// user comes back to it.
    pub fn error(mut self, text: Option<impl Into<SharedString>>) -> Self {
        self.error = text.map(Into::into);
        self
    }

    /// Must be filled in.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a select, combobox or date shows without a choice. Text fields have it in their state.
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text
    /// is cut and shows in full in a tooltip.
    pub fn prefix(mut self, el: impl IntoElement) -> Self {
        self.before = Some(el.into_any_element());
        self
    }

    /// Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label.
    /// A long one is cut as in `prefix`.
    pub fn suffix(mut self, el: impl IntoElement) -> Self {
        let mut el = el.into_any_element();
        self.unit = plain(&mut el);
        self.after = Some(el);
        self
    }
}

// Of a small input of gpui-kit: the line of its text, what is between its parts, and the two buttons of a number.
const INPUT_LINE: Rems = Rems(1.25);
const INPUT_GAP: Pixels = tokens::SPACE_4;
const STEP_BUTTONS: Pixels = tokens::SPACE_48;

// Draws an input with what stands before and after its value. gpui-kit never makes these narrower, so that a long text
// would leave no room for the value. How much there is shows only once the field has its place.
fn beside(
    before: Option<AnyElement>,
    after: Option<AnyElement>,
    buttons: Pixels,
    gap: Pixels,
    draw: impl FnOnce(Option<AnyElement>, Option<AnyElement>) -> AnyElement + 'static,
) -> AnyElement {
    let (mut before, mut after) = (before.map(Beside::new), after.map(Beside::new));
    if ![&before, &after]
        .into_iter()
        .any(|part| matches!(part, Some(Beside::Text(_))))
    {
        return draw(before.map(Beside::whole), after.map(Beside::whole));
    }
    canvas(
        move |b, window, cx| {
            let [first, last] = [&mut before, &mut after].map(|part| part.as_mut().map(|p| p.width(window, cx)));
            let gaps = gap * first.iter().chain(&last).count() as f32;
            let room = (b.size.width - buttons - Size::Small.input_px() * 2. - gaps - NAME_W).max(Pixels::ZERO);
            let [first, last] = shares(
                [&before, &after].map(|part| matches!(part, Some(Beside::Text(_)))),
                [first, last].map(Option::unwrap_or_default),
                room,
            );
            let before = before.map(|part| part.drawn(first));
            let mut input = draw(before, after.map(|part| part.drawn(last)));
            input.prepaint_as_root(b.origin, b.size.map(AvailableSpace::Definite), window, cx);
            input
        },
        |_, mut input, window, cx| input.paint(window, cx),
    )
    .w_full()
    .input_h(Size::Small)
    .into_any_element()
}

// The widths of two parts that ask for `asked`. Only a text can be `cut`, and of two long ones each gets half of the room.
fn shares(cut: [bool; 2], asked: [Pixels; 2], room: Pixels) -> [Pixels; 2] {
    let [first, last] = asked;
    let share = |own: Pixels, other: Pixels, other_cut: bool| {
        let left = room - other;
        own.min(if other_cut { left.max(room / 2.) } else { left })
            .max(Pixels::ZERO)
    };
    [
        if cut[0] { share(first, last, cut[1]) } else { first },
        if cut[1] { share(last, first, cut[0]) } else { last },
    ]
}

enum Beside {
    Text(SharedString),
    Drawn(AnyElement),
}

impl Beside {
    fn new(mut el: AnyElement) -> Self {
        plain(&mut el).map_or(Self::Drawn(el), Self::Text)
    }

    fn whole(self) -> AnyElement {
        match self {
            Self::Text(text) => text.into_any_element(),
            Self::Drawn(el) => el,
        }
    }

    fn width(&mut self, window: &mut Window, cx: &mut App) -> Pixels {
        // With the text style of the input, since it is laid out outside of it.
        let input = div()
            .input_text_size(Size::Small)
            .line_height(INPUT_LINE)
            .text_color(gpui_kit::component::Theme::global(cx).foreground);
        let all = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        match self {
            Self::Text(text) => {
                let line = input.whitespace_nowrap().child(text.clone());
                line.into_any_element().layout_as_root(all, window, cx).width.ceil()
            }
            Self::Drawn(el) => {
                // An element can be laid out only once, so this is the one that shows.
                let part = std::mem::replace(el, Empty.into_any_element());
                let mut part = input.child(part).into_any_element();
                let room = part.layout_as_root(all, window, cx);
                let laid = canvas(
                    move |b, window, cx| {
                        part.prepaint_at(b.origin, window, cx);
                        part
                    },
                    |_, mut part, window, cx| part.paint(window, cx),
                );
                *el = laid.w(room.width).h(room.height).into_any_element();
                room.width
            }
        }
    }

    // In the width it got. The name of the field says the text, or leaves it out.
    fn drawn(self, wide: Pixels) -> AnyElement {
        match self {
            Self::Text(text) => cut_named(text).w(wide).into_any_element(),
            Self::Drawn(el) => el,
        }
    }
}

// Tab passes an input that is off, where gpui-kit would stop. The input draws itself with what is set here.
fn stop<S: Focusable>(input: &Entity<S>, off: bool, cx: &App) {
    let _ = input.focus_handle(cx).tab_stop(!off);
}

// A long value scrolls sideways, so a swipe over it stays on the page.
fn watched(typed: impl IntoElement, input: &Entity<InputState>) -> AnyElement {
    div()
        .relative()
        .child(typed)
        .child(watch_text(input, |input| input.scroll_offset().x))
        .into_any_element()
}

pub(crate) fn with_about(name: &SharedString, about: Option<&SharedString>) -> SharedString {
    about.map_or_else(|| name.clone(), |about| format!("{name}, {about}").into())
}

// The help or the error in the name of a field.
#[derive(Clone, PartialEq)]
struct About {
    text: SharedString,
    wrong: bool,
}

// What the name has now. `before` is what it had in the last frame, and `None` in the first. A screen reader says the name
// again when it changes at the focus, and the error is read out by itself as it comes. So the name waits until the user is
// elsewhere, and only drops an error that is no longer there.
fn about(before: Option<Option<About>>, now: Option<About>, here: bool) -> Option<About> {
    match before {
        _ if !here => now,
        Some(old) if old == now || old.as_ref().is_none_or(|old| !old.wrong) => old,
        _ => now.filter(|now| !now.wrong),
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let focus = self.find_focus.map(|find| find(window, cx));
        let inside = self.find_keys.is_some_and(|find| find(window, cx));
        let focused = inside || focus.as_ref().is_some_and(|f| f.contains_focused(window, cx));
        let required = self.required.then(|| hooks().strings.required.into());
        let name: Vec<SharedString> = [Some(self.label.clone()), self.unit, required]
            .into_iter()
            .flatten()
            .collect();
        let disabled = self.disabled;
        // One that is disabled while it has the focus shows it to the keys.
        let here = focused && (!disabled || window.last_input_was_keyboard());
        let line = match (&self.error, here) {
            (Some(_), _) => c.err,
            (_, true) => c.focus,
            _ => c.border_strong,
        };
        let line = if disabled && !here {
            line.opacity(tokens::OFF)
        } else {
            line
        };
        let under = match (&self.error, &self.help) {
            (Some(error), _) => Some(About {
                text: (hooks().strings.wrong)(error).into(),
                wrong: true,
            }),
            (None, Some(help)) => Some(About {
                text: help.clone(),
                wrong: false,
            }),
            _ => None,
        };
        let kept = window.use_keyed_state((self.id.clone(), "about"), cx, |_, _| None);
        // Someone who comes back to the window comes back to the field too.
        let here = focused && window.is_window_active();
        let about = kept.update(cx, |kept, _| {
            let about = about(kept.take(), under, here);
            *kept = Some(about.clone());
            about
        });
        let given = Given {
            name: name.join(", ").into(),
            about: about.map(|about| about.text),
            placeholder: self.placeholder,
            before: self.before,
            after: self.after,
            disabled,
            wrong: self.error.is_some(),
            line,
        };
        let control = (self.draw)(given, window, cx);
        let control = if self.framed {
            div()
                .flex()
                .items_center()
                .w_full()
                .min_h(tokens::H_CONTROL)
                .rounded(tokens::R_CONTROL)
                .border_1()
                .border_color(line)
                .bg(c.field)
                .child(div().flex_1().min_w_0().child(control))
                .into_any_element()
        } else {
            control
        };
        let label = (!self.label_hidden).then(|| {
            div()
                .id("label")
                .flex()
                .gap(tokens::SPACE_4)
                .text_size(tokens::TEXT_SMALL)
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg)
                .child(div().min_w_0().child(self.label))
                .when(self.required, |d| d.child(div().text_color(c.err).child("*")))
                .when_some(focus.filter(|_| !disabled), |d, focus| {
                    d.on_click(move |_, window, cx| focus.focus(window, cx))
                })
        });
        let under = match (self.error, self.help) {
            (Some(error), _) => Some(
                div()
                    .id("error")
                    .flex()
                    .items_start()
                    .gap(tokens::SPACE_4)
                    .text_color(c.err)
                    .child(
                        div()
                            .pt(tokens::SPACE_2)
                            .child(icon("error", tokens::ICON_SMALL, c.err)),
                    )
                    .child(div().min_w_0().child(LiveRegion::new("text", error))),
            ),
            (None, Some(help)) => Some(div().id("help").text_color(c.fg_muted).child(said(help))),
            _ => None,
        };
        let (id, frame) = match self.at {
            Some(at) => numbered("field", at, vec![self.id], window, cx),
            None => (self.id, Rc::default()),
        };
        let field = div()
            .id(id)
            .flex()
            .flex_col()
            .w_full()
            .min_w_0()
            .gap(tokens::SPACE_4)
            .children(label)
            .child(control)
            .children(under.map(|d| d.text_size(tokens::TEXT_META)));
        framed(field, frame)
    }
}

/// The state of a [`Field::select`](crate::Field::select) over plain texts, with the one at `at` chosen.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(window: &mut Window, cx: &mut App) -> impl IntoElement {
/// let city = select_state(["Oslo", "Bergen"], Some(0), window, cx);
/// Field::select("City", &city)
/// # }
/// ```
pub fn select_state(
    items: impl IntoIterator<Item = impl Into<SharedString>>,
    at: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SelectState<SearchableVec<SharedString>>> {
    let items: Vec<SharedString> = items.into_iter().map(Into::into).collect();
    let at = at.filter(|i| *i < items.len()).map(gpui_kit::component::IndexPath::new);
    cx.new(|cx| SelectState::new(SearchableVec::new(items), at, window, cx))
}
