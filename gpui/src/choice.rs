// Yes or no, and one of a few: checkbox, switch, radio buttons, segments and tabs.
use std::fmt;
use std::rc::Rc;

use gpui_kit::accesskit::{Orientation, Toggled};
use gpui_kit::base::A11yDisabledExt;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::kit::{self, icon};
use crate::reveal::TabRow;
use crate::shape::PillShape;
use crate::theme::Theme;
use crate::tip::tip_stop;
use crate::tokens;

type Set = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Pick = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

// A mark with its text and a muted line under it, which are pressed as one.
fn labelled(
    mark: impl IntoElement,
    label: SharedString,
    help: Option<SharedString>,
    off: bool,
    c: &Colors,
) -> [AnyElement; 2] {
    // Fades the parts and not the control, whose ring would fade too.
    let part = || div().when(off, |d| d.opacity(tokens::OFF));
    let text = part()
        .flex()
        .flex_col()
        .min_w_0()
        .text_size(tokens::TEXT_BODY)
        .text_color(c.fg)
        .child(label)
        .children(help.map(|h| div().text_size(tokens::TEXT_SMALL).text_color(c.fg_muted).child(h)));
    // The mark stands in the middle of the first line.
    let mark = part().flex_none().pt(tokens::SPACE_2).child(mark);
    [mark.into_any_element(), text.into_any_element()]
}

/// A box that is on or off by itself, with its text. Use a [`Switch`](crate::Switch) for what works at once.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(accepted: bool) -> impl IntoElement {
/// Checkbox::new("terms", "I accept the terms", accepted)
///     .on_change(|on, _, _| println!("accepted: {on}"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    help: Option<SharedString>,
    on: Option<bool>,
    disabled: bool,
    invalid: bool,
    set: Option<Set>,
}

impl fmt::Debug for Checkbox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Checkbox")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl Checkbox {
    /// `on` is a `bool`, or `None` when some of the boxes below it are on and some is not.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: impl Into<Option<bool>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            help: None,
            on: on.into(),
            disabled: false,
            invalid: false,
            set: None,
        }
    }

    /// A muted line under the text.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks it as wrong, such as terms that are not accepted.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// What a press does, with the new value. A box that was half on goes on.
    pub fn on_change(mut self, set: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.set = Some(Rc::new(set));
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (on, disabled) = (self.on, self.disabled);
        let lit = on != Some(false);
        let line = match (self.invalid, lit) {
            (true, _) => c.err,
            (_, true) => c.primary,
            _ => c.control,
        };
        let mark = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(tokens::MARK)
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(line)
            .when(lit, |d| {
                let name = if on.is_some() { "check" } else { "remove" };
                d.bg(c.primary).child(icon(name, tokens::ICON_SMALL, c.on_primary))
            });
        let control = div()
            .id(self.id.clone())
            .role(Role::CheckBox)
            .aria_label(self.label.clone())
            .aria_toggled(on.map_or(Toggled::Mixed, Toggled::from))
            .when_some(self.help.clone(), |d, h| d.aria_description(h))
            .flex()
            .min_w_0()
            .items_start()
            .gap(tokens::SPACE_8)
            .p(tokens::SPACE_2)
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(transparent_black())
            .children(labelled(mark, self.label, self.help, disabled, &c))
            .focus_visible(move |d| d.border_color(c.focus))
            .when(!disabled, |d| {
                d.cursor_pointer().when_some(self.set, |d, set| {
                    d.on_click(move |_, w, cx| set(&(on != Some(true)), w, cx))
                })
            });
        tip_stop(control, &self.id, None, None, disabled, window, cx).a11y_disabled(disabled)
    }
}

/// A switch with its text at the left, for a setting that works at once.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(on: bool) -> impl IntoElement {
/// Switch::new("sync", "Sync over Wi-Fi only", on)
///     .help("Saves mobile data")
///     .on_change(|on, _, _| println!("sync: {on}"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    help: Option<SharedString>,
    on: bool,
    disabled: bool,
    quiet: bool,
    set: Option<Set>,
}

impl fmt::Debug for Switch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Switch")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl Switch {
    /// A switch that is on or off.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            help: None,
            on,
            disabled: false,
            quiet: false,
            set: None,
        }
    }

    /// A muted line under the text.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a press does, with the new value.
    pub fn on_change(mut self, set: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.set = Some(Rc::new(set));
        self
    }

    /// Small muted text from edge to edge, for a list of settings in a small panel.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (on, disabled) = (self.on, self.disabled);
        let mark = kit::toggle_mark(on, &c);
        let [mark, text] = if self.quiet {
            let part = || div().when(disabled, |d| d.opacity(tokens::OFF));
            let text = part()
                .min_w_0()
                .text_size(tokens::TEXT_META)
                .font_weight(FontWeight::MEDIUM)
                .text_color(c.fg_muted)
                .child(self.label.clone());
            [
                part().flex_none().child(mark).into_any_element(),
                text.into_any_element(),
            ]
        } else {
            labelled(mark, self.label.clone(), self.help.clone(), disabled, &c)
        };
        let control = div()
            .id(self.id.clone())
            .role(Role::Switch)
            .aria_label(self.label)
            .aria_toggled(on.into())
            .when_some(self.help, |d, h| d.aria_description(h))
            .flex()
            .min_w_0()
            .items_center()
            .justify_between()
            .gap(tokens::SPACE_12)
            .when(!self.quiet, |d| d.p(tokens::SPACE_2))
            .rounded(tokens::R_ROW)
            .border_1()
            .border_color(transparent_black())
            .children([text, mark])
            .focus_visible(move |d| d.border_color(c.focus))
            .when(!disabled, |d| {
                d.cursor_pointer()
                    .when_some(self.set, |d, set| d.on_click(move |_, w, cx| set(&!on, w, cx)))
            });
        tip_stop(control, &self.id, None, None, disabled, window, cx).a11y_disabled(disabled)
    }
}

/// One of [`Choices`](crate::Choices). A plain text is one too.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example() -> impl IntoElement {
/// Choices::radio("plan", "Plan", [
///     Choice::new("Free").help("One notebook"),
///     Choice::new("Team").disabled(true),
/// ], 0)
/// # }
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Choice {
    label: SharedString,
    help: Option<SharedString>,
    count: Option<usize>,
    disabled: bool,
}

impl Choice {
    /// A choice with this text.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            help: None,
            count: None,
            disabled: false,
        }
    }

    /// A muted line under the text of a radio button.
    pub fn help(mut self, text: impl Into<SharedString>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// How many things a tab holds. A screen reader says it after the text.
    pub fn count(mut self, n: usize) -> Self {
        self.count = Some(n);
        self
    }

    /// Cannot be chosen now. The arrow keys step over it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Into<SharedString>> From<T> for Choice {
    fn from(label: T) -> Self {
        Self::new(label)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Radio,
    Segments,
    Tabs,
    Pills,
}

impl Form {
    // The parts of a page, in a row that scrolls.
    fn is_tabs(self) -> bool {
        matches!(self, Self::Tabs | Self::Pills)
    }
}

/// One of a few, as radio buttons, segments, tabs or pills. Tab reaches the group, and the arrow keys, Home and End choose in
/// it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(chosen: usize) -> impl IntoElement {
/// Choices::segments("view", "View", ["Day", "Week", "Month"], chosen)
///     .on_pick(|at, _, _| println!("view {at}"))
/// # }
/// ```
#[derive(Clone, IntoElement)]
#[must_use]
pub struct Choices {
    id: ElementId,
    label: SharedString,
    form: Form,
    items: Vec<Choice>,
    at: Option<usize>,
    disabled: bool,
    pick: Option<Pick>,
}

impl fmt::Debug for Choices {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Choices")
            .field("id", &self.id)
            .field("form", &self.form)
            .field("items", &self.items)
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

// Where a key goes from `at` over the choices that can be made, or None when it goes nowhere.
pub(crate) fn step(key: &str, at: Option<usize>, items: &[Choice]) -> Option<usize> {
    let open = |i: &usize| !items[*i].disabled;
    let n = items.len();
    let at = at.filter(|i| *i < n);
    let to = match key {
        "right" | "down" => (at.map_or(0, |i| i + 1)..n).find(open),
        "left" | "up" => (0..at.unwrap_or(n)).rev().find(open),
        "home" => (0..n).find(open),
        "end" => (0..n).rev().find(open),
        _ => None,
    };
    to.filter(|to| Some(*to) != at)
}

impl Choices {
    fn new<T: Into<Choice>>(
        form: Form,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = T>,
        at: impl Into<Option<usize>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            form,
            items: items.into_iter().map(Into::into).collect(),
            at: at.into(),
            disabled: false,
            pick: None,
        }
    }

    /// Radio buttons under each other. `label` is what a screen reader calls the group, and `at` the one that is
    /// chosen.
    pub fn radio<T: Into<Choice>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = T>,
        at: impl Into<Option<usize>>,
    ) -> Self {
        Self::new(Form::Radio, id, label, items, at)
    }

    /// A few short words side by side in a track, for how something is shown.
    pub fn segments<T: Into<Choice>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = T>,
        at: impl Into<Option<usize>>,
    ) -> Self {
        Self::new(Form::Segments, id, label, items, at)
    }

    /// The parts of a page over a line. More tabs than fit scroll sideways, with a shade at the side where more are.
    pub fn tabs<T: Into<Choice>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = T>,
        at: impl Into<Option<usize>>,
    ) -> Self {
        Self::new(Form::Tabs, id, label, items, at)
    }

    /// Tabs with round ends and no line, for the views of one list, such as Open and Done. More than fit scroll sideways.
    pub fn pills<T: Into<Choice>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = T>,
        at: impl Into<Option<usize>>,
    ) -> Self {
        Self::new(Form::Pills, id, label, items, at)
    }

    /// Nothing can be chosen now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What a choice does, with its place in the list.
    pub fn on_pick(mut self, pick: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.pick = Some(Rc::new(pick));
        self
    }

    // The choice at `i`. `here` is whether the keys are on it.
    fn part(&self, i: usize, here: bool, ring: bool, c: &Colors, pills: &PillShape) -> impl Element + use<> {
        let item = &self.items[i];
        let on = self.at == Some(i);
        let off = self.disabled || item.disabled;
        let strong = c.fg_strong;
        let part = match self.form {
            Form::Radio => radio(i, item, on, ring, c),
            Form::Tabs => tab(i, item, on, ring, c),
            Form::Pills => pill(i, item, on, ring, c, pills),
            Form::Segments => kit::segment(i, item.label.clone(), on, c).when(ring, |d| d.border_color(c.focus)),
        };
        part.aria_label(kit::counted(&item.label, item.count))
            .aria_position_in_set(i + 1)
            .aria_size_of_set(self.items.len())
            // The focus stays on the group.
            .when(here, |d| d.aria_active_descendant())
            .when(off, |d| d.cursor_default())
            .when(item.disabled && !self.disabled, |d| d.opacity(tokens::OFF))
            .when(!off, |d| d.cursor_pointer())
            .when(!off && !on && self.form != Form::Radio, |d| {
                d.hover(move |d| d.text_color(strong))
            })
            .when_some(self.pick.clone().filter(|_| !off), |d, pick| {
                d.on_click(move |_, w, cx| pick(&i, w, cx))
            })
            .a11y_disabled(off)
    }
}

fn radio(id: usize, item: &Choice, on: bool, ring: bool, c: &Colors) -> Stateful<Div> {
    let mark = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(tokens::MARK)
        .rounded_full()
        .border_1()
        .border_color(if on { c.primary } else { c.control })
        .when(on, |d| {
            d.child(div().size(tokens::SPACE_8).rounded_full().bg(c.primary))
        });
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_toggled(on.into())
        .when_some(item.help.clone(), |d, h| d.aria_description(h))
        .flex()
        .items_start()
        .gap(tokens::SPACE_8)
        .p(tokens::SPACE_2)
        .rounded(tokens::R_ROW)
        .border_1()
        .border_color(if ring { c.focus } else { transparent_black() })
        .children(labelled(mark, item.label.clone(), item.help.clone(), false, c))
}

fn tab(id: usize, item: &Choice, on: bool, ring: bool, c: &Colors) -> Stateful<Div> {
    let line = if on { c.accent_2 } else { transparent_black() };
    div()
        .id(id)
        .role(Role::Tab)
        .aria_selected(on)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_6)
        .h(tokens::H_HEADER)
        .px(tokens::SPACE_8)
        .rounded(tokens::R_ROW)
        .border_1()
        .border_color(if ring { c.focus } else { transparent_black() })
        .text_size(tokens::TEXT_SMALL)
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on { c.fg_strong } else { c.fg_muted })
        .child(item.label.clone())
        .children(item.count.map(|n| {
            div()
                .text_size(tokens::TEXT_META)
                .text_color(c.fg_muted)
                .child(n.to_string())
        }))
        .child(
            div()
                .absolute()
                .bottom_0()
                .left(tokens::SPACE_8)
                .right(tokens::SPACE_8)
                .h(tokens::SPACE_2)
                .bg(line),
        )
}

fn pill(id: usize, item: &Choice, on: bool, ring: bool, c: &Colors, s: &PillShape) -> Stateful<Div> {
    let (ink, ground, line) = if on {
        ((s.text_on)(c), (s.ground_on)(c), (s.line_on)(c))
    } else {
        (c.fg_muted, (s.ground)(c), (s.line)(c))
    };
    div()
        .id(id)
        .role(Role::Tab)
        .aria_selected(on)
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_6)
        .h(tokens::H_CONTROL)
        .px(s.inset)
        .rounded(s.radius)
        .border_1()
        .border_color(if ring { c.focus } else { line })
        .bg(ground)
        .text_size(s.text)
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .child(item.label.clone())
        .children(
            item.count
                .map(|n| div().text_size(tokens::TEXT_META).child(n.to_string())),
        )
}

#[derive(Clone)]
struct Kept {
    focus: FocusHandle,
    row: TabRow,
}

impl RenderOnce for Choices {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Theme { c, shape, .. } = *Theme::of(cx);
        let (form, at, disabled) = (self.form, self.at, self.disabled);
        let kept = window.use_keyed_state(self.id.clone(), cx, |_, cx| Kept {
            focus: cx.focus_handle(),
            row: TabRow::default(),
        });
        let Kept { focus, row } = kept.read(cx).clone();
        let focus = focus.tab_index(0).tab_stop(!disabled);
        let focused = focus.is_focused(window);
        let keys = window.last_input_was_keyboard();
        // Without a choice the ring is on the first one.
        let ring_at = at.or_else(|| self.items.iter().position(|i| !i.disabled));
        let parts: Vec<_> = (0..self.items.len())
            .map(|i| {
                let here = focused && ring_at == Some(i);
                self.part(i, here, here && keys, &c, &shape.pill)
            })
            .collect();
        let Self {
            id, label, items, pick, ..
        } = self;
        let names = items.iter().map(|i| i.label.clone()).collect();
        let inside = match form {
            Form::Radio => vec![
                div()
                    .flex()
                    .flex_col()
                    .gap(tokens::SPACE_4)
                    .children(parts)
                    .into_any_element(),
            ],
            Form::Segments => vec![kit::track(kit::parts_row().children(parts), &c).into_any_element()],
            // The scroll handle knows the places of direct children only.
            Form::Tabs | Form::Pills => (0..)
                .zip(parts)
                .map(|(i, part)| row.tab(i, items.len(), at == Some(i), part))
                .collect(),
        };
        let role = match form {
            Form::Tabs | Form::Pills => Role::TabList,
            _ => Role::RadioGroup,
        };
        let group = div()
            .id(id)
            .role(role)
            .aria_label(label)
            .aria_orientation(if form == Form::Radio {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .track_focus(&focus)
            .when(form != Form::Radio, |d| d.flex())
            .when(form == Form::Segments, |d| d.flex_none().max_w_full())
            .when(form.is_tabs(), |d| row.scrolls(d).gap(tokens::SPACE_4))
            .when(form == Form::Tabs, |d| d.border_b_1().border_color(c.border))
            .when(disabled, |d| d.opacity(tokens::OFF))
            .when_some(pick.filter(|_| !disabled), |d, pick| {
                d.on_key_down(move |e, w, cx| {
                    if e.keystroke.modifiers.modified() {
                        return;
                    }
                    if let Some(to) = step(&e.keystroke.key, at, &items) {
                        cx.stop_propagation();
                        pick(&to, w, cx);
                    }
                })
            })
            .children(inside)
            .a11y_disabled(disabled);
        match form {
            Form::Tabs | Form::Pills => row.draw(group, at, names, &c).into_any_element(),
            _ => group.into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use gpui_kit::accesskit::Node;

    use super::*;
    use crate::dark;

    // GPUI's print of the accessibility tree leaves this out.
    #[test]
    fn a_screen_reader_is_told_which_choices_are_disabled() {
        let told = |choices: Choices| {
            [0, 1, 2].map(|i| {
                let mut node = Node::new(Role::Unknown);
                choices
                    .part(i, false, false, &dark(), &PillShape::default())
                    .write_a11y_info(&mut node);
                node.is_disabled()
            })
        };
        for form in [Form::Radio, Form::Segments, Form::Tabs, Form::Pills] {
            // Before and after an arrow key.
            for at in [0, 2] {
                let items = || [Choice::new("Day"), Choice::new("Week").disabled(true), "Month".into()];
                let choices = || Choices::new(form, "range", "Range", items(), at);
                assert_eq!(told(choices()), [false, true, false], "{form:?}");
                assert_eq!(told(choices().disabled(true)), [true; 3], "{form:?}");
            }
        }
    }

    #[test]
    fn keys_step_over_what_cannot_be_chosen_and_stop_at_the_ends() {
        let items = [
            Choice::new("Day").disabled(true),
            Choice::new("Week"),
            Choice::new("Month").disabled(true),
            Choice::new("Year"),
        ];
        for (key, at, to) in [
            ("right", Some(1), Some(3)),
            ("down", Some(3), None),
            ("left", Some(3), Some(1)),
            ("up", Some(1), None),
            ("home", Some(3), Some(1)),
            ("end", Some(1), Some(3)),
            ("end", Some(3), None),
            ("right", None, Some(1)),
            ("left", None, Some(3)),
            ("right", Some(9), Some(1)),
            ("a", Some(1), None),
        ] {
            assert_eq!(step(key, at, &items), to, "{key} from {at:?}");
        }
        assert_eq!(step("right", None, &[]), None);
    }
}
