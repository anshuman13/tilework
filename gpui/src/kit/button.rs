// Buttons, switches and choices. The caller adds `on_click`.
use std::panic::Location;

use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::card::ROW_GROUP;
use super::text::{full, icon, name_in};
use crate::colours::Colors;
use crate::keys;
use crate::press::{pressed, pressed_filled};
use crate::reveal::placed;
use crate::said::listed;
use crate::theme::Theme;
use crate::tip::{Cut, tip_keys};
use crate::tokens;

/// A filter chip: muted outline, filled when chosen. Tab reaches it, and Enter or Space presses it. A name longer than the
/// row is cut and shows in full in a tooltip. Give a row of chips `flex_wrap`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(on: bool, c: &Colors) -> impl IntoElement {
/// kit::chip("mine", "Only mine", on, c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn chip(id: impl Into<ElementId>, text: impl Into<SharedString>, on: bool, c: &Colors) -> Stateful<Div> {
    let text = text.into();
    let cut = Cut::default();
    let chip = div()
        .id(id)
        .role(Role::Button)
        .aria_toggled(on.into())
        .aria_label(text.clone())
        .flex()
        .flex_none()
        .max_w_full()
        .items_center()
        .h(px(26.))
        .px(tokens::SPACE_12)
        .rounded_full()
        .border_1()
        .text_size(tokens::TEXT_SMALL)
        .cursor_pointer()
        .when(on, |d| {
            d.bg(c.primary)
                .border_color(c.primary)
                .text_color(c.on_primary)
                .active(pressed_filled(c.primary, c.on_primary, c))
        })
        .when(!on, |d| {
            d.border_color(c.border_strong)
                .bg(c.field)
                .text_color(c.fg)
                .hover(|d| d.bg(c.list_hover))
                .active(pressed(c.list_hover, c))
        })
        .child(name_in(text.clone(), &cut).child(full(text.clone())));
    let chip = tip_keys(chip, text, cut);
    if on {
        filled_stop(chip, c.primary, c.on_primary)
    } else {
        tab_stop(chip, c)
    }
}

// For a control with a border: Tab reaches it, and Enter and Space press it also in a page that binds them. In
// `keys::stop` the control takes the focus of a row instead.
pub(crate) fn tab_stop(control: Stateful<Div>, c: &Colors) -> Stateful<Div> {
    let focus = c.focus;
    placed(control, None)
        .tab_index(0)
        .key_context(keys::CONTROL)
        .focus_visible(move |d| d.border_color(focus))
}

// The same for a control filled with `fill`, whose text is in `ink`.
fn filled_stop(control: Stateful<Div>, fill: Hsla, ink: Hsla) -> Stateful<Div> {
    placed(control, None)
        .tab_index(0)
        .key_context(keys::CONTROL)
        .focus_visible(ring_inside(fill, ink))
}

// For a button that is off: Tab passes it. GPUI keeps the focus of an element by its id, so one with the id of the button
// it stands in for has that focus, and Tab goes on from there.
fn off_stop(control: Stateful<Div>, c: &Colors) -> Stateful<Div> {
    tab_stop(control, c)
        .tab_stop(false)
        // A click leaves the focus where it is.
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        // Else Enter and Space would click, where the caller adds `on_click` to either button.
        .capture_key_down(|e, window, _| {
            if matches!(e.keystroke.key.as_str(), "enter" | "space") {
                window.prevent_default();
            }
        })
}

// The ring of a filled part with a border: a line in `ink` just inside its edge, because the colour of the focus hardly
// shows on a fill in the accent. A shadow takes no room, so the part keeps its size.
pub(crate) fn ring_inside(fill: Hsla, ink: Hsla) -> impl Fn(StyleRefinement) -> StyleRefinement {
    move |d| {
        let line = BoxShadow::new(px(0.), px(0.), ink)
            .spread_radius(tokens::LINE * 2.)
            .inset();
        // The border covers the outer half of it.
        d.border_color(fill).shadow(vec![line])
    }
}

/// The page's one primary action: a filled capsule. Without an icon, pass "" as `icon_name`. A label longer than its row is
/// cut. Tab reaches it, and Enter or Space presses it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::primary("add", "New note", "add", c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn primary(id: impl Into<ElementId>, label: impl Into<SharedString>, icon_name: &str, c: &Colors) -> Stateful<Div> {
    let button = primary_still(id, label, icon_name, 1., c)
        .cursor_pointer()
        .hover(|d| d.opacity(0.9))
        .active(pressed_filled(c.primary, c.on_primary, c));
    filled_stop(button, c.primary, c.on_primary)
}

/// The primary button while it cannot be used. Tab passes it. With the id of the button it stands in for, it keeps the
/// focus.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::primary_off("add", "New note", "add", c)
/// # }
/// ```
pub fn primary_off(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    c: &Colors,
) -> Stateful<Div> {
    off_stop(primary_still(id, label, icon_name, 0.4, c), c)
}

fn primary_still(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    shown: f32,
    c: &Colors,
) -> Stateful<Div> {
    let label = label.into();
    let ink = c.on_primary.opacity(shown);
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_6)
        .h(px(28.))
        // The border is for the ring of the focus.
        .px(tokens::SPACE_12 - tokens::LINE)
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_CONTROL)
        .bg(c.primary.opacity(shown))
        .text_color(ink)
        .text_size(tokens::TEXT_SMALL)
        .font_weight(FontWeight::MEDIUM)
        .max_w_full()
        .when(!icon_name.is_empty(), |d| d.child(icon(icon_name, tokens::ICON, ink)))
        .child(div().min_w_0().truncate().child(label))
}

/// A quiet text action with an icon, for page and section headers. Without one, pass "" as `icon_name`. A label longer than
/// its row, such as a name in a Back button, is cut. Tab reaches it, and Enter or Space presses it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::action("back", "Notes", "arrow-left", c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn action(id: impl Into<ElementId>, label: impl Into<SharedString>, icon_name: &str, c: &Colors) -> Stateful<Div> {
    let label = label.into();
    let button = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(tokens::SPACE_4)
        .h(px(28.))
        // The border is for the ring of the focus.
        .px(tokens::SPACE_8 - tokens::LINE)
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_CONTROL)
        .cursor_pointer()
        .text_size(tokens::TEXT_SMALL)
        .max_w_full()
        .text_color(c.fg)
        .hover(|d| d.bg(c.list_hover))
        .active(pressed(c.list_hover, c))
        .when(!icon_name.is_empty(), |d| {
            d.child(icon(icon_name, tokens::ICON, c.fg_muted))
        })
        .child(div().min_w_0().truncate().child(label));
    tab_stop(button, c)
}

/// An icon button. `label` is what a screen reader says; show it with `tip` too. Tab reaches it, and Enter or Space
/// presses it.
///
/// ```
/// # use gpui_kit::*;
/// use tilework_gpui::prelude::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::icon_button("edit", "Edit", "edit", c).tip("Edit").on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn icon_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    c: &Colors,
) -> Stateful<Div> {
    // See-through, so that it shows on a hovered row too.
    let fill = c.fg_muted.opacity(tokens::TINT * 2.);
    let button = icon_still(id, icon_name, c.fg_muted)
        .role(Role::Button)
        .aria_label(label)
        .cursor_pointer()
        .hover(|d| d.bg(fill))
        .active(pressed(fill, c));
    tab_stop(button, c)
}

/// The icon button while it cannot be used. Tab passes it, also with a `tip`; an [`IconButton`](crate::IconButton) can say
/// its reason to the keys. With the id of the button it stands in for, it keeps the focus.
///
/// ```
/// # use gpui_kit::*;
/// use tilework_gpui::prelude::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::icon_button_off("edit", "Edit", "edit", c).tip("You can only read this")
/// # }
/// ```
pub fn icon_button_off(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    c: &Colors,
) -> Stateful<Div> {
    let button = icon_still(id, icon_name, c.fg_muted.opacity(0.35))
        .role(Role::Button)
        .aria_label(label);
    off_stop(button, c)
}

pub(super) fn icon_still(id: impl Into<ElementId>, icon_name: &str, color: Hsla) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        // The border is for the ring of the focus.
        .border_1()
        .border_color(transparent_black())
        .rounded(tokens::R_CONTROL)
        .child(icon(icon_name, px(15.), color))
}

/// An icon button that shows only while its row is hovered or the button has the focus from the keyboard.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::row("oslo", c)
///     .child("Oslo")
///     .child(kit::hover_button("archive", "Archive", "archive", c).on_click(|_, _, _| println!("pressed")))
/// # }
/// ```
pub fn hover_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: &str,
    c: &Colors,
) -> Stateful<Div> {
    let focus = c.focus;
    icon_button(id, label, icon_name, c)
        .opacity(0.)
        .group_hover(ROW_GROUP, |s| s.opacity(1.))
        .focus_visible(move |s| s.opacity(1.).border_color(focus))
}

/// An on/off switch drawn in the accent. `label` is what a screen reader says; the caller handles the click. Tab reaches
/// it, and Enter or Space presses it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(on: bool, c: &Colors) -> impl IntoElement {
/// kit::toggle("sync", "Sync", on, c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn toggle(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, c: &Colors) -> Stateful<Div> {
    let switch = toggle_mark(on, c)
        .id(id)
        .role(Role::Switch)
        .aria_label(label)
        .aria_toggled(on.into())
        .cursor_pointer()
        // The border is for the ring of the focus.
        .p(tokens::SPACE_2 - tokens::LINE)
        .border_1()
        .border_color(transparent_black());
    if on {
        filled_stop(switch, c.primary, c.knob)
    } else {
        tab_stop(switch, c)
    }
}

pub(crate) fn toggle_mark(on: bool, c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .w(px(32.))
        .h(tokens::MARK)
        .p(px(2.))
        .rounded_full()
        .bg(if on { c.primary } else { c.border_card })
        .when(on, |d| d.justify_end())
        .child(
            div()
                .size(px(14.))
                .rounded_full()
                .bg(if on { c.knob } else { c.control })
                .shadow_sm(),
        )
}

/// A segmented control: a recessed track holding [`seg_item`](crate::kit::seg_item)s. A screen reader finds a group and the
/// place of each part. For a group with a name take [`Choices::segments`](crate::Choices::segments).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::segmented([
///     kit::seg_item("day", "Day", true, c),
///     kit::seg_item("week", "Week", false, c),
/// ], c)
/// # }
/// ```
#[track_caller]
pub fn segmented(items: impl IntoIterator<Item = Stateful<Div>>, c: &Colors) -> Div {
    let items: Vec<_> = items.into_iter().collect();
    let n = items.len();
    let mut ids = vec![];
    let items = items.into_iter().enumerate().map(|(i, mut item)| {
        ids.extend(item.interactivity().element_id.clone());
        item.aria_position_in_set(i + 1).aria_size_of_set(n)
    });
    let parts = parts_row().children(items);
    track(listed(parts, n, ids, Location::caller()).role(Role::RadioGroup), c)
}

pub(crate) fn parts_row() -> Div {
    div()
        .flex()
        .flex_wrap()
        .flex_grow_1()
        .min_w_0()
        .items_center()
        .gap(px(2.))
}

// Its look, around the `parts_row` of a control that is a group itself.
pub(crate) fn track(parts: impl IntoElement, c: &Colors) -> Div {
    div()
        .flex()
        .flex_none()
        // Parts that don't fit side by side go on another line.
        .max_w_full()
        .items_center()
        .p(px(2.))
        .rounded(px(9.))
        .bg(c.card)
        .border_1()
        .border_color(c.border)
        .child(parts)
}

/// One choice of a [`segmented`](crate::kit::segmented) control; the caller handles the click. A label longer than the
/// control is cut. Tab reaches it, and Enter or Space picks it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::seg_item("day", "Day", true, c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn seg_item(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, c: &Colors) -> Stateful<Div> {
    let strong = c.fg_strong;
    let part = segment(id, label, on, c).when(!on, |d| d.hover(move |d| d.text_color(strong)));
    tab_stop(part, c)
}

// Its look, for a control that moves through its parts with the arrows.
pub(crate) fn segment(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, c: &Colors) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id)
        .role(Role::RadioButton)
        .aria_toggled(on.into())
        .aria_label(label.clone())
        .flex()
        .max_w_full()
        .items_center()
        .h(px(24.))
        .px(tokens::SPACE_12)
        .rounded(px(7.))
        .text_size(tokens::TEXT_SMALL)
        .cursor_pointer()
        .border_1()
        .border_color(transparent_black())
        .when(on, |d| {
            d.bg(c.segment_on)
                .border_color(c.border_card)
                .shadow_xs()
                .text_color(c.fg_strong)
                .font_weight(FontWeight::MEDIUM)
        })
        .when(!on, |d| d.text_color(c.fg_muted))
        .child(div().min_w_0().truncate().child(label))
}

/// A quiet bordered capsule for secondary actions in rows. A label longer than its row is cut. Tab reaches it, and Enter
/// or Space presses it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// kit::button("share", "Share", c).on_click(|_, _, _| println!("pressed"))
/// # }
/// ```
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, c: &Colors) -> Stateful<Div> {
    tab_stop(capsule(id, label, c), c)
}

// Its look, for a dialog that moves the focus and answers Enter itself.
pub(crate) fn capsule(id: impl Into<ElementId>, label: impl Into<SharedString>, c: &Colors) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex()
        .flex_none()
        .items_center()
        .h(px(28.))
        .px(tokens::SPACE_12)
        .rounded(tokens::R_CONTROL)
        .border_1()
        .border_color(c.border_strong)
        .bg(c.field)
        .text_size(tokens::TEXT_SMALL)
        .text_color(c.fg_strong)
        .whitespace_nowrap()
        .max_w_full()
        .cursor_pointer()
        .hover(|d| d.bg(c.list_hover))
        .active(pressed(c.list_hover, c))
        .child(div().min_w_0().truncate().child(label))
}

/// An entry for a gpui-kit menu, with its key at the right as you write it. The menu's rows are spaced 28px apart.
/// [`menu::Entry`](crate::menu::Entry) writes the keys as the system does.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::menu::PopupMenu;
/// # fn example(menu: PopupMenu) -> PopupMenu {
/// menu.item(kit::menu_item("Rename", "F2", false)).item(kit::menu_item("Delete", "⌫", true))
/// # }
/// ```
pub fn menu_item(label: &'static str, key: &'static str, danger: bool) -> PopupMenuItem {
    PopupMenuItem::element(move |_, cx| {
        let err = Theme::of(cx).c.err;
        menu_row(label, key, cx).when(danger, |d| d.text_color(err))
    })
    .accessibility_label(label)
}

/// The content of a [`menu_item`](crate::kit::menu_item), for an item that adds something of its own.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # use gpui_kit::component::menu::PopupMenuItem;
/// # fn example() -> PopupMenuItem {
/// PopupMenuItem::element(|_, cx| kit::menu_row("Rename", "F2", cx).child("New"))
/// # }
/// ```
pub fn menu_row(label: &'static str, key: &'static str, cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_between()
        .gap(tokens::SPACE_24)
        .child(label)
        .child(div().text_size(tokens::TEXT_META).text_color(c.fg_muted).child(key))
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use super::*;
    use crate::{dark, kit};

    // What a screen reader gets: the name, and whether it is on.
    fn told(el: Stateful<Div>) -> (Option<Role>, Option<String>, Option<Toggled>) {
        let role = el.a11y_role();
        let mut node = accesskit::Node::new(Role::Unknown);
        el.write_a11y_info(&mut node);
        (role, node.label().map(str::to_owned), node.toggled())
    }

    #[test]
    fn controls_tell_their_name_role_and_state() {
        let c = dark();
        let named = |role, on: Option<bool>| (Some(role), Some("Wrap".to_owned()), on.map(Toggled::from));
        for el in [
            icon_button("a", "Wrap", "add", &c),
            icon_button_off("a", "Wrap", "add", &c),
            hover_button("a", "Wrap", "add", &c),
            button("a", "Wrap", &c),
            action("a", "Wrap", "add", &c),
            primary("a", "Wrap", "add", &c),
            primary_off("a", "Wrap", "add", &c),
            kit::more_row("a", "Wrap", &c),
        ] {
            assert_eq!(told(el), named(Role::Button, None));
        }
        assert_eq!(told(kit::more_link("a", "Wrap", &c)), named(Role::Link, None));
        for on in [true, false] {
            assert_eq!(told(toggle("a", "Wrap", on, &c)), named(Role::Switch, Some(on)));
            assert_eq!(told(chip("a", "Wrap", on, &c)), named(Role::Button, Some(on)));
            assert_eq!(told(seg_item("a", "Wrap", on, &c)), named(Role::RadioButton, Some(on)));
        }
        assert_eq!(told(kit::row("a", &c)).0, Some(Role::ListItem));
    }
}
