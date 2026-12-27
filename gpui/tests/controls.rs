// What a press and a key do in the controls, and where the focus goes.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::TestSupportExt;
use gpui_kit::component::ElementExt;
use gpui_kit::component::IndexPath;
use gpui_kit::component::calendar::Date;
use gpui_kit::component::combobox::{ComboboxEvent, ComboboxState};
use gpui_kit::component::date_picker::{DatePickerEvent, DatePickerState};
use gpui_kit::component::input::{InputState, OtpState, TextareaState};
use gpui_kit::component::select::{SearchableVec, SelectEvent, SelectItem, SelectState};
use gpui_kit::component::slider::{SliderEvent, SliderState, SliderValue};
use gpui_kit::component::time_field::{TimeFieldState, TimePrecision};
use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::prelude::*;
use gpui_kit::test::{TestEventExt, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, DispatchPhase, Entity, ExternalPaths, FileDropEvent, FocusHandle,
    Focusable, IntoElement, KeyBinding, KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseUpEvent,
    Pixels, Render, Role, ScrollDelta, ScrollEvent, ScrollHandle, SharedString, TestAppContext, TouchPhase,
    VisualTestContext, Window, actions, canvas, div, point, px, size,
};
use jiff::civil::{Weekday, date};
use tilework_gpui::chart::{self, Series};
use tilework_gpui::kit::Tip;
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::swipe::Swipe;
use tilework_gpui::table::{self, Column, Row, Sort};
use tilework_gpui::{
    Accordion, Banner, Breadcrumbs, Button, Checkbox, Choice, Choices, Command, CommandPalette, Divider, DocTab,
    DocTabs, Field, FilePicker, Hooks, IconButton, Link, Modal, Moment, Pagination, Rest, SearchMenu, Selection,
    SideItem, Sidebar, Switch, Tag, Timeline, Toast, Toasts, Tone, code_block, dark, facts, in_view, kbd, keys, kit,
    nav, popover, select_state, split, stat, status_bar, status_item, tokens, toolbar, window_bar,
};

type Draw = fn(&Page, &Entity<Page>) -> AnyElement;

struct Page {
    focus: FocusHandle,
    field: FocusHandle,
    said: Vec<String>,
    picked: Option<String>,
    open: bool,
    draw: Draw,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.focus))
            .child((self.draw)(self, &cx.entity()))
    }
}

fn say(page: &Entity<Page>, word: impl Into<String>, cx: &mut App) {
    page.update(cx, |p, cx| {
        p.said.push(word.into());
        cx.notify();
    });
}

fn shown(draw: Draw, cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|cx| Page {
                focus,
                field: cx.focus_handle(),
                said: vec![],
                picked: None,
                open: false,
                draw,
            })
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (page, cx)
}

fn press(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_keystrokes(key);
    // Enter and Space click when they are let go.
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
    cx.run_until_parked();
}

fn said(page: &Entity<Page>, cx: &VisualTestContext) -> Vec<String> {
    page.read_with(cx, |p, _| p.said.clone())
}

#[gpui_kit::test]
fn tab_passes_what_is_disabled_and_stops_at_what_loads(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let on = |word: &'static str| {
                let page = page.clone();
                move |_: &_, _: &mut _, cx: &mut App| say(&page, word, cx)
            };
            let half = page.clone();
            div()
                .child(Button::new("off", "Off").disabled(true).on_click(on("off")))
                .child(Button::new("busy", "Busy").loading(true).on_click(on("busy")))
                .child(Button::new("save", "Save").on_click(on("save")))
                .child(Checkbox::new("some", "Some", None).on_change(move |to, _, cx| say(&half, to.to_string(), cx)))
                .into_any_element()
        },
        cx,
    );
    // Enter and Space do nothing on the one that loads.
    for key in ["tab", "enter", "space", "tab", "enter", "space", "tab", "space"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["save", "save", "true"]);
}

#[gpui_kit::test]
fn tab_goes_on_from_a_button_that_loads(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let buttons = ["Back", "Save", "Next"].map(|name| {
                let page = page.clone();
                Button::new(name, name)
                    .loading(name == "Save" && state.open)
                    .on_click(move |_, _, cx| say(&page, name, cx))
            });
            div().children(buttons).into_any_element()
        },
        cx,
    );
    press("tab", cx);
    press("tab", cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    for key in ["enter", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Next"]);
}

#[gpui_kit::test]
fn tab_reaches_chips(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let chips = [("Direct", true), ("Refundable", false)].map(|(name, on)| {
                let page = page.clone();
                kit::chip(name, name, on, &dark()).on_click(move |_, _, cx| say(&page, name, cx))
            });
            div().children(chips).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "space", "tab", "enter", "space"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Direct", "Direct", "Refundable", "Refundable"]);
}

// Each button of `kit`, with the ones that are off between them.
fn kit_buttons(_: &Page, page: &Entity<Page>) -> AnyElement {
    let c = dark();
    let press = |name: &'static str| {
        let page = page.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, name, cx)
    };
    div()
        .child(kit::primary("primary", "New", "add", &c).on_click(press("primary")))
        .child(kit::primary_off("primary-off", "New", "add", &c).on_click(press("primary off")))
        .child(kit::action("action", "Reset", "discard", &c).on_click(press("action")))
        .child(kit::button("button", "Share", &c).on_click(press("button")))
        .child(kit::icon_button("icon", "Edit", "edit", &c).on_click(press("icon")))
        .child(kit::icon_button_off("icon-off", "Edit", "edit", &c).on_click(press("icon off")))
        .child(kit::hover_button("hover", "Archive", "archive", &c).on_click(press("hover")))
        .child(kit::toggle("toggle", "Sync", true, &c).on_click(press("toggle")))
        .child(kit::show_all("all", 40, &c).on_click(press("all")))
        .child(kit::more_link("link", "To the archive", &c).on_click(press("link")))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_reaches_the_buttons_of_kit_and_passes_those_that_are_off(cx: &mut TestAppContext) {
    let (page, cx) = shown(kit_buttons, cx);
    let names = ["primary", "action", "button", "icon", "hover", "toggle", "all", "link"];
    for name in names {
        press("tab", cx);
        press("enter", cx);
        press("space", cx);
        let pressed = page.update(cx, |p, _| std::mem::take(&mut p.said));
        assert_eq!(pressed, [name, name]);
    }
    // Round again to the first.
    press("tab", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["primary"]);
}

#[gpui_kit::test]
fn tab_passes_a_button_of_a_note_that_is_off(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let (off, close) = (page.clone(), page.clone());
            let off = kit::icon_button_off("off", "Undo", "discard", &c).on_click(move |_, _, cx| say(&off, "off", cx));
            let close =
                kit::icon_button("close", "Close", "close", &c).on_click(move |_, _, cx| say(&close, "close", cx));
            kit::note("Trip archived", c.fg, vec![off, close], &c).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["close"]);
}

#[gpui_kit::test]
fn tab_reaches_both_buttons_of_a_changed_field(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let [mine, other] = ["mine", "other"].map(|word| {
                let page = page.clone();
                kit::button(word, word, &c).on_click(move |_, _, cx| say(&page, word, cx))
            });
            kit::changed("Milk and bread", mine, other, &c).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "space", "tab", "enter", "space"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["mine", "mine", "other", "other"]);
}

// What a screen reader adds to the names of these parts.
fn described(role: &str, names: [&str; 2], cx: &mut VisualTestContext) -> [Option<String>; 2] {
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    names.map(|name| {
        let told = |node: &&serde_json::Value| node["aria"]["label"] == name && node["aria"]["role"] == role;
        let part = nodes.values().find(told).unwrap_or_else(|| panic!("no {name}: {tree}"));
        part["aria"]["description"].as_str().map(str::to_owned)
    })
}

// The order of each heading that sorts.
fn orders(cx: &mut VisualTestContext) -> [Option<String>; 2] {
    described("Button", ["Trip", "Price"], cx)
}

#[gpui_kit::test]
fn tab_reaches_the_headings_that_sort_and_they_tell_their_order(cx: &mut TestAppContext) {
    const COLUMNS: &[Column] = &[
        Column::first("Trip", "name"),
        Column::new("State", "", px(80.)),
        Column::new("Price", "price", px(80.)),
    ];
    let (page, cx) = shown(
        |state, page| {
            let sort = match state.said.last().map(String::as_str) {
                Some("name up") => Sort::up("name"),
                Some("name down") => Sort::down("name"),
                Some("price up") => Sort::up("price"),
                _ => Sort::down("price"),
            };
            let page = page.clone();
            let pick = move |to: &Sort, _: &mut Window, cx: &mut App| {
                say(&page, format!("{} {}", to.by, if to.up { "up" } else { "down" }), cx);
            };
            let row = |i: usize, _: &mut Window, _: &mut App| Row {
                frame: kit::row(i, &dark()),
                cells: vec![],
            };
            table::table("trips", COLUMNS, sort, pick, 1, row).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let (up, down) = (
        Some("sorted ascending".to_owned()),
        Some("sorted descending".to_owned()),
    );
    assert_eq!(orders(cx), [None, down.clone()]);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(orders(cx), [up.clone(), None]);
    press("space", cx);
    assert_eq!(orders(cx), [down, None]);
    // Past State, which does not sort.
    for key in ["tab", "enter", "space"] {
        press(key, cx);
    }
    assert_eq!(orders(cx), [None, up]);
    assert_eq!(said(&page, cx), ["name up", "name down", "price down", "price up"]);
}

#[gpui_kit::test]
fn the_arrows_choose_in_a_group(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let at = state.said.last().map_or(0, |s| s.parse().unwrap());
            let page = page.clone();
            let items = [
                Choice::new("Day"),
                Choice::new("Week").disabled(true),
                Choice::new("Month"),
            ];
            Choices::segments("range", "Range", items, at)
                .on_pick(move |to, _, cx| say(&page, to.to_string(), cx))
                .into_any_element()
        },
        cx,
    );
    for key in ["tab", "right", "right", "left"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["2", "0"]);
}

// The role and the name of the part that a screen reader takes for the focus while that stays on its group.
fn active(cx: &mut VisualTestContext) -> Option<(String, String)> {
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let node = &tree["nodes"][tree["active_descendant_focus"].as_str()?]["aria"];
    let text = |key: &str| node[key].as_str().unwrap().to_owned();
    Some((text("role"), text("label")))
}

fn groups(state: &Page, page: &Entity<Page>) -> AnyElement {
    let rooms = || {
        [
            Choice::new("Single").help("One bed"),
            Choice::new("Family").help("Sold out").disabled(true),
            Choice::new("Double"),
        ]
    };
    let at = |group: &str| {
        let last = state.said.iter().rev().find_map(|s| s.strip_prefix(group));
        last.map_or(0, |at| at.parse().unwrap())
    };
    let pick = |group: &'static str| {
        let page = page.clone();
        move |to: &usize, _: &mut Window, cx: &mut App| say(&page, format!("{group}{to}"), cx)
    };
    let days = || [Choice::new("Day"), Choice::new("Week").disabled(true), "Month".into()];
    let parts = [Choice::new("Plan"), Choice::new("Costs").disabled(true), "Notes".into()];
    let trips = ["Oslo", "Bergen"].map(DocTab::new);
    // The box around them can have the focus too.
    div()
        .id("box")
        .role(Role::Group)
        .aria_label("Box")
        .track_focus(&state.field)
        .child(Choices::radio("room", "Room", rooms(), at("room")).on_pick(pick("room")))
        .child(Choices::segments("range", "Range", days(), at("range")).on_pick(pick("range")))
        .child(Choices::tabs("parts", "Parts", parts, at("parts")).on_pick(pick("parts")))
        .child(DocTabs::new("open", "Open trips", trips, at("open")).on_pick(pick("open")))
        .into_any_element()
}

#[gpui_kit::test]
fn a_screen_reader_follows_the_arrows_in_a_group(cx: &mut TestAppContext) {
    let (page, cx) = shown(groups, cx);
    cx.simulate_accessibility_activation();
    assert_eq!(active(cx), None);
    for (group, role, before, after) in [
        (("RadioGroup", "Room"), "RadioButton", "Single", "Double"),
        (("RadioGroup", "Range"), "RadioButton", "Day", "Month"),
        (("TabList", "Parts"), "Tab", "Plan", "Notes"),
        (("TabList", "Open trips"), "Tab", "Oslo", "Bergen"),
    ] {
        press("tab", cx);
        for (key, name) in [(None, before), (Some("right"), after)] {
            if let Some(key) = key {
                press(key, cx);
            }
            assert_eq!(active(cx), Some((role.into(), name.into())));
            assert_eq!(focus_of(cx), (group.0.into(), group.1.into()));
        }
    }
    // No part is active while the focus is on what is around the groups.
    page.update_in(cx, |p, window, cx| p.field.focus(window, cx));
    cx.run_until_parked();
    assert_eq!(focus_of(cx), ("Group".into(), "Box".into()));
    assert_eq!(active(cx), None);
}

#[gpui_kit::test]
fn a_screen_reader_is_told_the_help_of_a_choice_once(cx: &mut TestAppContext) {
    let (_, cx) = shown(groups, cx);
    cx.simulate_accessibility_activation();
    press("tab", cx);
    for _ in 0..2 {
        let help = described("RadioButton", ["Single", "Family"], cx);
        assert_eq!(help, [Some("One bed".to_owned()), Some("Sold out".to_owned())]);
        assert_eq!(described("RadioButton", ["Double", "Month"], cx), [None, None]);
        for word in ["Single", "Family", "Sold out", "Week", "Costs", "Oslo"] {
            let tells = |n: &serde_json::Value| {
                let part = n["aria"].as_object().unwrap();
                part.values().filter(|v| v.as_str() == Some(word)).count()
            };
            assert_eq!(nodes(cx).iter().map(tells).sum::<usize>(), 1, "{word}");
        }
        press("down", cx);
    }
}

#[gpui_kit::test]
fn delete_closes_the_document_that_shows(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let (picked, closed) = (page.clone(), page.clone());
            let tabs = ["Oslo", "Bergen", "Rome"].map(DocTab::new);
            DocTabs::new("open", "Open trips", tabs, 1)
                .on_pick(move |at, _, cx| say(&picked, format!("show {at}"), cx))
                .on_close(move |at, _, cx| say(&closed, format!("close {at}"), cx))
                .into_any_element()
        },
        cx,
    );
    press("delete", cx);
    assert!(said(&page, cx).is_empty());
    for key in ["tab", "delete", "backspace", "cmd-backspace", "right"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["close 1", "close 1", "show 2"]);
}

#[gpui_kit::test]
fn a_screen_reader_is_told_of_changes_that_are_not_saved(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let tabs = [DocTab::new("Oslo"), DocTab::new("Bergen").unsaved(true)];
            DocTabs::new("open", "Open trips", tabs, 0).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let told = described("Tab", ["Oslo", "Bergen"], cx);
    assert_eq!(told, [None, Some("not saved".to_owned())]);
}

#[gpui_kit::test]
fn documents_without_a_close_button_ignore_delete(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let page = page.clone();
            DocTabs::new("open", "Open trips", ["Oslo", "Rome"].map(DocTab::new), 0)
                .on_pick(move |at, _, cx| say(&page, at.to_string(), cx))
                .into_any_element()
        },
        cx,
    );
    for key in ["tab", "delete", "right"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["1"]);
}

#[gpui_kit::test]
fn a_dialog_keeps_tab_and_gives_the_focus_back(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let (behind, close, save) = (page.clone(), page.clone(), page.clone());
            div()
                .child(Button::new("behind", "Behind").on_click(move |_, _, cx| say(&behind, "behind", cx)))
                .when(state.open, |d| {
                    d.child(
                        Modal::new("trip", "New trip", move |_, _, cx| {
                            close.update(cx, |p, cx| {
                                p.open = false;
                                cx.notify();
                            });
                        })
                        .button(Button::new("save", "Save").on_click(move |_, _, cx| say(&save, "save", cx))),
                    )
                })
                .into_any_element()
        },
        cx,
    );
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    // Close, Save, Close, Save: never the button behind it.
    for key in ["tab", "tab", "enter", "tab", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["save", "save"]);
    press("escape", cx);
    cx.run_until_parked();
    page.read_with(cx, |p, _| assert!(!p.open));
    let focus = page.read_with(cx, |p, _| p.focus.clone());
    assert!(cx.update(|window, _| focus.is_focused(window)));
}

#[gpui_kit::test]
fn a_note_is_read_out(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let c = dark();
            let note = state.open.then(|| kit::note("Trip archived", c.fg, vec![], &c));
            kit::noted(div(), note).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let said = ("Status".to_owned(), "Trip archived".to_owned());
    assert!(!named(cx).contains(&said));
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert!(named(cx).contains(&said), "{:?}", named(cx));
}

#[gpui_kit::test]
fn tab_reaches_the_buttons_of_a_note(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let (undo, close) = (page.clone(), page.clone());
            let undo = kit::action("undo", "Undo", "discard", &c).on_click(move |_, _, cx| say(&undo, "undo", cx));
            let close =
                kit::icon_button("close", "Close", "close", &c).on_click(move |_, _, cx| say(&close, "close", cx));
            kit::note("Trip archived", c.fg, vec![undo, close], &c).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "tab", "space"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["undo", "close"]);
}

#[gpui_kit::test]
fn a_toast_goes_by_itself_and_an_error_stays(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let (toasts, cx) = cx.add_window_view(|_, _| Toasts::default());
    toasts.update(cx, |t, cx| {
        t.push(Toast::new("Copied"), cx);
        t.push(Toast::new("Not saved").tone(Tone::Err), cx);
    });
    cx.run_until_parked();
    assert!(toasts.read_with(cx, |t, _| format!("{t:?}")).contains("Copied"));
    cx.executor().advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    let left = toasts.read_with(cx, |t, _| format!("{t:?}"));
    assert!(!left.contains("Copied") && left.contains("Not saved"), "{left}");
}

fn toasts(cx: &mut TestAppContext) -> (Entity<Toasts>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    cx.add_window_view(|_, _| Toasts::default())
}

fn held(toasts: &Entity<Toasts>, cx: &VisualTestContext) -> String {
    toasts.read_with(cx, |t, _| format!("{t:?}"))
}

#[gpui_kit::test]
fn an_error_outlives_newer_toasts(cx: &mut TestAppContext) {
    let (toasts, cx) = toasts(cx);
    let push = |toast: Toast, cx: &mut VisualTestContext| toasts.update(cx, |t, cx| t.push(toast, cx));
    push(Toast::new("Not saved").tone(Tone::Err), cx);
    for text in ["One", "Two", "Three"] {
        push(Toast::new(text), cx);
    }
    let left = held(&toasts, cx);
    assert!(
        left.contains("Not saved") && !left.contains("One") && left.contains("Three"),
        "{left}"
    );
    // Beside three that stay, news still shows.
    push(Toast::new("Update ready").stays(), cx);
    push(Toast::new("Not sent").tone(Tone::Err), cx);
    push(Toast::new("Copied"), cx);
    let left = held(&toasts, cx);
    for text in ["Not saved", "Update ready", "Not sent", "Copied"] {
        assert!(left.contains(text), "no {text}: {left}");
    }
    // A fourth that stays takes the place of the oldest.
    push(Toast::new("Not found").tone(Tone::Err), cx);
    push(Toast::new("Not moved").tone(Tone::Err), cx);
    let left = held(&toasts, cx);
    assert!(
        !left.contains("Copied") && !left.contains("Not saved") && left.contains("Not moved"),
        "{left}"
    );
}

#[gpui_kit::test]
fn a_toast_waits_while_the_focus_is_on_its_buttons(cx: &mut TestAppContext) {
    let (toasts, cx) = toasts(cx);
    cx.update(|window, _| window.activate_window());
    let deleted = Toast::new("Deleted").action("Undo", |_, _| ());
    toasts.update(cx, |t, cx| t.push(deleted, cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(11));
    cx.run_until_parked();
    assert!(held(&toasts, cx).contains("Deleted"));
    // From Undo to the cross.
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    assert!(held(&toasts, cx).contains("Deleted"));
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    pass(9, cx);
    assert!(held(&toasts, cx).contains("Deleted"), "the rest of its time");
    pass(2, cx);
    assert_eq!(held(&toasts, cx), "[]");
}

#[gpui_kit::test]
fn the_action_of_a_toast_can_push_another(cx: &mut TestAppContext) {
    let (toasts, cx) = toasts(cx);
    let again = toasts.downgrade();
    let deleted = Toast::new("Deleted").action("Undo", move |_, cx| {
        again.update(cx, |t, cx| t.push(Toast::new("Restored"), cx)).unwrap();
    });
    toasts.update(cx, |t, cx| t.push(deleted, cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    press("enter", cx);
    let left = toasts.read_with(cx, |t, _| format!("{t:?}"));
    assert!(!left.contains("Deleted") && left.contains("Restored"), "{left}");
}

#[gpui_kit::test]
fn a_toast_with_an_action_stands_for_ten_seconds(cx: &mut TestAppContext) {
    let (toasts, cx) = toasts(cx);
    toasts.update(cx, |t, cx| {
        t.push(Toast::new("Copied"), cx);
        t.push(Toast::new("Deleted").action("Undo", |_, _| ()), cx);
    });
    for (seconds, copied, deleted) in [(4, true, true), (2, false, true), (3, false, true), (2, false, false)] {
        cx.executor().advance_clock(Duration::from_secs(seconds));
        cx.run_until_parked();
        let left = held(&toasts, cx);
        assert_eq!(
            (left.contains("Copied"), left.contains("Deleted")),
            (copied, deleted),
            "{left}"
        );
    }
}

// A page with a place for the focus, which `hidden` takes away, a field and toasts.
struct News {
    page: FocusHandle,
    field: FocusHandle,
    hidden: bool,
    asks: bool,
    toasts: Entity<Toasts>,
}

impl Render for News {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let place = |id: &'static str, focus: &FocusHandle| div().id(id).track_focus(focus);
        let close = cx.listener(|news, _: &ClickEvent, _, cx| {
            news.asks = false;
            cx.notify();
        });
        div()
            .size_full()
            .children((!self.hidden).then(|| place("page", &self.page)))
            .child(place("field", &self.field))
            .children(self.asks.then(|| Modal::new("ask", "Why", close)))
            .child(self.toasts.clone())
    }
}

fn news(cx: &mut TestAppContext) -> (Entity<News>, &mut VisualTestContext) {
    cx.update(|cx| {
        // Twice, F8 would go there and back at once.
        if !cx.has_global::<tilework_gpui::Theme>() {
            gpui_kit::init(cx);
            tilework_gpui::init(cx);
        }
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            cx.new(|cx| News {
                page,
                field: cx.focus_handle(),
                hidden: false,
                asks: false,
                toasts: cx.new(|_| Toasts::default()),
            })
        })
    });
    let (handle, news) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (news, cx)
}

fn tell(news: &Entity<News>, toast: Toast, cx: &mut VisualTestContext) {
    let toasts = news.read_with(cx, |n, _| n.toasts.clone());
    toasts.update(cx, |t, cx| t.push(toast, cx));
    cx.run_until_parked();
}

fn has_focus(news: &Entity<News>, which: fn(&News) -> &FocusHandle, cx: &mut VisualTestContext) -> bool {
    let focus = news.read_with(cx, |n, _| which(n).clone());
    cx.update(|window, _| focus.is_focused(window))
}

#[gpui_kit::test]
fn the_focus_goes_back_after_the_buttons_of_a_toast(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    // Undo, and then the cross after it.
    for keys in [&["tab", "enter"][..], &["tab", "tab", "enter"]] {
        tell(&news, Toast::new("Deleted").action("Undo", |_, _| ()), cx);
        for key in keys {
            press(key, cx);
        }
        assert_eq!(held(&news.read_with(cx, |n, _| n.toasts.clone()), cx), "[]");
        assert!(has_focus(&news, |n| &n.page, cx), "{keys:?}");
    }
    // Also when the app takes it away.
    tell(&news, Toast::new("Deleted").action("Undo", |_, _| ()), cx);
    press("tab", cx);
    assert!(!has_focus(&news, |n| &n.page, cx));
    news.update(cx, |n, cx| n.toasts.update(cx, |t, cx| t.clear(cx)));
    cx.run_until_parked();
    assert!(has_focus(&news, |n| &n.page, cx));
}

#[gpui_kit::test]
fn an_action_of_a_toast_that_moves_the_focus_keeps_it_there(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let field = news.read_with(cx, |n, _| n.field.clone());
    let edit = Toast::new("Not saved").action("Edit", move |window, cx| field.focus(window, cx));
    tell(&news, edit, cx);
    press("tab", cx);
    press("enter", cx);
    assert!(has_focus(&news, |n| &n.field, cx));
}

#[gpui_kit::test]
fn a_dialog_from_a_toast_gives_the_focus_back_to_the_page(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let asks = news.downgrade();
    let why = Toast::new("Not saved").action("Why", move |_, cx| {
        asks.update(cx, |n, cx| {
            n.asks = true;
            cx.notify();
        })
        .unwrap();
    });
    tell(&news, why, cx);
    press("tab", cx);
    press("enter", cx);
    assert!(!has_focus(&news, |n| &n.page, cx), "the dialog has it");
    press("escape", cx);
    assert!(!news.read_with(cx, |n, _| n.asks));
    assert!(has_focus(&news, |n| &n.page, cx));
}

const LAYERS: [&str; 5] = ["modal", "question", "palette", "popover", "popover in modal"];

// A page with one of `LAYERS` open and toasts.
struct Covered {
    page: FocusHandle,
    kind: &'static str,
    open: bool,
    undone: usize,
    toasts: Entity<Toasts>,
}

impl Render for Covered {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let close = move |cx: &mut App| {
            view.update(cx, |v, cx| {
                v.open = false;
                cx.notify();
            });
        };
        let popover = |open: bool| {
            let close = close.clone();
            popover("over", Button::new("filters", "Filters"), |_, _| {
                div().child(Button::new("one", "One")).child(Button::new("two", "Two"))
            })
            .open(open)
            .on_open_change(move |open, _, cx| {
                if !open {
                    close(cx);
                }
            })
        };
        let modal = || {
            let close = close.clone();
            Modal::new("over", "New trip", move |_, _, cx| close(cx)).child(Button::new("one", "One"))
        };
        let (yes, no, leave) = (close.clone(), close.clone(), close.clone());
        let over = match self.kind {
            "popover" => Some(popover(self.open).into_any_element()),
            _ if !self.open => None,
            "modal" => Some(modal().into_any_element()),
            "question" => {
                let ask = kit::dialog(
                    "over",
                    "Leave?",
                    "Now.",
                    "Leave",
                    move |_, _, cx| yes(cx),
                    move |_, _, cx| no(cx),
                );
                Some(ask.into_any_element())
            }
            "palette" => {
                let palette = CommandPalette::new("over", move |_, cx| leave(cx));
                Some(palette.command(Command::new("New", "", |_, _| ())).into_any_element())
            }
            _ => Some(modal().child(popover(true)).into_any_element()),
        };
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.page))
            .child(Button::new("under", "Under"))
            .children(over)
            .child(self.toasts.clone())
    }
}

fn covered<'a>(kind: &'static str, cx: &'a mut TestAppContext) -> (Entity<Covered>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        if !cx.has_global::<tilework_gpui::Theme>() {
            gpui_kit::init(cx);
            tilework_gpui::init(cx);
        }
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            cx.new(|cx| Covered {
                page,
                kind,
                open: false,
                undone: 0,
                toasts: cx.new(|_| Toasts::default()),
            })
        })
    });
    let (handle, view) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (view, cx)
}

fn open_layer(view: &Entity<Covered>, cx: &mut VisualTestContext) {
    view.update(cx, |v, cx| {
        v.open = true;
        cx.notify();
    });
    cx.run_until_parked();
}

fn push_undo(view: &Entity<Covered>, cx: &mut VisualTestContext) {
    let undo = view.downgrade();
    let toast = Toast::new("Not saved, because the server did not answer. ".repeat(3))
        .tone(Tone::Err)
        .action("Undo", move |_, cx| undo.update(cx, |v, _| v.undone += 1).unwrap());
    let toasts = view.read_with(cx, |v, _| v.toasts.clone());
    toasts.update(cx, |t, cx| t.push(toast, cx));
    cx.run_until_parked();
}

fn focus_now(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

fn toasts_of(view: &Entity<Covered>, cx: &VisualTestContext) -> String {
    held(&view.read_with(cx, |v, _| v.toasts.clone()), cx)
}

// A place on the text, on the action and on the cross of the only toast, which is as wide as a toast gets.
fn parts_of_toast(cx: &mut VisualTestContext) -> [gpui_kit::Point<Pixels>; 3] {
    let room = cx.update(|window, _| window.viewport_size());
    let right = room.width / 2. + px(300.);
    [px(300.), px(60.), px(20.)].map(|from| point(right - from, room.height - px(40.)))
}

#[gpui_kit::test]
fn a_press_on_a_toast_leaves_what_is_open_under_it(cx: &mut TestAppContext) {
    for kind in LAYERS {
        for toast_first in [true, false] {
            for part in 0..3 {
                let at = format!("{kind}, toast first: {toast_first}, part {part}");
                let (view, cx) = covered(kind, cx);
                if toast_first {
                    push_undo(&view, cx);
                }
                open_layer(&view, cx);
                let inside = focus_now(cx);
                assert!(
                    inside.is_some() && inside != Some(view.read_with(cx, |v, _| v.page.clone())),
                    "{at}"
                );
                if !toast_first {
                    push_undo(&view, cx);
                }
                let place = parts_of_toast(cx)[part];
                cx.simulate_click(place, Default::default());
                cx.run_until_parked();
                assert!(view.read_with(cx, |v, _| v.open), "{at}: closed");
                assert_eq!(toasts_of(&view, cx) == "[]", part > 0, "{at}");
                assert_eq!(view.read_with(cx, |v, _| v.undone), usize::from(part == 1), "{at}");
                assert_eq!(focus_now(cx), inside, "{at}: the focus moved");
                // Beside both.
                cx.simulate_click(point(px(4.), px(400.)), Default::default());
                cx.run_until_parked();
                assert!(!view.read_with(cx, |v, _| v.open), "{at}: open");
            }
        }
    }
}

#[gpui_kit::test]
fn f8_goes_from_what_is_open_to_a_toast_and_back(cx: &mut TestAppContext) {
    for kind in LAYERS {
        let (view, cx) = covered(kind, cx);
        open_layer(&view, cx);
        let inside = focus_now(cx);
        press("f8", cx);
        assert_eq!(focus_now(cx), inside, "{kind}: no toast");
        push_undo(&view, cx);
        press("f8", cx);
        let undo = focus_now(cx);
        assert_ne!(undo, inside, "{kind}");
        // Tab goes round the toast, and never to the page.
        press("tab", cx);
        let cross = focus_now(cx);
        assert!(cross != undo && cross != inside, "{kind}");
        press("tab", cx);
        assert_eq!(focus_now(cx), undo, "{kind}");
        press("shift-tab", cx);
        assert_eq!(focus_now(cx), cross, "{kind}");
        press("f8", cx);
        assert_eq!(focus_now(cx), inside, "{kind}: back");
        press("f8", cx);
        press("enter", cx);
        assert_eq!(view.read_with(cx, |v, _| (v.undone, v.open)), (1, true), "{kind}");
        assert_eq!(toasts_of(&view, cx), "[]", "{kind}");
        assert_eq!(focus_now(cx), inside, "{kind}: after Undo");
    }
}

#[gpui_kit::test]
fn the_focus_goes_to_the_page_when_the_dialog_went_before_the_toast(cx: &mut TestAppContext) {
    for kind in LAYERS {
        let (view, cx) = covered(kind, cx);
        open_layer(&view, cx);
        push_undo(&view, cx);
        press("f8", cx);
        view.update(cx, |v, cx| {
            v.open = false;
            cx.notify();
        });
        cx.run_until_parked();
        press("enter", cx);
        assert_eq!(toasts_of(&view, cx), "[]", "{kind}");
        assert_eq!(focus_now(cx), Some(view.read_with(cx, |v, _| v.page.clone())), "{kind}");
    }
}

#[gpui_kit::test]
fn f8_goes_from_the_page_to_the_newest_toast_and_leaves_tab_as_it_is(cx: &mut TestAppContext) {
    let (view, cx) = covered("modal", cx);
    let page = focus_now(cx);
    push_undo(&view, cx);
    let toasts = view.read_with(cx, |v, _| v.toasts.clone());
    toasts.update(cx, |t, cx| t.push(Toast::new("Copied"), cx));
    cx.run_until_parked();
    press("f8", cx);
    press("enter", cx);
    let left = toasts_of(&view, cx);
    assert!(left.contains("Not saved") && !left.contains("Copied"), "{left}");
    assert_eq!(focus_now(cx), page);
    press("f8", cx);
    let undo = focus_now(cx);
    press("tab", cx);
    let cross = focus_now(cx);
    press("tab", cx);
    let after = focus_now(cx);
    assert!(![&page, &undo, &cross].contains(&&after), "{after:?}");
}

// The names of the places on the page that a screen reader can go to.
fn regions(cx: &mut VisualTestContext) -> Vec<String> {
    let all = named(cx).into_iter();
    all.filter_map(|(role, name)| (role == "Region").then_some(name))
        .collect()
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_place_of_the_toasts_and_its_key(cx: &mut TestAppContext) {
    for kind in ["page"].into_iter().chain(LAYERS) {
        let (view, cx) = covered(if kind == "page" { "modal" } else { kind }, cx);
        cx.simulate_accessibility_activation();
        if kind != "page" {
            open_layer(&view, cx);
        }
        assert_eq!(regions(cx), [""; 0], "{kind}: no toast");
        let toasts = view.read_with(cx, |v, _| v.toasts.clone());
        // A key press first, so that the hint shows too.
        press("f8", cx);
        for (n, text) in ["Copied", "Moved", "Sent"].into_iter().enumerate() {
            let toast = Toast::new(text).action("Undo", |_, _| ()).stays();
            toasts.update(cx, |t, cx| t.push(toast, cx));
            cx.run_until_parked();
            assert_eq!(regions(cx), ["Notifications (F8)"], "{kind}: {n}");
            assert!(cx.debug_bounds("toast-key").is_some(), "{kind}: {n}");
        }
        let all = nodes(cx);
        let told = |text: &str| {
            all.iter()
                .filter(|n| n.to_string().contains(&format!("\"{text}\"")))
                .count()
        };
        assert_eq!(["Copied", "Moved", "Sent", "F8"].map(told), [1, 1, 1, 0], "{kind}");
        toasts.update(cx, |t, cx| t.clear(cx));
        cx.run_until_parked();
        assert_eq!(regions(cx), [""; 0], "{kind}: cleared");
    }
}

#[gpui_kit::test]
fn the_newest_toast_shows_its_key_after_a_key_and_not_after_a_click(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let toast = || Toast::new("Deleted").action("Undo", |_, _| ());
    let beside = point(px(4.), px(4.));
    cx.simulate_click(beside, Default::default());
    tell(&news, toast(), cx);
    let plain = bounds_of("toast-0", cx);
    assert!(cx.debug_bounds("toast-key").is_none());
    // One that came after a click stays as it is.
    press("a", cx);
    assert!(cx.debug_bounds("toast-key").is_none());
    assert_eq!(bounds_of("toast-0", cx), plain);
    tell(&news, toast(), cx);
    let (card, hint) = (bounds_of("toast-1", cx), bounds_of("toast-key", cx));
    assert!(hint.is_contained_within(&card));
    assert_eq!(hint.center().y, card.center().y);
    assert_eq!(card.size.height, plain.size.height);
    assert_eq!(card.size.width, plain.size.width + hint.size.width + tokens::SPACE_8);
    // Its buttons don't move away from the pointer.
    cx.simulate_mouse_move(beside, None, Default::default());
    cx.run_until_parked();
    assert_eq!(bounds_of("toast-1", cx), card);
    // Only the newest has it.
    press("a", cx);
    tell(&news, toast(), cx);
    assert_eq!(bounds_of("toast-1", cx).size, plain.size);
    assert!(bounds_of("toast-key", cx).is_contained_within(&bounds_of("toast-2", cx)));
}

actions!(controls, [Rename]);

#[gpui_kit::test]
fn a_toast_leaves_its_key_out_when_the_app_has_it(cx: &mut TestAppContext) {
    let (view, cx) = covered("modal", cx);
    cx.simulate_accessibility_activation();
    cx.update(|_, cx| cx.bind_keys([KeyBinding::new("f8", Rename, None)]));
    press("a", cx);
    push_undo(&view, cx);
    assert_eq!(regions(cx), ["Notifications"]);
    assert!(cx.debug_bounds("toast-key").is_none());
}

#[gpui_kit::test]
fn a_toast_that_goes_by_itself_leaves_the_focus(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let field = news.read_with(cx, |n, _| n.field.clone());
    tell(&news, Toast::new("Deleted").action("Undo", |_, _| ()), cx);
    press("tab", cx);
    cx.update(|window, cx| field.focus(window, cx));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(11));
    cx.run_until_parked();
    assert_eq!(held(&news.read_with(cx, |n, _| n.toasts.clone()), cx), "[]");
    assert!(has_focus(&news, |n| &n.field, cx));
}

#[gpui_kit::test]
fn the_focus_goes_to_a_toast_that_is_left_when_its_place_is_gone(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let hides = news.downgrade();
    tell(&news, Toast::new("Not sent").tone(Tone::Err), cx);
    let hide = Toast::new("Not saved").action("Hide", move |_, cx| {
        hides
            .update(cx, |n, cx| {
                n.hidden = true;
                cx.notify();
            })
            .unwrap();
    });
    tell(&news, hide, cx);
    // Past the cross of the first.
    for key in ["tab", "tab", "enter"] {
        press(key, cx);
    }
    let toasts = news.read_with(cx, |n, _| n.toasts.clone());
    let left = held(&toasts, cx);
    assert!(left.contains("Not sent") && !left.contains("Not saved"), "{left}");
    press("enter", cx);
    assert_eq!(held(&toasts, cx), "[]");
}

#[gpui_kit::test]
fn the_focus_goes_back_after_the_cross_of_a_banner(cx: &mut TestAppContext) {
    for moves in [false, true] {
        let (page, cx) = shown(
            |state, page| {
                let page = page.clone();
                let banner = Banner::new("news", Tone::Info, "New version")
                    .button(Button::new("read", "Read"))
                    .on_close(move |_, window, cx| {
                        page.update(cx, |p, cx| {
                            if p.open {
                                p.field.focus(window, cx);
                            }
                            p.said.push("closed".into());
                            cx.notify();
                        });
                    });
                div()
                    .child(div().id("field").track_focus(&state.field))
                    .children(state.said.is_empty().then_some(banner))
                    .into_any_element()
            },
            cx,
        );
        page.update(cx, |p, _| p.open = moves);
        // Past its own button, which goes with it.
        for key in ["tab", "tab", "enter"] {
            press(key, cx);
        }
        assert_eq!(said(&page, cx), ["closed"]);
        let to = page.read_with(cx, |p, _| if moves { p.field.clone() } else { p.focus.clone() });
        assert!(cx.update(|window, _| to.is_focused(window)), "moves: {moves}");
    }
}

#[gpui_kit::test]
fn a_toast_goes_by_itself_after_hovered_ones_were_cleared(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    tell(&news, Toast::new("Copied"), cx);
    move_to(bounds_of("toast-0", cx).center(), cx);
    pass(6, cx);
    assert_eq!(shown_toasts(&news, cx), ["Copied"], "the pointer is on the toast");
    news.update(cx, |n, cx| n.toasts.update(cx, |t, cx| t.clear(cx)));
    cx.run_until_parked();
    move_to(AWAY, cx);
    tell(&news, Toast::new("Saved"), cx);
    pass(6, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
}

#[gpui_kit::test]
fn a_dialog_leaves_the_focus_in_a_field_the_app_chose(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let field = div().id("field").track_focus(&state.field);
            div()
                .when(state.open, |d| {
                    d.child(Modal::new("trip", "New trip", |_, _, _| {}).child(field))
                })
                .into_any_element()
        },
        cx,
    );
    let field = page.read_with(cx, |p, _| p.field.clone());
    cx.update(|window, cx| {
        page.update(cx, |p, cx| {
            p.open = true;
            cx.notify();
        });
        field.focus(window, cx);
    });
    cx.run_until_parked();
    assert!(cx.update(|window, _| field.is_focused(window)));
}

#[gpui_kit::test]
fn a_dialog_focuses_its_first_field_and_gives_the_focus_back(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let field = div().id("field").track_focus(&state.field);
            let dialog = || Modal::new("trip", "New trip", |_, _, _| {}).focus(&state.field);
            div()
                .children(state.open.then(|| dialog().child(field)))
                .into_any_element()
        },
        cx,
    );
    let (before, field) = page.read_with(cx, |p, _| (p.focus.clone(), p.field.clone()));
    for (open, focus) in [(true, field), (false, before)] {
        page.update(cx, |p, cx| {
            p.open = open;
            cx.notify();
        });
        cx.run_until_parked();
        assert!(cx.update(|window, _| focus.is_focused(window)), "open: {open}");
    }
}

#[gpui_kit::test]
fn the_page_before_one_past_the_end_is_the_last(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let page = page.clone();
            Pagination::new("pages", 50, 9)
                .on_pick(move |to, _, cx| say(&page, to.to_string(), cx))
                .into_any_element()
        },
        cx,
    );
    press("tab", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["8"]);
}

#[gpui_kit::test]
fn the_next_page_is_in_reach_in_a_narrow_pane(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let at = state.said.last().map_or(0, |s| s.parse().unwrap());
            let page = page.clone();
            Pagination::new("pages", at, 4000)
                .on_pick(move |to, _, cx| say(&page, to.to_string(), cx))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_resize(size(px(240.), px(200.)));
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    let next = bounds_of("Next page", cx);
    assert!(next.right() <= px(240.), "{next:?}");
    // The pointer rests while the numbers get longer.
    for _ in 0..5 {
        cx.simulate_click(next.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(bounds_of("Next page", cx), next);
    }
    assert_eq!(said(&page, cx), ["1", "2", "3", "4", "5"]);
    for at in ["98", "998", "3997"] {
        let focus = page.read_with(cx, |p, _| p.focus.clone());
        page.update(cx, |p, cx| {
            p.said = vec![at.into()];
            cx.notify();
        });
        cx.update(|window, cx| focus.focus(window, cx));
        cx.run_until_parked();
        for _ in 0..8 {
            press("tab", cx);
            if focused_name(cx) == "Next page" {
                break;
            }
        }
        press("enter", cx);
        press("space", cx);
        let to: usize = at.parse().unwrap();
        assert_eq!(said(&page, cx)[1..], [(to + 1).to_string(), (to + 2).to_string()]);
        assert_eq!(focused_name(cx), "Next page");
        assert_eq!(bounds_of("Next page", cx), next);
    }
}

// 10 pages, or as many as the second word says. The first word is the page.
fn ten_pages(state: &Page, page: &Entity<Page>) -> AnyElement {
    let word = |i: usize, or| state.said.get(i).map_or(or, |s| s.parse().unwrap());
    let (page, leave, field) = (page.clone(), state.open, state.field.clone());
    let row = Pagination::new("pages", word(0, 0), word(1, 10)).on_pick(move |to, window, cx| {
        page.update(cx, |p, cx| {
            p.said = vec![to.to_string()];
            cx.notify();
        });
        if leave {
            field.focus(window, cx);
        }
    });
    div()
        .child(row)
        .child(
            div()
                .id("field")
                .role(Role::Button)
                .aria_label("Field")
                .track_focus(&state.field)
                .size_4(),
        )
        .into_any_element()
}

fn to_page(words: &[usize], page: &Entity<Page>, cx: &mut VisualTestContext) {
    page.update(cx, |p, cx| {
        p.said = words.iter().map(ToString::to_string).collect();
        cx.notify();
    });
    cx.run_until_parked();
}

fn page_numbers(cx: &mut VisualTestContext) -> Vec<String> {
    let names = named(cx).into_iter().map(|(_, name)| name);
    names.filter(|name| name.starts_with("Page ")).collect()
}

fn tab_to(name: &str, page: &Entity<Page>, cx: &mut VisualTestContext) {
    let focus = page.read_with(cx, |p, _| p.focus.clone());
    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    for _ in 0..12 {
        press("tab", cx);
        if focused_name(cx) == name {
            return;
        }
    }
    panic!("Tab does not reach {name}");
}

fn wide(width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(200.)));
    cx.run_until_parked();
}

// The widths at which 7, 5 and 3 places fit, with how many of 10 pages have a number from the first and from the fifth.
const PLACES: [(f32, usize, usize); 3] = [(640., 6, 5), (240., 4, 3), (180., 3, 3)];

#[gpui_kit::test]
fn the_focus_stays_on_the_number_that_was_pressed(cx: &mut TestAppContext) {
    let (page, cx) = shown(ten_pages, cx);
    cx.simulate_accessibility_activation();
    for (width, first, fifth) in PLACES {
        wide(width, cx);
        for from in 0..10 {
            to_page(&[from], &page, cx);
            let numbers = page_numbers(cx);
            match from {
                0 => assert_eq!(numbers.len(), first, "{width}: {numbers:?}"),
                4 => assert_eq!(numbers.len(), fifth, "{width}: {numbers:?}"),
                _ => {}
            }
            for (name, key) in numbers.iter().flat_map(|name| [(name, "enter"), (name, "space")]) {
                to_page(&[from], &page, cx);
                tab_to(name, &page, cx);
                // The second one opens the same page.
                for _ in 0..2 {
                    press(key, cx);
                    let at: usize = said(&page, cx)[0].parse().unwrap();
                    assert_eq!(format!("Page {}", at + 1), *name, "{width}, from {from}, {key}");
                    assert_eq!(focused_name(cx), *name, "{width}, from {from}, {key}");
                }
            }
        }
    }
}

#[gpui_kit::test]
fn the_page_that_shows_gets_the_focus_of_a_number_that_goes(cx: &mut TestAppContext) {
    let (page, cx) = shown(ten_pages, cx);
    cx.simulate_accessibility_activation();
    // The pane gets narrower.
    wide(640., cx);
    to_page(&[4], &page, cx);
    tab_to("Page 10", &page, cx);
    wide(240., cx);
    assert_eq!(focused_name(cx), "Page 10");
    wide(180., cx);
    assert_eq!(focused_name(cx), "Page 5");
    wide(640., cx);
    assert_eq!(focused_name(cx), "Page 5");
    // The app shows another page, or has fewer of them.
    for (width, _, _) in PLACES {
        wide(width, cx);
        for from in 0..10 {
            to_page(&[from], &page, cx);
            for name in page_numbers(cx) {
                for to in [&[0][..], &[4], &[9], &[2, 3], &[9, 3]] {
                    to_page(&[from], &page, cx);
                    tab_to(&name, &page, cx);
                    to_page(to, &page, cx);
                    let last = to.get(1).map_or(9, |pages| pages - 1);
                    let shows = format!("Page {}", to[0].min(last) + 1);
                    let stays = page_numbers(cx).contains(&name);
                    let want = if stays { &name } else { &shows };
                    assert_eq!(focused_name(cx), *want, "{width}, from {from} to {to:?}, {name}");
                }
            }
        }
    }
}

#[gpui_kit::test]
fn an_app_can_move_the_focus_from_a_page_number(cx: &mut TestAppContext) {
    let (page, cx) = shown(ten_pages, cx);
    cx.simulate_accessibility_activation();
    wide(180., cx);
    page.update(cx, |p, _| p.open = true);
    for name in ["Page 4", "Page 5", "Page 6"] {
        to_page(&[4], &page, cx);
        tab_to(name, &page, cx);
        press("enter", cx);
        assert_eq!(focused_name(cx), "Field");
        to_page(&[9], &page, cx);
        assert_eq!(focused_name(cx), "Field");
    }
}

#[gpui_kit::test]
fn a_screen_reader_is_told_that_a_number_is_a_page(cx: &mut TestAppContext) {
    let (_, cx) = shown(|_, _| Pagination::new("pages", 0, 3).into_any_element(), cx);
    cx.simulate_accessibility_activation();
    let names = named(cx);
    assert!(names.contains(&("Button".into(), "Page 2".into())), "{names:?}");
}

#[gpui_kit::test]
fn the_chosen_tab_scrolls_into_view(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let at = state.said.last().map_or(0, |s| s.parse().unwrap());
            let page = page.clone();
            let names = ["Overview", "Bookings", "Travellers", "Documents", "Expenses", "History"];
            let tabs =
                Choices::tabs("parts", "Parts", names, at).on_pick(move |to, _, cx| say(&page, to.to_string(), cx));
            div().w(px(200.)).child(tabs).into_any_element()
        },
        cx,
    );
    press("tab", cx);
    // A click near an edge tells which tab stands there.
    press("end", cx);
    cx.simulate_click(point(px(180.), px(16.)), Default::default());
    assert_eq!(said(&page, cx), ["5", "5"]);
    press("home", cx);
    cx.simulate_click(point(px(20.), px(16.)), Default::default());
    assert_eq!(said(&page, cx), ["5", "5", "0", "0"]);
}

type Cities = Entity<
    gpui_kit::component::select::SelectState<gpui_kit::component::select::SearchableVec<gpui_kit::SharedString>>,
>;

struct Form {
    city: Cities,
    closed: bool,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = cx.entity();
        div().size_full().child(
            Modal::new("trip", "New trip", move |_, _, cx| {
                form.update(cx, |f, _| f.closed = true)
            })
            .child(Field::select("City", &self.city)),
        )
    }
}

#[gpui_kit::test]
fn a_list_in_a_dialog_opens_over_it_and_leaves_it_open(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let city = select_state(["Oslo", "Bergen"], None, window, cx);
            cx.new(|_| Form { city, closed: false })
        })
    });
    let (handle, form) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    let city = form.read_with(cx, |f, _| f.city.clone());
    let id = gpui_kit::ElementId::from(("select", city.entity_id()));
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find(id).bounds().center()
    });
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label("Bergen").bounds().center()
    });
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    let chosen = city.read_with(cx, |s, _| s.selected_value().cloned());
    assert_eq!(chosen.as_deref(), Some("Bergen"));
    form.read_with(cx, |f, _| assert!(!f.closed));
}

#[gpui_kit::test]
fn a_split_button_works_with_the_keys_alone(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let (now, later) = (page.clone(), page.clone());
            let others = vec![
                Entry::new("Hold", "", |_, _| ()),
                Entry::new("Later", "", move |_, cx| say(&later, "later", cx)),
            ];
            Button::new("book", "Book now")
                .others(others)
                .on_click(move |_, _, cx| say(&now, "now", cx))
                .into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "tab", "enter", "down", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["now", "later"]);
}

// A button that opens a menu, whose entries are off, or say more, or open more.
fn adder(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entry = |name: &'static str| {
        let page = page.clone();
        Entry::new(name, "", move |_, cx| say(&page, name, cx))
    };
    let more = vec![entry("Bergen"), entry("Oslo")];
    let entries = vec![
        entry("Off").disabled(true),
        entry("Plan").about("Looks and asks first"),
        Entry::within("City", more),
    ];
    Button::new("add", "Add")
        .note("Trip")
        .wide()
        .menu(entries)
        .into_any_element()
}

#[gpui_kit::test]
fn a_button_with_a_menu_works_with_the_keys_alone(cx: &mut TestAppContext) {
    let (page, cx) = shown(adder, cx);
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("enter", cx);
    assert_eq!(menus_open(cx), 1);
    // Off is passed by.
    press("down", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["Plan"]);
    // The button has the focus again.
    for key in ["enter", "down", "down", "right", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx).len(), 2);
}

#[gpui_kit::test]
fn an_entry_that_is_off_does_nothing(cx: &mut TestAppContext) {
    let (page, cx) = shown(adder, cx);
    press("tab", cx);
    press("enter", cx);
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label("Off").bounds().center()
    });
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert!(said(&page, cx).is_empty());
}

#[gpui_kit::test]
fn a_button_is_found_by_its_id(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            div()
                .w(px(300.))
                .child(Button::new("save", "Save").wide())
                .child(IconButton::new("close", "Close", "close"))
                .into_any_element()
        },
        cx,
    );
    let save = cx.debug_bounds("save").unwrap();
    assert!(save.size.width > px(290.), "{save:?}");
    assert!(cx.debug_bounds("close").is_some());
}

#[gpui_kit::test]
fn the_menu_of_a_row_works_with_the_keys_alone(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let (open, rename) = (page.clone(), page.clone());
            let entries = vec![Entry::new("Rename", "", move |_, cx| say(&rename, "rename", cx))];
            kit::row("oslo", &dark())
                .child(menu::button("oslo", Rc::new(entries)))
                .on_click(move |_, _, cx| say(&open, "open", cx))
                .into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["rename"]);
}

// A button on both sides of three tools, a menu and a choice between them.
fn tools(_: &Page, page: &Entity<Page>) -> AnyElement {
    let button = |name: &'static str| {
        let page = page.clone();
        Button::new(name, name).on_click(move |_, _, cx| say(&page, name, cx))
    };
    let (rename, view) = (page.clone(), page.clone());
    let more = vec![Entry::new("Rename", "", move |_, cx| say(&rename, "rename", cx))];
    let bar = toolbar("tools", "Map tools", &dark())
        .child(button("in"))
        .child(button("off").disabled(true))
        .child(Divider::new().upright())
        .child(
            Choices::segments("view", "View", ["Map", "List"], 0)
                .on_pick(move |at, _, cx| say(&view, format!("view {at}"), cx)),
        )
        .child(menu::more("more", more))
        .child(button("out"));
    div()
        .child(button("before"))
        .child(bar)
        .child(button("after"))
        .into_any_element()
}

fn keys(keys: &[&'static str], cx: &mut TestAppContext) -> Vec<String> {
    let (page, cx) = shown(tools, cx);
    for key in keys {
        press(key, cx);
    }
    said(&page, cx)
}

#[gpui_kit::test]
fn a_toolbar_is_one_stop_of_tab(cx: &mut TestAppContext) {
    // In, out at the other side, and the same way back.
    let there = ["tab", "tab", "enter", "tab", "enter"];
    assert_eq!(keys(&there, cx), ["in", "after"]);
    let back = ["tab", "tab", "tab", "shift-tab", "enter", "shift-tab", "enter"];
    assert_eq!(keys(&back, cx), ["out", "before"]);
}

#[gpui_kit::test]
fn the_arrows_move_in_a_toolbar_and_stay_at_its_ends(cx: &mut TestAppContext) {
    let ends = ["tab", "tab", "left", "enter", "end", "right", "enter", "home", "enter"];
    assert_eq!(keys(&ends, cx), ["in", "out", "in"]);
    // The choice takes the arrow it can use.
    let choice = ["tab", "tab", "right", "right", "left", "enter"];
    assert_eq!(keys(&choice, cx), ["view 1", "in"]);
}

#[gpui_kit::test]
fn the_menu_of_a_tool_keeps_its_keys(cx: &mut TestAppContext) {
    let menu = ["tab", "tab", "end", "left", "enter", "down", "right", "home", "enter"];
    assert_eq!(keys(&menu, cx), ["rename"]);
}

#[gpui_kit::test]
fn tab_comes_round_in_a_window_with_only_a_toolbar(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let tools = ["a", "b"].map(|name| {
                let page = page.clone();
                Button::new(name, name).on_click(move |_, _, cx| say(&page, name, cx))
            });
            toolbar("tools", "Tools", &dark()).children(tools).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx).len(), 2);
}

#[gpui_kit::test]
fn a_select_menu_ticks_only_the_current_choice(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let orders = ["Newest", "Oldest", "By name"].map(|name| Entry::new(name, "", |_, _| ()));
            menu::select("order", "Oldest", Rc::new(orders.into())).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter"] {
        press(key, cx);
    }
    let ticked = cx.update(|window, cx| {
        window.render_frame(cx);
        ["Newest", "Oldest", "By name"].map(|name| {
            let named = window.find_all_by_label(name);
            assert!(!named.is_empty(), "{name} does not show");
            named.iter().any(|e| e.checked() == Some(true))
        })
    });
    assert_eq!(ticked, [false, true, false]);
}

#[gpui_kit::test]
fn a_code_takes_digits_after_a_click_unless_it_is_disabled(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let codes = [false, true].map(|off| (cx.new(|cx| OtpState::new(4, window, cx)), off));
            cx.new(|_| Codes(codes))
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    let codes = page.read_with(cx, |p, _| p.0.clone());
    // Each in the first box of its field, under the label.
    for ((code, off), x) in codes.into_iter().zip([10., 210.]) {
        cx.simulate_click(point(px(x), px(36.)), Default::default());
        cx.simulate_keystrokes("4 x 2");
        cx.run_until_parked();
        let typed = code.read_with(cx, |s, _| s.value().clone());
        assert_eq!(typed, if off { "" } else { "42" });
    }
}

// What a screen reader finds.
fn nodes(cx: &mut VisualTestContext) -> Vec<serde_json::Value> {
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    tree["nodes"].as_object().unwrap().values().cloned().collect()
}

// The names a screen reader gets, with their roles.
fn named(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    let text = |v: &serde_json::Value| v.as_str().map(str::to_owned);
    nodes(cx)
        .iter()
        .filter_map(|n| Some((text(&n["aria"]["role"])?, text(&n["aria"]["label"])?)))
        .collect()
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_counts_of_tabs_and_of_a_sidebar(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let parts = [Choice::new("Plan"), Choice::new("Bookings").count(3)];
            let pages = [
                SideItem::new("trips", "Trips").count(0),
                SideItem::new("bills", "Bills").count(120),
            ];
            div()
                .child(Choices::tabs("parts", "Parts", parts, 0))
                .child(Sidebar::new("pages", "Pages").group("", pages))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let names = named(cx);
    for (role, name) in [
        ("Tab", "Plan"),
        ("Tab", "Bookings, 3"),
        ("ListItem", "Trips"),
        ("ListItem", "Bills, 120"),
    ] {
        assert!(names.contains(&(role.into(), name.into())), "no {name}: {names:?}");
    }
}

#[gpui_kit::test]
fn tab_reaches_a_code_and_a_code_and_a_combobox_have_names(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let code = cx.new(|cx| OtpState::new(4, window, cx));
            let list = SearchableVec::new(vec![SharedString::from("Oslo")]);
            let stops = cx.new(|cx| ComboboxState::new(list, vec![], window, cx));
            cx.new(|_| SignUp { code, stops })
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.focus_next(cx));
    cx.simulate_keystrokes("4 2");
    cx.run_until_parked();
    let code = page.read_with(cx, |p, _| p.code.clone());
    assert_eq!(code.read_with(cx, |s, _| s.value().clone()), "42");
    let names = named(cx);
    for (role, name) in [("TextInput", "Code, required"), ("Group", "Stops")] {
        assert!(names.contains(&(role.into(), name.into())), "no {name}: {names:?}");
    }
}

struct Luggage([Entity<InputState>; 4]);

impl Render for Luggage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [luggage, bags, nights, weight] = &self.0;
        div()
            .size_full()
            .child(Field::number("Luggage", luggage).suffix("kg"))
            .child(Field::number("Bags", bags).suffix(String::from("pieces")).required())
            .child(Field::number("Nights", nights).suffix(div().child("n")))
            .child(Field::text("Weight", weight).suffix("lb"))
    }
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_unit_in_the_name_of_a_field(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let states = [(); 4].map(|()| cx.new(|cx| InputState::new(window, cx).default_value("31")));
            cx.new(|_| Luggage(states))
        })
    });
    let (handle, _) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    let names = named(cx);
    for name in ["Luggage, kg", "Bags, pieces, required", "Nights", "Weight, lb"] {
        assert!(names.iter().any(|(_, n)| n == name), "no {name}: {names:?}");
    }
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_names_of_keys(cx: &mut TestAppContext) {
    let (_, cx) = shown(|_, _| kbd("secondary-shift-f", &dark()).into_any_element(), cx);
    cx.simulate_accessibility_activation();
    let keys = if cfg!(target_os = "macos") {
        "Command Shift F"
    } else {
        "Control Shift F"
    };
    assert_eq!(texts(cx), [keys]);
}

struct SignUp {
    code: Entity<OtpState>,
    stops: Entity<ComboboxState<SearchableVec<SharedString>>>,
}

impl Render for SignUp {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(Field::code("Code", &self.code).required())
            .child(Field::combobox("Stops", &self.stops))
    }
}

struct Codes([(Entity<OtpState>, bool); 2]);

impl Render for Codes {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let fields = self
            .0
            .iter()
            .map(|(code, off)| Field::code("Code", code).disabled(*off));
        div().size_full().children(fields)
    }
}

// How many tooltips a screen reader is told of.
fn tooltips(cx: &mut VisualTestContext) -> usize {
    cx.run_until_parked();
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    nodes.values().filter(|n| n["aria"]["role"] == "Tooltip").count()
}

fn tipped(_: &Page, page: &Entity<Page>) -> AnyElement {
    let pressed = page.clone();
    div()
        .child(Button::new("off", "Off").tip("Choose the dates first").disabled(true))
        .child(IconButton::new("search", "Search", "search").on_click(move |_, _, cx| say(&pressed, "search", cx)))
        .child(Button::new("book", "Book").tip("Pay at the hotel"))
        .child(Button::new("plain", "Plain"))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_shows_a_tooltip_until_the_focus_leaves(cx: &mut TestAppContext) {
    let (page, cx) = shown(tipped, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    assert_eq!(tooltips(cx), 0);
    // The disabled one, Search, Book and Plain.
    for (key, tips) in [
        ("tab", 1),
        ("tab", 1),
        ("tab", 1),
        ("tab", 0),
        ("shift-tab", 1),
        ("escape", 0),
        ("shift-tab", 1),
        ("enter", 0),
    ] {
        press(key, cx);
        assert_eq!(tooltips(cx), tips, "after {key}");
    }
    assert_eq!(said(&page, cx), ["search"]);
}

// Two that are off with a reason and two without, before one that works.
fn reasons(_: &Page, page: &Entity<Page>) -> AnyElement {
    let on = |word: &'static str| {
        let page = page.clone();
        move |_: &_, _: &mut _, cx: &mut App| say(&page, word, cx)
    };
    let other = vec![Entry::new("Hold", "", |_, _| ())];
    let book = Button::new("book", "Book").tip("Choose the dates first").others(other);
    let undo = IconButton::new("undo", "Undo", "discard").tip("Nothing to undo");
    div()
        .child(Button::new("off", "Off").disabled(true).on_click(on("off")))
        .child(book.disabled(true).on_click(on("book")))
        .child(
            IconButton::new("pin", "Pin", "pinned")
                .disabled(true)
                .on_click(on("pin")),
        )
        .child(undo.disabled(true).on_click(on("undo")))
        .child(Button::new("save", "Save").on_click(on("save")))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_reaches_a_disabled_button_that_says_why(cx: &mut TestAppContext) {
    let (page, cx) = shown(reasons, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    for (step, (key, tips)) in [
        ("tab", 1),
        ("enter", 0),
        ("space", 0),
        // Past the arrow of the split button and Pin.
        ("tab", 1),
        ("enter", 0),
        ("space", 0),
        ("tab", 0),
        ("enter", 0),
        ("shift-tab", 1),
        ("shift-tab", 1),
    ]
    .into_iter()
    .enumerate()
    {
        press(key, cx);
        assert_eq!(tooltips(cx), tips, "after {key}, step {step}");
    }
    assert_eq!(said(&page, cx), ["save"]);
    // Book and Undo are the second and the fourth of the column.
    for row in [1.5, 3.5] {
        let at = point(tokens::H_CONTROL / 2., tokens::H_CONTROL * row);
        cx.simulate_click(at, Default::default());
        assert_eq!(tooltips(cx), 0);
    }
    assert_eq!(said(&page, cx), ["save"]);
}

#[gpui_kit::test]
fn a_screen_reader_is_told_why_a_button_is_disabled(cx: &mut TestAppContext) {
    let (_, cx) = shown(reasons, cx);
    cx.simulate_accessibility_activation();
    let nodes = nodes(cx);
    for (name, why) in [
        ("Off", None),
        ("Book", Some("Choose the dates first")),
        ("Pin", None),
        ("Undo", Some("Nothing to undo")),
        ("Save", None),
    ] {
        let node = nodes.iter().find(|n| n["aria"]["label"] == name).unwrap();
        assert_eq!(node["aria"]["description"].as_str(), why, "{node}");
    }
}

#[gpui_kit::test]
fn the_arrows_reach_a_disabled_tool_that_says_why(cx: &mut TestAppContext) {
    let bar: Draw = |_, _| {
        let bar = toolbar("tools", "Map tools", &dark())
            .child(Button::new("in", "In"))
            .child(Button::new("off", "Off").disabled(true))
            .child(
                IconButton::new("undo", "Undo", "discard")
                    .tip("Nothing to undo")
                    .disabled(true),
            )
            .child(Button::new("out", "Out"));
        div().child(bar).child(Button::new("after", "After")).into_any_element()
    };
    let steps = [
        ("tab", 0),
        ("right", 1),
        ("enter", 0),
        ("right", 0),
        ("left", 1),
        ("home", 0),
    ];
    walk(bar, &steps, cx);
}

#[gpui_kit::test]
fn enter_runs_no_disabled_button_of_a_dialog(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let on = |word: &'static str| {
                let page = page.clone();
                move |_: &_, _: &mut _, cx: &mut App| say(&page, word, cx)
            };
            let make = Button::new("make", "Make trip").primary().tip("Give it a name first");
            Modal::new("trip", "New trip", on("closed"))
                .button(make.disabled(true).on_click(on("made")))
                .into_any_element()
        },
        cx,
    );
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // The cross is the first.
    for key in ["tab", "tab"] {
        press(key, cx);
    }
    assert_eq!(tooltips(cx), 1);
    for key in ["enter", "space"] {
        press(key, cx);
    }
    assert!(said(&page, cx).is_empty());
}

#[gpui_kit::test]
fn a_click_shows_no_tooltip_and_hides_the_open_one(cx: &mut TestAppContext) {
    let (page, cx) = shown(tipped, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // Search stands under the disabled button.
    let at = point(tokens::H_CONTROL / 2., tokens::H_CONTROL * 1.5);
    cx.simulate_click(at, Default::default());
    assert_eq!(tooltips(cx), 0);
    // A key that moves nothing brings none either.
    press("a", cx);
    assert_eq!(tooltips(cx), 0);
    press("tab", cx);
    press("shift-tab", cx);
    assert_eq!(tooltips(cx), 1);
    cx.simulate_click(at, Default::default());
    assert_eq!(tooltips(cx), 0);
    assert_eq!(said(&page, cx), ["search", "search"]);
}

#[gpui_kit::test]
fn escape_hides_a_tooltip_before_it_closes_the_dialog(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let close = page.clone();
            div()
                .when(state.said.is_empty(), |d| {
                    d.child(
                        Modal::new("trip", "New trip", move |_, _, cx| say(&close, "closed", cx))
                            .button(Button::new("save", "Save").tip("Keeps a draft")),
                    )
                })
                .into_any_element()
        },
        cx,
    );
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("tab", cx);
    assert_eq!(tooltips(cx), 1);
    press("escape", cx);
    assert_eq!(tooltips(cx), 0);
    assert!(said(&page, cx).is_empty());
    press("escape", cx);
    assert_eq!(said(&page, cx), ["closed"]);
}

// Presses the keys from the start, and counts the tooltips after each.
fn walk(draw: Draw, steps: &[(&'static str, usize)], cx: &mut TestAppContext) {
    let (_, cx) = shown(draw, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    assert_eq!(tooltips(cx), 0);
    for (i, (key, tips)) in steps.iter().enumerate() {
        press(key, cx);
        assert_eq!(tooltips(cx), *tips, "after {key}, step {i}");
    }
}

fn slim(_: &Page, page: &Entity<Page>) -> AnyElement {
    let item = |name: &'static str| {
        let page = page.clone();
        SideItem::new(name, name).on_click(move |_, _, cx| say(&page, name, cx))
    };
    Sidebar::new("pages", "Pages")
        .narrow(true)
        .group("", [item("Trips"), item("Map")])
        .into_any_element()
}

#[gpui_kit::test]
fn the_keys_show_the_names_in_a_narrow_sidebar(cx: &mut TestAppContext) {
    walk(
        slim,
        &[("tab", 1), ("escape", 0), ("down", 1), ("enter", 0), ("up", 1)],
        cx,
    );
}

#[gpui_kit::test]
fn a_wide_sidebar_shows_no_tooltips(cx: &mut TestAppContext) {
    let wide: Draw = |_, _| {
        Sidebar::new("pages", "Pages")
            .group("", [SideItem::new("trips", "Trips"), SideItem::new("map", "Map")])
            .into_any_element()
    };
    walk(wide, &[("tab", 0), ("down", 0)], cx);
}

#[gpui_kit::test]
fn a_click_in_a_narrow_sidebar_shows_no_tooltip(cx: &mut TestAppContext) {
    let (page, cx) = shown(slim, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let at = point(px(26.), tokens::SPACE_12 + tokens::H_NAV / 2.);
    cx.simulate_click(at, Default::default());
    assert_eq!(tooltips(cx), 0);
    press("down", cx);
    press("up", cx);
    assert_eq!(tooltips(cx), 1);
    cx.simulate_click(at, Default::default());
    assert_eq!(tooltips(cx), 0);
    assert_eq!(said(&page, cx), ["Trips", "Trips"]);
}

#[gpui_kit::test]
fn tab_shows_the_tooltip_of_an_icon_button_of_kit(cx: &mut TestAppContext) {
    let icons: Draw = |_, _| {
        let c = dark();
        div()
            .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"))
            .child(kit::icon_button_off("undo", "Undo", "discard", &c).tip("Nothing to undo"))
            .child(kit::hover_button("archive", "Archive", "archive", &c).tip("Archive"))
            .child(kit::button("plain", "Plain", &c))
            .into_any_element()
    };
    let steps = [("tab", 1), ("tab", 1), ("tab", 0), ("shift-tab", 1), ("escape", 0)];
    walk(icons, &steps, cx);
}

#[gpui_kit::test]
fn only_the_part_with_the_focus_shows_its_tooltip(cx: &mut TestAppContext) {
    // A row and its first button have a tooltip, and the last button has none.
    let nested: Draw = |_, _| {
        let c = dark();
        div()
            .id("row")
            .tab_index(0)
            .tip("Four days in May")
            .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"))
            .child(kit::button("plain", "Plain", &c))
            .into_any_element()
    };
    walk(nested, &[("tab", 1), ("tab", 1), ("tab", 0)], cx);
    // The row has none, so nothing shows until the focus is on the button.
    let bare: Draw = |_, _| {
        let c = dark();
        let row = div()
            .id("row")
            .tab_index(0)
            .child(kit::icon_button("edit", "Edit", "edit", &c).tip("Edit"));
        div().id("around").tip("Trips").child(row).into_any_element()
    };
    walk(bare, &[("tab", 0), ("tab", 1), ("shift-tab", 0)], cx);
}

fn menus(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entry = |name: &'static str| {
        let page = page.clone();
        vec![Entry::new(name, "", move |_, cx| say(&page, name, cx))]
    };
    let c = dark();
    let row = |name: &'static str| {
        kit::still_row(name)
            .child(name)
            .child(menu::button(name, Rc::new(entry("Rename"))).of(name))
    };
    div()
        .child(menu::more("more", entry("Export")))
        .child(menu::filter("filter", entry("Only mine")))
        .children(["Oslo", "Bergen"].map(row))
        .child(kit::button("plain", "Plain", &c))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_shows_the_names_of_the_menu_buttons(cx: &mut TestAppContext) {
    let steps = [
        ("tab", 1),
        ("tab", 1),
        ("tab", 1),
        ("tab", 1),
        ("tab", 0),
        ("shift-tab", 1),
        ("escape", 0),
        ("shift-tab", 1),
        // Opens the menu.
        ("enter", 0),
    ];
    walk(menus, &steps, cx);
}

#[gpui_kit::test]
fn a_click_on_a_menu_button_shows_no_tooltip(cx: &mut TestAppContext) {
    let (page, cx) = shown(menus, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let at = point(px(10.), px(10.));
    press("tab", cx);
    assert_eq!(tooltips(cx), 1);
    cx.simulate_click(at, Default::default());
    assert_eq!(tooltips(cx), 0);
    press("down", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["Export"]);
}

#[gpui_kit::test]
fn the_menu_buttons_of_two_rows_have_their_own_names(cx: &mut TestAppContext) {
    let (_, cx) = shown(menus, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let wanted = ["More", "Filter", "More for Oslo", "More for Bergen"];
    let check = |cx: &mut VisualTestContext| {
        let names = named(cx);
        for name in wanted {
            let button = ("Button".to_owned(), name.to_owned());
            assert_eq!(names.iter().filter(|n| **n == button).count(), 1, "{name}: {names:?}");
        }
    };
    check(cx);
    // The name stays while the tooltip shows.
    for _ in wanted {
        press("tab", cx);
        assert_eq!(tooltips(cx), 1);
        check(cx);
    }
}

// The titles a screen reader can go to, with their levels, from the top down.
fn headings(cx: &mut VisualTestContext) -> Vec<(String, u64)> {
    let mut found: Vec<_> = nodes(cx)
        .iter()
        .filter(|n| n["aria"]["role"] == "Heading")
        .map(|n| {
            let name = n["aria"]["label"].as_str().unwrap().to_owned();
            (name, n["aria"]["level"].as_u64().unwrap())
        })
        .collect();
    found.sort();
    found
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_titles_and_their_levels(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            div()
                .child(kit::title_bar("Trips", Some("Two trips".into()), &c))
                .child(kit::section("May", &c))
                // The same name twice in one parent.
                .child(kit::section("May", &c))
                .child(kit::heading("Reminders", None, &c))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let titles = [("May", 2), ("May", 2), ("Reminders", 1), ("Trips", 1)].map(|(name, level)| (name.to_owned(), level));
    // Also in the next frame.
    for _ in 0..2 {
        assert_eq!(headings(cx), titles);
    }
}

// The plain text a screen reader finds.
fn texts(cx: &mut VisualTestContext) -> Vec<String> {
    let mut found: Vec<_> = nodes(cx)
        .iter()
        .filter(|n| n["aria"]["role"] == "Label")
        .map(|n| n["aria"]["value"].as_str().unwrap().to_owned())
        .collect();
    found.sort();
    found
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_text_of_rows_and_facts(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let row = kit::row("oslo", &c)
                .child(kit::lines("Oslo", Some("Four days".into()), &c))
                .child(kit::end("22 Dec", c.fg_muted));
            div()
                .child(kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c))
                // Two facts with the same value.
                .child(facts([("Beds", "2"), ("Nights", "2")], &c))
                .child(stat("Trips", "7", None, &c))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let all = ["2", "2", "22 Dec", "7", "Beds", "Four days", "Nights", "Oslo", "Trips"];
    assert_eq!(texts(cx), all);
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_rows_and_cells_of_a_table(cx: &mut TestAppContext) {
    const COLUMNS: &[Column] = &[Column::first("Trip", "name"), Column::new("Nights", "nights", px(80.))];
    let (_, cx) = shown(
        |_, _| {
            let row = |i: usize, _: &mut Window, _: &mut App| Row {
                frame: kit::row(i, &dark()),
                // The same text twice.
                cells: vec!["2".into_any_element(), table::number("2", dark().fg, None, &dark())],
            };
            table::table("trips", COLUMNS, Sort::up("name"), |_, _, _| {}, 1, row)
                .label("Trips")
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let mut roles: Vec<_> = nodes(cx)
        .iter()
        .map(|n| n["aria"]["role"].as_str().unwrap().to_owned())
        .filter(|role| !["Window", "Button", "Label"].contains(&role.as_str()))
        .collect();
    roles.sort();
    let all = [
        "Cell",
        "ColumnHeader",
        "ColumnHeader",
        "Row",
        "Row",
        "RowHeader",
        "Table",
    ];
    assert_eq!(roles, all);
    assert!(named(cx).contains(&("Table".into(), "Trips".into())));
    assert_eq!(texts(cx), ["2", "2"]);
}

#[gpui_kit::test]
fn a_screen_reader_is_told_which_step_has_not_started(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            Timeline::new([
                Moment::new("Paid").when("09:12").text("With a card"),
                Moment::new("Booking the train").running(),
                Moment::new("Booking the hotel").ahead(),
            ])
            .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let all = [
        "09:12",
        "Booking the hotel, not started",
        "Booking the train",
        "Paid",
        "With a card",
    ];
    assert_eq!(texts(cx), all);
    assert!(named(cx).contains(&("ProgressIndicator".into(), "Loading".into())));
}

// The number of rows of each list a screen reader finds.
fn lists(cx: &mut VisualTestContext) -> Vec<u64> {
    let mut found: Vec<_> = nodes(cx)
        .iter()
        .filter(|n| n["aria"]["role"] == "List")
        .map(|n| n["aria"]["size_of_set"].as_u64().unwrap())
        .collect();
    found.sort_unstable();
    found
}

#[gpui_kit::test]
fn a_screen_reader_finds_lists_and_how_many_rows_they_have(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let list = |names: &[&'static str]| {
                let rows = names.iter().map(|name| kit::row(*name, &c).into_any_element());
                kit::list(rows.collect(), kit::ROW_PAD, &c)
            };
            // Settings have no ids, and stand twice in one parent.
            let settings = || {
                let rows = ["Sound", "Mail"].map(|name| kit::setting(name, None, div(), &c).into_any_element());
                kit::list(rows.into(), kit::ROW_PAD, &c)
            };
            let steps = || Timeline::new(["Paid", "Booked", "Sent", "Read"].map(Moment::new));
            div()
                .child(list(&["Oslo", "Bergen", "Hamar"]))
                .child(list(&["Lom"]).child(kit::more_row("more", "More", &c)))
                .children([settings(), settings()])
                // The options of a list box are no list.
                .child(kit::list(
                    vec![kit::row("photo", &c).role(Role::ListBoxOption).into_any_element()],
                    kit::ROW_PAD,
                    &c,
                ))
                .children([steps(), steps()])
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for _ in 0..2 {
        assert_eq!(lists(cx), [1, 2, 2, 3, 4, 4]);
    }
    let rows = nodes(cx).iter().filter(|n| n["aria"]["role"] == "ListItem").count();
    assert_eq!(rows, 3 + 1 + 4 + 4);
}

#[gpui_kit::test]
fn a_button_in_a_list_keeps_the_focus_as_other_lists_come_and_go(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let c = dark();
            // One place in the code makes a list for each day, and the first day goes.
            let days: &[&[&'static str]] = match state.said.len() {
                0 | 3 => &[&["Oslo"], &["Bergen", "Hamar"]],
                1 | 4 => &[&["Bergen", "Hamar"]],
                _ => &[&["Hamar", "Lom"]],
            };
            let lists = days.iter().map(|names| {
                let rows = names.iter().map(|name| {
                    let page = page.clone();
                    let open = kit::button("open", *name, &c).on_click(move |_, _, cx| say(&page, *name, cx));
                    kit::still_row(*name).child(open).into_any_element()
                });
                kit::list(rows.collect(), kit::ROW_PAD, &c)
            });
            div().children(lists).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    // To Hamar, which stays while the lists around it change.
    for key in ["tab", "tab", "tab", "enter", "enter", "enter", "enter", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Hamar"; 5]);
}

#[gpui_kit::test]
fn a_list_is_the_same_when_a_window_draws_twice_at_once(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let page = page.clone();
            let row = kit::row("oslo", &dark()).on_click(move |_, _, cx| say(&page, "oslo", cx));
            kit::list(vec![row.into_any_element()], kit::ROW_PAD, &dark()).into_any_element()
        },
        cx,
    );
    // A press is lost when the id of what is pressed changes before it ends.
    let at = point(px(20.), px(20.));
    cx.update(|window, cx| {
        window.pointer_move(at, None, cx);
        window.pointer_down(at, MouseButton::Left, cx);
        window.render_frame(cx);
        window.pointer_up(at, MouseButton::Left, cx);
    });
    assert_eq!(said(&page, cx), ["oslo"]);
}

#[gpui_kit::test]
fn a_changed_count_is_said_once_the_words_stay_the_same(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let count = state.said.last().map_or("4 hotels", String::as_str).to_owned();
            kit::section(count.clone(), &dark())
                .child(kit::tell("count", count))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let news = |cx: &mut VisualTestContext| -> Vec<String> {
        let all = named(cx).into_iter().filter(|(role, _)| role == "Status");
        all.map(|(_, name)| name).collect()
    };
    let wait = |ms: u64, cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    wait(2000, cx);
    assert!(news(cx).is_empty());
    for count in ["3 hotels", "2 hotels", "1 hotel"] {
        cx.update(|_, cx| say(&page, count, cx));
        wait(300, cx);
        assert!(news(cx).is_empty(), "{count}");
    }
    wait(500, cx);
    assert_eq!(news(cx), ["1 hotel"]);
    assert_eq!(headings(cx), [("1 hotel".to_owned(), 2)]);
    // There and back before the pause is over.
    for count in ["0 hotels", "1 hotel"] {
        cx.update(|_, cx| say(&page, count, cx));
        wait(300, cx);
    }
    wait(2000, cx);
    assert_eq!(news(cx), ["1 hotel"]);
    cx.update(|_, cx| say(&page, "0 hotels", cx));
    wait(800, cx);
    assert_eq!(news(cx), ["0 hotels"]);
}

#[gpui_kit::test]
fn an_error_is_read_out(cx: &mut TestAppContext) {
    let (_, cx) = shown(|_, _| kit::failed("Not saved", None, &dark()).into_any_element(), cx);
    cx.simulate_accessibility_activation();
    assert!(named(cx).contains(&("Status".into(), "Not saved".into())));
}

#[gpui_kit::test]
fn banners_and_the_errors_of_fields_are_read_out(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let wrong = |name: &'static str, error: &'static str| Field::new(name, div()).error(Some(error));
            div()
                .child(Banner::new("a", Tone::Err, "Not saved").text("The server is away"))
                .child(Banner::new("b", Tone::Info, "New version"))
                .child(wrong("Name", "Enter a name"))
                .child(wrong("Email", "Enter an address"))
                .child(FilePicker::new("ticket", "Choose a ticket").error(Some("Not a PDF")))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    // Only a `LiveRegion` is said when it comes, and it has this role.
    let mut news: Vec<_> = named(cx).into_iter().filter(|(role, _)| role == "Status").collect();
    news.sort();
    let all = [
        "Enter a name",
        "Enter an address",
        "New version",
        "Not a PDF",
        "Not saved",
        "The server is away",
    ];
    assert_eq!(news, all.map(|text| ("Status".to_owned(), text.to_owned())));
}

#[gpui_kit::test]
fn tab_reaches_retry_and_details(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let page = page.clone();
            let retry = kit::button("retry", "Retry", &dark()).on_click(move |_, _, cx| say(&page, "retry", cx));
            kit::failed("Not loaded: HTTP 500", Some(retry), &dark()).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for key in ["tab", "enter", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["retry"]);
    assert!(texts(cx).contains(&"HTTP 500".to_owned()));
}

// The words of an error in the box, and what the button tells beside its name.
fn picker_says(cx: &mut VisualTestContext) -> (Option<String>, Option<String>) {
    let nodes = nodes(cx);
    let with = |role: &str| nodes.iter().find(|n| n["aria"]["role"] == role);
    let text = |node: Option<&serde_json::Value>, key: &str| node?["aria"][key].as_str().map(str::to_owned);
    (text(with("Status"), "label"), text(with("Button"), "description"))
}

fn drop_on_picker(names: &[&str], cx: &mut VisualTestContext) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths = ExternalPaths(names.iter().map(|name| root.join(name)).collect());
    let position = point(px(40.), px(20.));
    cx.simulate_event(FileDropEvent::Entered { position, paths });
    cx.simulate_event(FileDropEvent::Submit { position });
    cx.run_until_parked();
}

fn picker(state: &Page, page: &Entity<Page>, make: fn(FilePicker) -> FilePicker) -> AnyElement {
    let page = page.clone();
    make(FilePicker::new("tickets", "Tickets").help("PDF, up to 10 MB"))
        .error(state.open.then_some("Not a PDF"))
        .on_pick(move |paths, _, cx| {
            let names: Vec<_> = paths.iter().map(|p| p.file_name().unwrap().to_string_lossy()).collect();
            say(&page, names.join(" "), cx);
        })
        .into_any_element()
}

#[gpui_kit::test]
fn a_file_picker_says_what_it_left_out_of_a_drop(cx: &mut TestAppContext) {
    let one: Draw = |state, page| picker(state, page, |p| p);
    let many: Draw = |state, page| picker(state, page, FilePicker::many);
    let folder: Draw = |state, page| picker(state, page, FilePicker::folders);
    let words = tilework_gpui::Strings::default();
    type Names = &'static [&'static str];
    // What is dropped, what `on_pick` gets, the words, and a drop that fits.
    type Case = (Draw, Names, Names, &'static str, &'static str);
    let cases: [Case; 6] = [
        (one, &["src"], &[], words.only_files, "NOTICES"),
        (
            one,
            &["README.md", "NOTICES"],
            &["README.md"],
            words.one_file,
            "NOTICES",
        ),
        (one, &["src", "README.md"], &["README.md"], words.only_files, "NOTICES"),
        (
            many,
            &["src", "README.md", "NOTICES"],
            &["README.md NOTICES"],
            words.only_files,
            "NOTICES",
        ),
        (folder, &["README.md"], &[], words.only_folders, "src"),
        (folder, &["src", "docs"], &["src"], words.one_folder, "docs"),
    ];
    let help = Some("PDF, up to 10 MB".to_owned());
    for (draw, dropped, taken, text, fits) in cases {
        let (page, cx) = shown(draw, cx);
        cx.simulate_accessibility_activation();
        assert_eq!(picker_says(cx), (None, help.clone()));
        drop_on_picker(dropped, cx);
        assert_eq!(said(&page, cx), taken);
        let left = Some(text.to_owned());
        assert_eq!(picker_says(cx), (left.clone(), left));
        drop_on_picker(&[fits], cx);
        assert_eq!(said(&page, cx).last().unwrap(), fits);
        assert_eq!(picker_says(cx), (None, help.clone()));
    }
}

#[gpui_kit::test]
fn the_error_of_the_app_comes_before_what_a_drop_left_out(cx: &mut TestAppContext) {
    let (page, cx) = shown(|state, page| picker(state, page, |p| p), cx);
    cx.simulate_accessibility_activation();
    drop_on_picker(&["src"], cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    let error = Some("Not a PDF".to_owned());
    assert_eq!(picker_says(cx), (error.clone(), error));
}

#[gpui_kit::test]
fn a_file_picker_opens_one_dialog_at_a_time(cx: &mut TestAppContext) {
    let (page, cx) = shown(|state, page| picker(state, page, |p| p), cx);
    cx.simulate_accessibility_activation();
    drop_on_picker(&["src"], cx);
    press("tab", cx);
    for _ in 0..2 {
        press("enter", cx);
        press("enter", cx);
        assert!(cx.did_prompt_for_paths());
        cx.simulate_path_prompt_response(|_| None);
        assert!(!cx.did_prompt_for_paths());
        cx.run_until_parked();
    }
    // Cancel changes nothing, and a choice takes the words away.
    assert!(picker_says(cx).0.is_some());
    press("enter", cx);
    cx.simulate_path_prompt_response(|_| Some(vec!["ticket.pdf".into()]));
    cx.run_until_parked();
    assert_eq!(said(&page, cx), ["ticket.pdf"]);
    assert_eq!(picker_says(cx).0, None);
}

struct Trips(FocusHandle, Vec<String>);

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = dark();
        let rows = ["Oslo", "Bergen", "Tromsø"].map(|name| {
            let open = cx.listener(move |trips, _, _, _| trips.1.push(name.into()));
            kit::stop(kit::row(name, &c).child(name).on_click(open), &c, cx).into_any_element()
        });
        let press =
            |name: &'static str| cx.listener(move |trips: &mut Self, _: &ClickEvent, _, _| trips.1.push(name.into()));
        // The second button stands under the list.
        keys::over(div().id("page").track_focus(&self.0), "Trips", None)
            .child(Button::new("new", "New").on_click(press("new")))
            .child(kit::list(rows.into(), kit::ROW_PAD, &c))
            .child(Button::new("more", "More").on_click(press("more")))
    }
}

#[gpui_kit::test]
fn tab_enters_the_rows_once_after_the_other_controls(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| Trips(focus, vec![]))
        })
    });
    let (handle, trips) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    for (keys, last) in [
        ("tab", "new"),
        ("tab", "more"),
        ("tab", "Oslo"),
        ("tab", "new"),
        ("shift-tab", "Oslo"),
        ("down", "Bergen"),
        ("shift-tab", "more"),
        // Back to the row that was left.
        ("tab", "Bergen"),
        ("down", "Tromsø"),
        ("shift-tab", "more"),
        // The arrow goes over the controls to the first row.
        ("down", "Oslo"),
    ] {
        press(keys, cx);
        press("enter", cx);
        let opened = trips.read_with(cx, |t, _| t.1.last().cloned());
        assert_eq!(opened.as_deref(), Some(last), "{keys}");
    }
}

// A split of 600 by 400 whose pane starts at 200 and stays within 150 and 250.
fn panes(page: &Entity<Page>, last: bool, down: bool) -> AnyElement {
    let page = page.clone();
    let panes = split("panes", "The pane", "The rest")
        .size(px(200.))
        .within(px(150.), px(250.))
        .on_resize(move |size, _, cx| say(&page, f32::from(*size).to_string(), cx));
    let panes = if last { panes.at_end() } else { panes };
    let panes = if down { panes.down() } else { panes };
    div().w(px(600.)).h(px(400.)).child(panes).into_any_element()
}

// The same split as large as the window, whose pane goes up to 400.
fn wide_panes(page: &Entity<Page>, last: bool, down: bool) -> AnyElement {
    let page = page.clone();
    let part = |name: &'static str| div().size_full().debug_selector(move || name.into());
    let panes = split("panes", part("pane"), part("rest"))
        .size(px(200.))
        .within(px(150.), px(400.))
        .on_resize(move |size, _, cx| say(&page, f32::from(*size).to_string(), cx));
    let panes = if last { panes.at_end() } else { panes };
    let panes = if down { panes.down() } else { panes };
    div().size_full().child(panes).into_any_element()
}

// The line of a split, as a screen reader finds it: its name and the size of the pane.
fn line(cx: &mut VisualTestContext) -> (String, f64) {
    let nodes = nodes(cx);
    let line = nodes.iter().find(|n| n["aria"]["role"] == "Splitter").unwrap();
    let name = line["aria"]["label"].as_str().unwrap().to_owned();
    (name, line["aria"]["numeric_value"].as_f64().unwrap())
}

fn moves_a_split(draw: Draw, more: &'static str, less: &'static str, other: &'static str, cx: &mut TestAppContext) {
    let (page, cx) = shown(draw, cx);
    cx.simulate_accessibility_activation();
    assert_eq!(line(cx), ("Resize the pane".into(), 200.));
    // Without the focus the arrows are not for the line.
    press(more, cx);
    press("tab", cx);
    for key in [more, more, less, other] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["216", "232", "216"]);
    assert_eq!(line(cx).1, 216.);
    // Both limits hold, and a press there says nothing.
    for key in [more, more, more, more, "end", "home", less, "home", "end"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx)[3..], ["232", "248", "250", "150", "250"]);
    for _ in 0..8 {
        press(less, cx);
    }
    assert_eq!(said(&page, cx).last().unwrap(), "150");
    assert_eq!(line(cx).1, 150.);
}

#[gpui_kit::test]
fn the_arrows_move_the_line_of_a_split(cx: &mut TestAppContext) {
    moves_a_split(|_, page| panes(page, false, false), "right", "left", "down", cx);
}

#[gpui_kit::test]
fn the_arrows_move_the_line_of_a_split_with_its_pane_at_the_end(cx: &mut TestAppContext) {
    moves_a_split(|_, page| panes(page, true, false), "left", "right", "up", cx);
}

#[gpui_kit::test]
fn the_arrows_move_the_line_of_a_split_that_goes_down(cx: &mut TestAppContext) {
    moves_a_split(|_, page| panes(page, false, true), "down", "up", "right", cx);
}

#[gpui_kit::test]
fn the_arrows_move_the_line_over_a_pane_at_the_foot(cx: &mut TestAppContext) {
    moves_a_split(|_, page| panes(page, true, true), "up", "down", "left", cx);
}

// Makes the window larger and smaller, and finds the pane at `kept` each time with the rest beside it.
fn keeps_its_pane(kept: f32, last: bool, down: bool, cx: &mut VisualTestContext) {
    for long in [600., 1000., 1400., 700., 550., 600.] {
        let window = if down {
            size(px(500.), px(long))
        } else {
            size(px(long), px(500.))
        };
        cx.simulate_resize(window);
        cx.run_until_parked();
        assert_eq!(line(cx).1, f64::from(kept), "the line at {long}");
        let part = |name, cx: &mut VisualTestContext| {
            let part = cx.debug_bounds(name).unwrap();
            let (from, long) = if down {
                (part.top(), part.size.height)
            } else {
                (part.left(), part.size.width)
            };
            (f32::from(from), f32::from(long))
        };
        let (pane, rest) = if last {
            ((long - kept, kept), (0., long - kept))
        } else {
            ((0., kept), (kept, long - kept))
        };
        assert_eq!(part("pane", cx), pane, "the pane at {long}");
        assert_eq!(part("rest", cx), rest, "the rest at {long}");
    }
}

fn keeps_a_split(draw: Draw, more: &'static str, last: bool, down: bool, cx: &mut TestAppContext) {
    let (page, cx) = shown(draw, cx);
    cx.simulate_accessibility_activation();
    keeps_its_pane(200., last, down, cx);
    assert!(said(&page, cx).is_empty());
    for key in ["tab", more, more] {
        press(key, cx);
    }
    keeps_its_pane(232., last, down, cx);
    assert_eq!(said(&page, cx), ["216", "232"]);
    // From 232 to 300 with the pointer.
    let at = |pane: f32| {
        let along = px(if last { 600. - pane } else { pane });
        if down {
            point(px(250.), along)
        } else {
            point(along, px(250.))
        }
    };
    cx.simulate_mouse_down(at(232.), MouseButton::Left, Default::default());
    for pane in [240., 270., 300.] {
        cx.simulate_mouse_move(at(pane), MouseButton::Left, Default::default());
    }
    cx.simulate_mouse_up(at(300.), MouseButton::Left, Default::default());
    cx.run_until_parked();
    assert_eq!(said(&page, cx), ["216", "232", "300"]);
    keeps_its_pane(300., last, down, cx);
    assert_eq!(said(&page, cx).len(), 3);
}

#[gpui_kit::test]
fn the_pane_of_a_split_keeps_its_size(cx: &mut TestAppContext) {
    keeps_a_split(|_, page| wide_panes(page, false, false), "right", false, false, cx);
}

#[gpui_kit::test]
fn the_pane_at_the_end_of_a_split_keeps_its_size(cx: &mut TestAppContext) {
    keeps_a_split(|_, page| wide_panes(page, true, false), "left", true, false, cx);
}

#[gpui_kit::test]
fn the_pane_at_the_top_of_a_split_keeps_its_size(cx: &mut TestAppContext) {
    keeps_a_split(|_, page| wide_panes(page, false, true), "down", false, true, cx);
}

#[gpui_kit::test]
fn the_pane_at_the_foot_of_a_split_keeps_its_size(cx: &mut TestAppContext) {
    keeps_a_split(|_, page| wide_panes(page, true, true), "up", true, true, cx);
}

fn too_small(draw: Draw, last: bool, cx: &mut TestAppContext) {
    let (page, cx) = shown(draw, cx);
    cx.simulate_accessibility_activation();
    keeps_its_pane(200., last, false, cx);
    for long in [250., 120.] {
        cx.simulate_resize(size(px(long), px(500.)));
        cx.run_until_parked();
        // The rest stops at 100, and what is past the edge of the window is cut off.
        for (name, kept) in [("pane", 200.), ("rest", 100.)] {
            assert_eq!(
                cx.debug_bounds(name).unwrap().size.width,
                px(kept),
                "the {name} at {long}"
            );
        }
    }
    keeps_its_pane(200., last, false, cx);
    assert!(said(&page, cx).is_empty());
}

#[gpui_kit::test]
fn a_pane_keeps_its_size_in_a_window_too_small_for_it(cx: &mut TestAppContext) {
    too_small(|_, page| wide_panes(page, false, false), false, cx);
}

#[gpui_kit::test]
fn a_pane_at_the_end_keeps_its_size_in_a_window_too_small_for_it(cx: &mut TestAppContext) {
    too_small(|_, page| wide_panes(page, true, false), true, cx);
}

#[gpui_kit::test]
fn a_split_takes_its_arrows_in_a_page_with_rows(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            keys::over(div().id("rows"), "Rows", None)
                .child(panes(page, false, true))
                .into_any_element()
        },
        cx,
    );
    for key in ["tab", "down", "up"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["216", "200"]);
}

#[gpui_kit::test]
fn tab_reaches_the_line_of_a_split_between_its_panes(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let button = |name: &'static str| {
                let page = page.clone();
                Button::new(name, name).on_click(move |_, _, cx| say(&page, name, cx))
            };
            let sized = page.clone();
            let panes = split("panes", button("list"), button("trip"))
                .on_resize(move |size, _, cx| say(&sized, f32::from(*size).to_string(), cx));
            div().w(px(600.)).h(px(400.)).child(panes).into_any_element()
        },
        cx,
    );
    for key in ["tab", "enter", "tab", "right", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["list", "256", "trip"]);
}

struct Photos {
    focus: FocusHandle,
    picked: Selection,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = (0..4).map(|at| {
            kit::still_row(at)
                .debug_selector(move || format!("photo-{at}"))
                .on_click(cx.listener(move |photos, e: &ClickEvent, _, cx| {
                    photos.picked.click(at, e.modifiers());
                    cx.notify();
                }))
        });
        div()
            .id("photos")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|photos, e: &KeyDownEvent, _, cx| {
                if photos.picked.key_down(e, 4) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .children(rows)
    }
}

#[gpui_kit::test]
fn space_and_shift_with_an_arrow_pick_rows(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let (photos, cx) = cx.add_window_view(|_, cx| Photos {
        focus: cx.focus_handle().tab_index(0).tab_stop(true),
        picked: Selection::default(),
    });
    cx.run_until_parked();
    let picked = |cx: &VisualTestContext| photos.read_with(cx, |p, _| p.picked.iter().collect::<Vec<_>>());
    cx.update(|window, cx| window.focus_next(cx));
    for (key, rows) in [
        ("down", vec![]),
        ("space", vec![1]),
        ("shift-down", vec![1, 2]),
        ("shift-down", vec![1, 2, 3]),
        ("up", vec![1, 2, 3]),
        ("space", vec![1, 3]),
    ] {
        press(key, cx);
        assert_eq!(picked(cx), rows, "{key}");
    }
    // The keys go on from the row that was clicked.
    let first = cx.debug_bounds("photo-0").unwrap().center();
    cx.simulate_click(first, Default::default());
    press("shift-down", cx);
    assert_eq!(picked(cx), [0, 1]);
}

actions!(controls, [PickAll]);

const ALL: &str = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };

// Photos in a dialog, as an app has them that binds ⌘A itself.
struct Album {
    photos: Entity<Photos>,
    all: usize,
    open: bool,
}

impl Render for Album {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = cx.listener(|album, _: &ClickEvent, _, cx| {
            album.open = false;
            cx.notify();
        });
        let focus = self.photos.read(cx).focus.clone();
        div()
            .size_full()
            .on_action(cx.listener(|album, _: &PickAll, _, cx| {
                album.all += 1;
                album.photos.update(cx, |p, _| p.picked.all(4));
            }))
            .children(self.open.then(|| {
                Modal::new("album", "Album", close)
                    .focus(&focus)
                    .child(self.photos.clone())
            }))
    }
}

#[gpui_kit::test]
fn escape_picks_none_before_it_closes_the_dialog(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let (album, cx) = cx.add_window_view(|_, cx| Album {
        photos: cx.new(|cx| Photos {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            picked: Selection::default(),
        }),
        all: 0,
        open: true,
    });
    cx.run_until_parked();
    let state = |cx: &VisualTestContext| album.read_with(cx, |a, cx| (a.photos.read(cx).picked.len(), a.all, a.open));
    press(ALL, cx);
    assert_eq!(state(cx), (4, 0, true));
    press("escape", cx);
    assert_eq!(state(cx), (0, 0, true));
    // A binding of the app comes first.
    cx.update(|_, cx| cx.bind_keys([KeyBinding::new(ALL, PickAll, None)]));
    press(ALL, cx);
    assert_eq!(state(cx), (4, 1, true));
    press("escape", cx);
    assert_eq!(state(cx), (0, 1, true));
    press("escape", cx);
    assert_eq!(state(cx), (0, 1, false));
}

#[gpui_kit::test]
fn tab_reaches_only_the_status_items_that_can_be_pressed(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let item = |name: &'static str| {
                let page = page.clone();
                status_item(name, name, "", &c).on_click(move |_, _, cx| say(&page, name, cx))
            };
            status_bar(&c)
                .child(status_item("saved", "Saved", "check", &c))
                .child(item("sync"))
                .child(status_item("place", "Line 4", "", &c))
                .child(item("zoom"))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for key in ["tab", "enter", "space", "tab", "space"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["sync", "sync", "zoom"]);
    let names = named(cx);
    let buttons: Vec<_> = names.iter().filter(|(role, _)| role == "Button").collect();
    assert_eq!(buttons.len(), 2, "{names:?}");
}

#[gpui_kit::test]
fn a_status_item_says_its_change_only_when_asked(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let c = dark();
            let last = |i: usize, first: &'static str| state.said.get(i).cloned().unwrap_or(first.into());
            status_bar(&c)
                .child(status_item("sync", last(0, "Sending"), "sync", &c).tell())
                .child(
                    status_item("trips", last(1, "2 trips"), "", &c)
                        .on_click(|_, _, _| ())
                        .tell(),
                )
                .child(status_item("clock", format!("14:0{}", state.said.len()), "", &c))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let news = |cx: &mut VisualTestContext| -> Vec<String> {
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        let all = named(cx).into_iter().filter(|(role, _)| role == "Status");
        let mut all: Vec<_> = all.map(|(_, name)| name).collect();
        all.sort();
        all
    };
    assert!(news(cx).is_empty());
    cx.update(|_, cx| say(&page, "Saved", cx));
    assert_eq!(news(cx), ["Saved"]);
    assert!(texts(cx).contains(&"14:01".to_owned()));
    cx.update(|_, cx| say(&page, "3 trips", cx));
    assert_eq!(news(cx), ["3 trips", "Saved"]);
}

// 300 buttons, and then rows with a "Show all" that the arrows reach too.
struct Many {
    focus: FocusHandle,
    rows: &'static [&'static str],
    opened: Vec<String>,
}

impl Render for Many {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = dark();
        let open =
            |name: String| cx.listener(move |many: &mut Self, _: &ClickEvent, _, _| many.opened.push(name.clone()));
        let buttons = (0..300).map(|i| {
            let id = SharedString::from(format!("button {i}"));
            kit::button(id.clone(), id.clone(), &c).on_click(open(id.to_string()))
        });
        let buttons: Vec<_> = buttons.collect();
        let mut rows: Vec<_> = self
            .rows
            .iter()
            .map(|name| kit::stop(kit::row(*name, &c).child(*name).on_click(open((*name).into())), &c, cx))
            .collect();
        if !rows.is_empty() {
            rows.push(kit::stop(
                kit::show_all("all", 40, &c).on_click(open("all".into())),
                &c,
                cx,
            ));
        }
        keys::over(div().id("page").track_focus(&self.focus), "Many", None)
            .children(buttons)
            .children(rows)
    }
}

fn many<'a>(rows: &'static [&'static str], cx: &'a mut TestAppContext) -> (Entity<Many>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| Many {
                focus,
                rows,
                opened: vec![],
            })
        })
    });
    let (handle, many) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (many, cx)
}

#[gpui_kit::test]
fn the_arrows_reach_the_rows_after_many_buttons(cx: &mut TestAppContext) {
    let (many, cx) = many(&["Oslo", "Bergen"], cx);
    for (keys, last) in [
        // From the page itself, and then from one of the buttons.
        ("down", "Oslo"),
        ("shift-tab", "button 299"),
        ("down", "Oslo"),
        ("down", "Bergen"),
        ("down", "all"),
        ("down", "all"),
        // "Show all" is one stop, though it is a row and a button.
        ("tab", "button 0"),
        ("shift-tab", "all"),
        ("up", "Bergen"),
        ("tab", "button 0"),
    ] {
        press(keys, cx);
        press("enter", cx);
        let opened = many.read_with(cx, |m, _| m.opened.last().cloned());
        assert_eq!(opened.as_deref(), Some(last), "{keys}");
    }
}

#[gpui_kit::test]
fn an_arrow_leaves_the_focus_on_a_page_without_rows(cx: &mut TestAppContext) {
    let (many, cx) = many(&[], cx);
    press("down", cx);
    assert!(cx.update(|window, cx| many.read(cx).focus.is_focused(window)));
    for key in ["tab", "tab", "down", "enter"] {
        press(key, cx);
    }
    many.read_with(cx, |m, _| assert_eq!(m.opened, ["button 1"]));
}

// Two parts with names, where only some entries have keys.
fn entries_with_keys(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entry = |name: &'static str, icon: &'static str| {
        let page = page.clone();
        Entry::new(name, icon, move |_, cx| say(&page, name, cx))
    };
    let entries = vec![
        entry("Rename", "edit").keys("f2").group("This trip"),
        entry("Copy link", "copy"),
        entry("Export", "").keys("secondary-e").group("All trips"),
        entry("Delete", "trash").keys("secondary-backspace").danger(),
    ];
    menu::more("more", entries).into_any_element()
}

#[gpui_kit::test]
fn a_menu_tells_its_entries_with_keys_by_their_label(cx: &mut TestAppContext) {
    let (_, cx) = shown(entries_with_keys, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("enter", cx);
    let nodes = nodes(cx);
    let mut entries: Vec<_> = nodes
        .iter()
        .filter(|n| n["aria"]["role"] == "MenuItem")
        .map(|n| n["aria"]["label"].as_str().unwrap_or_default())
        .collect();
    entries.sort_unstable();
    // The names of the groups are no entries.
    assert_eq!(entries, ["Copy link", "Delete", "Export", "Rename"]);
    let keys = if cfg!(target_os = "macos") {
        "Command E"
    } else {
        "Control E"
    };
    let told = |text: &str| nodes.iter().any(|n| n["aria"]["value"] == text);
    assert!(told("F2") && told(keys), "{nodes:?}");
}

#[gpui_kit::test]
fn the_arrows_choose_an_entry_with_keys_and_pass_the_names_of_groups(cx: &mut TestAppContext) {
    let (page, cx) = shown(entries_with_keys, cx);
    for (downs, name) in [(1, "Rename"), (2, "Copy link"), (3, "Export"), (4, "Delete")] {
        // The focus is on the button again after the first.
        if downs == 1 {
            press("tab", cx);
        }
        press("enter", cx);
        for _ in 0..downs {
            press("down", cx);
        }
        press("enter", cx);
        assert_eq!(said(&page, cx).last().map(String::as_str), Some(name));
    }
    // Up from the first entry goes round to the last.
    for key in ["enter", "down", "up", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx).last().map(String::as_str), Some("Delete"));
}

struct Listed {
    page: Entity<Page>,
    draw: fn(&Page, &Entity<Page>, &App) -> AnyElement,
}

impl Render for Listed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        (self.draw)(self.page.read(cx), &self.page, cx)
    }
}

// A page of rows alone in its window, without anything focused at first.
fn listed(
    draw: fn(&Page, &Entity<Page>, &App) -> AnyElement,
    cx: &mut TestAppContext,
) -> (Entity<Page>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |_, cx| {
            let page = cx.new(|cx| Page {
                focus: cx.focus_handle(),
                field: cx.focus_handle(),
                said: vec![],
                picked: None,
                open: false,
                draw: |_, _| div().into_any_element(),
            });
            cx.new(|cx| {
                cx.observe(&page, |_, _, cx| cx.notify()).detach();
                Listed { page, draw }
            })
        })
    });
    let (handle, listed) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    let page = listed.read_with(cx, |l, _| l.page.clone());
    (page, cx)
}

fn sayer(page: &Entity<Page>, word: impl Into<String>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let (page, word) = (page.clone(), word.into());
    move |_, _, cx| say(&page, word.clone(), cx)
}

// A list of rows named by `name` and their numbers. A row in `with` has two buttons.
fn numbered(
    name: &'static str,
    rows: impl IntoIterator<Item = usize>,
    with: &'static [usize],
    page: &Entity<Page>,
    cx: &App,
) -> gpui_kit::Div {
    let c = dark();
    let rows = rows.into_iter().map(|i| {
        let id = SharedString::from(format!("{name} {i}"));
        let button = |what: &str| {
            let id = SharedString::from(format!("{what} {name} {i}"));
            Button::new(id.clone(), id.clone()).on_click(sayer(page, id.to_string()))
        };
        let row = kit::row(id.clone(), &c)
            .child(id.clone())
            .when(with.contains(&i), |d| d.child(button("edit")).child(button("more")))
            .on_click(sayer(page, id.to_string()));
        kit::stop(row, &c, cx)
    });
    let rows: Vec<_> = rows.collect();
    keys::over(div(), name, None).children(rows)
}

// Presses each key and then Enter, which says where the focus is.
fn goes(steps: &[(&'static str, &str)], page: &Entity<Page>, cx: &mut VisualTestContext) {
    for (n, (key, at)) in steps.iter().enumerate() {
        press(key, cx);
        let before = said(page, cx).len();
        press("enter", cx);
        assert_eq!(said(page, cx)[before..], [*at], "{n}: {key}");
    }
}

fn hundred(_: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    div()
        .child(Button::new("before", "Before").on_click(sayer(page, "before")))
        .child(numbered("trip", 0..100, &[], page, cx))
        .child(Button::new("after", "After").on_click(sayer(page, "after")))
        .into_any_element()
}

#[gpui_kit::test]
fn a_list_of_100_rows_is_one_stop_of_tab(cx: &mut TestAppContext) {
    let (page, cx) = listed(hundred, cx);
    goes(
        &[
            ("tab", "before"),
            ("tab", "after"),
            ("tab", "trip 0"),
            ("tab", "before"),
            ("shift-tab", "trip 0"),
            ("shift-tab", "after"),
            ("tab", "trip 0"),
        ],
        &page,
        cx,
    );
    for _ in 0..60 {
        press("down", cx);
    }
    goes(
        &[
            ("up", "trip 59"),
            ("shift-tab", "after"),
            ("tab", "trip 59"),
            ("tab", "before"),
            ("shift-tab", "trip 59"),
        ],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn a_row_that_was_clicked_is_the_stop(cx: &mut TestAppContext) {
    let (page, cx) = listed(hundred, cx);
    cx.simulate_click(point(px(60.), px(150.)), Default::default());
    cx.run_until_parked();
    let row = said(&page, cx).last().unwrap().clone();
    assert!(row.starts_with("trip "), "{row}");
    assert_ne!(row, "trip 0");
    goes(
        &[
            ("tab", "before"),
            ("shift-tab", &row),
            ("shift-tab", "after"),
            ("tab", &row),
        ],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn tab_passes_from_one_list_to_the_other(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            div()
                .child(numbered("trip", 0..5, &[], page, cx))
                .child(numbered("hotel", 0..5, &[], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "trip 0"),
            ("down", "trip 1"),
            ("tab", "hotel 0"),
            ("down", "hotel 1"),
            ("down", "hotel 2"),
            ("shift-tab", "trip 1"),
            ("tab", "hotel 2"),
            // The arrows stay in their list.
            ("up", "hotel 1"),
            ("up", "hotel 0"),
            ("up", "hotel 0"),
            ("shift-tab", "trip 1"),
        ],
        &page,
        cx,
    );
    for _ in 0..6 {
        press("down", cx);
    }
    goes(&[("down", "trip 4"), ("tab", "hotel 0")], &page, cx);
}

#[gpui_kit::test]
fn tab_finds_a_list_whose_stop_was_filtered_out(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let rows = (0..10).filter(|i| !state.open || i % 4 == 1);
            div()
                .child(Button::new("filter", "Filter").on_click({
                    let page = page.clone();
                    move |_, _, cx| {
                        page.update(cx, |p, _| p.open = !p.open);
                        say(&page, "filter", cx);
                    }
                }))
                .child(numbered("trip", rows, &[], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "filter"),
            ("tab", "trip 1"),
            ("down", "trip 5"),
            ("shift-tab", "filter"),
        ],
        &page,
        cx,
    );
    // Without the filter 5 is still the row that was left. 6 is not in the filtered list.
    goes(
        &[
            ("tab", "trip 5"),
            ("down", "trip 6"),
            ("shift-tab", "filter"),
            ("tab", "trip 5"),
            ("down", "trip 9"),
            ("shift-tab", "filter"),
            ("tab", "trip 9"),
        ],
        &page,
        cx,
    );
    // The focused row goes, and the next one has the focus at once.
    press("up", cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    enter("trip 9", &page, cx);
    goes(&[("tab", "filter")], &page, cx);
}

#[gpui_kit::test]
fn tab_goes_from_a_row_to_its_own_buttons(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            div()
                .child(Button::new("before", "Before").on_click(sayer(page, "before")))
                .child(numbered("trip", 0..5, &[0, 2, 3], page, cx))
                .child(numbered("hotel", 0..3, &[0, 1, 2], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "before"),
            ("tab", "trip 0"),
            ("tab", "edit trip 0"),
            ("tab", "more trip 0"),
            ("tab", "hotel 0"),
            ("shift-tab", "trip 0"),
            ("down", "trip 1"),
            // No buttons in this one.
            ("tab", "hotel 0"),
            ("shift-tab", "trip 1"),
            ("down", "trip 2"),
            ("tab", "edit trip 2"),
            ("tab", "more trip 2"),
            ("shift-tab", "edit trip 2"),
            ("shift-tab", "trip 2"),
            ("shift-tab", "before"),
            // Backwards from the first control of the window, past the buttons in the last list.
            ("shift-tab", "hotel 0"),
            ("shift-tab", "trip 2"),
            ("tab", "edit trip 2"),
            // From a button the arrows go on to the rows beside its own.
            ("down", "trip 3"),
            ("tab", "edit trip 3"),
            ("up", "trip 2"),
        ],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn tab_reaches_the_menu_button_of_the_row_it_is_on(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let c = dark();
            let rows = ["Oslo", "Bergen", "Molde"].map(|name| {
                let to = page.clone();
                let entry = Entry::new("Rename", "edit", move |_, cx| say(&to, format!("rename {name}"), cx));
                let row = kit::row(name, &c)
                    .child(name)
                    .child(menu::button(name, Rc::new(vec![entry])).of(name))
                    .on_click(sayer(page, name));
                kit::stop(row, &c, cx)
            });
            div()
                .child(keys::over(div(), "Trips", None).children(rows))
                .child(Button::new("after", "After").on_click(sayer(page, "after")))
                .into_any_element()
        },
        cx,
    );
    cx.update(|window, _| window.activate_window());
    goes(&[("tab", "after"), ("tab", "Oslo"), ("down", "Bergen")], &page, cx);
    for key in ["tab", "enter", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx).last().map(String::as_str), Some("rename Bergen"));
    // The focus is on the button again, and goes on from there.
    goes(&[("tab", "after"), ("shift-tab", "Bergen")], &page, cx);
}

#[gpui_kit::test]
fn tab_stays_in_a_dialog_with_a_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let list = numbered("trip", 0..4, &[1, 3], page, cx);
            div()
                .child(Button::new("behind", "Behind").on_click(sayer(page, "behind")))
                .when(state.open, |d| {
                    let save = Button::new("save", "Save").on_click(sayer(page, "save"));
                    d.child(Modal::new("pick", "Pick a trip", |_, _, _| {}).child(list).button(save))
                })
                .into_any_element()
        },
        cx,
    );
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    press("down", cx);
    let mut seen = vec![];
    for key in [
        "tab",
        "tab",
        "tab",
        "tab",
        "tab",
        "tab",
        "shift-tab",
        "shift-tab",
        "shift-tab",
    ] {
        press(key, cx);
        press("enter", cx);
        seen.extend(said(&page, cx).last().cloned());
    }
    assert!(
        seen.contains(&"trip 0".to_owned()) && seen.contains(&"save".to_owned()),
        "{seen:?}"
    );
    let outside = |at: &String| at == "behind" || at.starts_with("edit") || at.starts_with("more");
    assert!(!seen.iter().any(outside), "{seen:?}");
}

#[gpui_kit::test]
fn rows_without_arrows_stay_stops_of_their_own(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let c = dark();
            let rows = ["Oslo", "Bergen"].map(|name| {
                let row = kit::row(name, &c).child(name).on_click(sayer(page, name));
                kit::stop(row, &c, cx)
            });
            div()
                .children(rows)
                .child(numbered("hotel", 0..3, &[], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[("tab", "Oslo"), ("tab", "Bergen"), ("tab", "hotel 0"), ("tab", "Oslo")],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn tab_enters_a_sidebar_at_its_open_page(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let item = |name: &'static str| {
                SideItem::new(name, name)
                    .on(name == "Bills")
                    .on_click(sayer(page, name))
            };
            div()
                .flex()
                .child(Sidebar::new("pages", "Pages").group("Plan", ["Trips", "Map", "Bills", "Notes"].map(item)))
                .child(numbered("hotel", 0..3, &[], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "Bills"),
            ("tab", "hotel 0"),
            ("shift-tab", "Bills"),
            ("up", "Map"),
            ("tab", "hotel 0"),
            ("shift-tab", "Map"),
        ],
        &page,
        cx,
    );
}

struct Long {
    focus: FocusHandle,
    rows: in_view::LongList,
    opened: Vec<String>,
}

impl Render for Long {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.rows.set((0..200).map(|i| (i.to_string(), None)).collect(), None);
        let long = cx.entity();
        let rows = self.rows.view(move |i, _, cx| {
            let long = long.clone();
            let open = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                long.update(cx, |long, _| long.opened.push(i.to_string()));
            };
            let c = dark();
            kit::stop(kit::row(i, &c).child(i.to_string()).on_click(open), &c, cx).into_any_element()
        });
        keys::over(div().id("page").track_focus(&self.focus), "Long", None)
            .h(px(400.))
            .child(rows)
    }
}

fn long(cx: &mut TestAppContext) -> (Entity<Long>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| Long {
                focus,
                rows: in_view::LongList::default(),
                opened: vec![],
            })
        })
    });
    let (handle, long) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (long, cx)
}

// The row that Enter opens.
fn opened(long: &Entity<Long>, cx: &mut VisualTestContext) -> usize {
    press("enter", cx);
    let last = long.read_with(cx, |l, _| l.opened.last().cloned());
    last.unwrap().parse().unwrap()
}

#[gpui_kit::test]
fn tab_finds_a_long_list_that_scrolled_its_stop_away(cx: &mut TestAppContext) {
    let (long, cx) = long(cx);
    for key in ["tab", "down", "down"] {
        press(key, cx);
    }
    assert_eq!(opened(&long, cx), 2);
    let scroll = |row: usize, cx: &mut VisualTestContext| {
        long.update(cx, |l, cx| {
            l.rows.put(in_view::Top {
                row,
                ..Default::default()
            });
            cx.notify();
        });
        cx.run_until_parked();
    };
    scroll(120, cx);
    press("tab", cx);
    let there = opened(&long, cx);
    assert!((110..150).contains(&there), "{there}");
    press("down", cx);
    assert_eq!(opened(&long, cx), there + 1);
    // Up to the rows it had first, where the row that was left takes the stop again.
    scroll(0, cx);
    press("tab", cx);
    assert_eq!(opened(&long, cx), 2);
}

// The rows of `kept_rows`, by their numbers.
fn keep(rows: impl IntoIterator<Item = usize>, page: &Entity<Page>, cx: &mut VisualTestContext) {
    let rows: Vec<_> = rows.into_iter().map(|i| i.to_string()).collect();
    page.update(cx, |p, cx| {
        p.picked = Some(rows.join(" "));
        cx.notify();
    });
    cx.run_until_parked();
}

fn kept_rows(state: &Page, first: usize) -> Vec<usize> {
    match &state.picked {
        Some(rows) => rows.split_whitespace().map(|i| i.parse().unwrap()).collect(),
        None => (0..first).collect(),
    }
}

// Five rows with two buttons each, between two other buttons. `open` takes them away.
fn shrinking(state: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let rows = kept_rows(state, 5);
    div()
        .child(Button::new("before", "Before").on_click(sayer(page, "before")))
        .when(!state.open, |d| {
            d.child(numbered("trip", rows, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], page, cx))
        })
        .child(Button::new("after", "After").on_click(sayer(page, "after")))
        .into_any_element()
}

// Before the next window, whose rows have the same ids.
fn close(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.remove_window());
    cx.run_until_parked();
}

fn enter(at: &str, page: &Entity<Page>, cx: &mut VisualTestContext) {
    let before = said(page, cx).len();
    press("enter", cx);
    assert_eq!(said(page, cx)[before..], [at]);
}

#[gpui_kit::test]
fn the_next_row_gets_the_focus_of_a_row_that_goes(cx: &mut TestAppContext) {
    // The row that goes, the one that gets the focus, and the ones above and below it.
    for (gone, to, up, down) in [(0, 1, 1, 2), (2, 3, 1, 4), (4, 3, 2, 3)] {
        for button in [false, true] {
            for (key, at) in [
                (None, format!("trip {to}")),
                (Some("up"), format!("trip {up}")),
                (Some("down"), format!("trip {down}")),
                (Some("home"), format!("trip {}", usize::from(gone == 0))),
                (Some("end"), format!("trip {}", if gone == 4 { 3 } else { 4 })),
                (Some("tab"), format!("edit trip {to}")),
                (Some("shift-tab"), "after".to_owned()),
            ] {
                let (page, cx) = listed(shrinking, cx);
                goes(&[("tab", "before"), ("tab", "after"), ("tab", "trip 0")], &page, cx);
                for _ in 0..gone {
                    press("down", cx);
                }
                if button {
                    goes(&[("tab", &format!("edit trip {gone}"))], &page, cx);
                }
                keep((0..5).filter(|i| *i != gone), &page, cx);
                match key {
                    Some(key) => goes(&[(key, &at)], &page, cx),
                    None => enter(&at, &page, cx),
                }
                close(cx);
            }
        }
    }
}

#[gpui_kit::test]
fn tab_works_after_the_only_row_goes(cx: &mut TestAppContext) {
    for button in [false, true] {
        let (page, cx) = listed(shrinking, cx);
        keep([0], &page, cx);
        goes(&[("tab", "before"), ("shift-tab", "trip 0")], &page, cx);
        if button {
            goes(&[("tab", "edit trip 0")], &page, cx);
        }
        keep([], &page, cx);
        goes(&[("tab", "before"), ("tab", "after")], &page, cx);
        // Rows that come later leave the focus.
        keep([3, 4], &page, cx);
        enter("after", &page, cx);
        goes(&[("tab", "trip 3"), ("down", "trip 4")], &page, cx);
        close(cx);
    }
}

#[gpui_kit::test]
fn a_filter_gives_the_focus_to_a_row_that_is_left(cx: &mut TestAppContext) {
    // Some that were there, a new one in its place, and only others.
    for (left, to) in [
        (vec![0, 4], 4),
        (vec![0, 1], 1),
        (vec![0, 1, 7, 3], 7),
        (vec![5, 6, 7, 8], 7),
        (vec![8, 9], 9),
    ] {
        let (page, cx) = listed(shrinking, cx);
        goes(
            &[
                ("tab", "before"),
                ("shift-tab", "trip 0"),
                ("down", "trip 1"),
                ("down", "trip 2"),
            ],
            &page,
            cx,
        );
        keep(left.clone(), &page, cx);
        enter(&format!("trip {to}"), &page, cx);
        goes(
            &[
                ("tab", &format!("edit trip {to}")),
                ("home", &format!("trip {}", left[0])),
            ],
            &page,
            cx,
        );
        close(cx);
    }
}

#[gpui_kit::test]
fn a_row_that_goes_without_the_focus_moves_nothing(cx: &mut TestAppContext) {
    let (page, cx) = listed(shrinking, cx);
    keep(0..4, &page, cx);
    assert!(focus_now(cx).is_none());
    goes(&[("tab", "before")], &page, cx);
    keep(1..4, &page, cx);
    enter("before", &page, cx);
    goes(&[("shift-tab", "trip 1"), ("down", "trip 2")], &page, cx);
    keep([2, 3], &page, cx);
    enter("trip 2", &page, cx);
    goes(&[("tab", "edit trip 2")], &page, cx);
    keep([2], &page, cx);
    enter("edit trip 2", &page, cx);
}

#[gpui_kit::test]
fn an_app_that_moves_the_focus_as_a_row_goes_keeps_it_there(cx: &mut TestAppContext) {
    let start = |cx: &mut VisualTestContext, page: &Entity<Page>| {
        goes(
            &[("tab", "before"), ("shift-tab", "trip 0"), ("down", "trip 1")],
            page,
            cx,
        );
    };
    // To a row that shows, and to one that shows only in the next frame.
    for to in [4, 7] {
        let (page, cx) = listed(shrinking, cx);
        start(cx, &page);
        cx.update(|window, cx| {
            keys::go(
                SharedString::from(format!("trip {to}")),
                &ScrollHandle::new(),
                window,
                cx,
            );
            page.update(cx, |p, cx| {
                p.picked = Some("0 2 3 4 7".into());
                cx.notify();
            });
        });
        cx.run_until_parked();
        enter(&format!("trip {to}"), &page, cx);
        close(cx);
    }
    // To nothing.
    let (page, cx) = listed(shrinking, cx);
    start(cx, &page);
    cx.update(|window, cx| window.blur(cx));
    keep([0, 2, 3], &page, cx);
    assert!(focus_now(cx).is_none());
}

#[gpui_kit::test]
fn a_page_that_opens_an_item_finds_its_row_again(cx: &mut TestAppContext) {
    let (page, cx) = listed(shrinking, cx);
    goes(
        &[("tab", "before"), ("shift-tab", "trip 0"), ("down", "trip 1")],
        &page,
        cx,
    );
    let row = focus_now(cx);
    let open = |open: bool, cx: &mut VisualTestContext| {
        page.update(cx, |p, cx| {
            p.open = open;
            cx.notify();
        });
        cx.run_until_parked();
    };
    cx.update(|window, cx| keys::leave("trip", window, cx));
    open(true, cx);
    assert_eq!(focus_now(cx), row);
    goes(&[("tab", "before")], &page, cx);
    cx.update(|window, cx| keys::again("trip", window, cx));
    open(false, cx);
    assert_eq!(focus_now(cx), row);
    enter("trip 1", &page, cx);
}

#[gpui_kit::test]
fn a_list_that_closes_gives_its_focus_to_no_other_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let list = |from: usize| {
                let c = dark();
                let rows = [from, from + 1].map(|i| {
                    let row = kit::row(i, &c)
                        .child(i.to_string())
                        .on_click(sayer(page, i.to_string()));
                    kit::stop(row, &c, cx)
                });
                keys::over(div(), "Trips", None).children(rows)
            };
            div()
                .when(!state.open, |d| d.child(list(0)))
                .child(list(10))
                .into_any_element()
        },
        cx,
    );
    goes(&[("tab", "0"), ("down", "1")], &page, cx);
    let row = focus_now(cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(focus_now(cx), row);
}

#[gpui_kit::test]
fn the_menu_of_a_row_can_remove_it(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let c = dark();
            let all = kept_rows(state, 4);
            let rows: Vec<_> = all
                .iter()
                .map(|&i| {
                    let name = format!("trip {i}");
                    let (to, left) = (page.clone(), all.iter().filter(|n| **n != i));
                    let left: Vec<_> = left.map(ToString::to_string).collect();
                    let entry = Entry::new("Archive", "archive", move |_, cx| {
                        to.update(cx, |p, cx| {
                            p.picked = Some(left.join(" "));
                            cx.notify();
                        });
                    });
                    let row = kit::row(SharedString::from(name.clone()), &c)
                        .child(menu::button(&name, Rc::new(vec![entry])).of(name.clone()))
                        .on_click(sayer(page, name));
                    kit::stop(row, &c, cx)
                })
                .collect();
            keys::over(div(), "Trips", None).children(rows).into_any_element()
        },
        cx,
    );
    cx.update(|window, _| window.activate_window());
    goes(&[("tab", "trip 0"), ("down", "trip 1")], &page, cx);
    for key in ["tab", "enter", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(page.read_with(cx, |p, _| p.picked.clone()).as_deref(), Some("0 2 3"));
    enter("trip 2", &page, cx);
    goes(&[("up", "trip 0")], &page, cx);
}

thread_local! {
    static LONG_ROWS: in_view::LongList = in_view::LongList::default();
    static TABLE_SCROLL: ScrollHandle = ScrollHandle::new();
}

fn long_trip(i: usize, page: &Entity<Page>, cx: &App) -> kit::Stop {
    let c = dark();
    let id = SharedString::from(format!("trip {i}"));
    kit::stop(kit::row(id.clone(), &c).on_click(sayer(page, id.to_string())), &c, cx)
}

fn long_table(state: &Page, page: &Entity<Page>, _: &App) -> AnyElement {
    trips_table(500, state, page)
}

fn trips_table(n: usize, state: &Page, page: &Entity<Page>) -> AnyElement {
    const COLUMNS: &[Column] = &[Column::first("Trip", "")];
    let (rows, to) = (kept_rows(state, n), page.clone());
    let n = rows.len();
    let row = move |i: usize, _: &mut Window, cx: &mut App| Row {
        frame: long_trip(rows[i], &to, cx),
        cells: vec![div().child(rows[i].to_string()).into_any_element()],
    };
    let trips = table::table("trips", COLUMNS, Sort::up(""), |_, _, _| {}, n, row);
    let scroll = TABLE_SCROLL.with(Clone::clone);
    let rows = kit::page("rows", div().child(trips)).track_scroll(&scroll);
    div()
        .size_full()
        .child(keys::over(rows, "Rows", Some(&scroll)))
        .into_any_element()
}

fn long_rows(state: &Page, page: &Entity<Page>, _: &App) -> AnyElement {
    let (rows, to) = (kept_rows(state, 500), page.clone());
    let list = LONG_ROWS.with(|list| {
        list.set(rows.iter().map(|i| (i.to_string(), None)).collect(), None);
        list.view(move |i, _, cx| long_trip(rows[i], &to, cx).h(px(40.)).into_any_element())
    });
    keys::over(div().id("page"), "Rows", None)
        .h(px(400.))
        .child(list)
        .into_any_element()
}

fn scroll_long(row: usize, page: &Entity<Page>, cx: &mut VisualTestContext) {
    LONG_ROWS.with(|list| {
        list.put(in_view::Top {
            row,
            ..Default::default()
        });
    });
    TABLE_SCROLL.with(|scroll| scroll.set_offset(point(px(0.), px(-53.) * row as f32)));
    page.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_row_that_scrolled_out_of_view_keeps_the_focus(cx: &mut TestAppContext) {
    for draw in [long_table, long_rows] {
        let (page, cx) = listed(draw, cx);
        scroll_long(0, &page, cx);
        goes(&[("tab", "trip 0"), ("down", "trip 1"), ("down", "trip 2")], &page, cx);
        let row = focus_now(cx);
        // By one row more each time, until it is far away, and then back.
        for to in (1..12).chain([200, 480, 5, 0]) {
            scroll_long(to, &page, cx);
            assert_eq!(focus_now(cx), row, "{to}");
        }
        enter("trip 2", &page, cx);
        // Also when others go or come in the same frame.
        for rows in [0..450, 0..500] {
            page.update(cx, |p, _| {
                p.picked = Some(rows.map(|i| i.to_string()).collect::<Vec<_>>().join(" "));
            });
            scroll_long(200, &page, cx);
            assert_eq!(focus_now(cx), row);
            scroll_long(0, &page, cx);
            enter("trip 2", &page, cx);
        }
        // Every second row, so that the row is further up than what shows.
        for _ in 0..38 {
            press("down", cx);
        }
        enter("trip 40", &page, cx);
        let row = focus_now(cx);
        keep((0..500).filter(|i| i % 2 == 0), &page, cx);
        assert_eq!(focus_now(cx), row);
        // Sorted the other way round.
        keep((0..250).rev(), &page, cx);
        assert_eq!(focus_now(cx), row);
        close(cx);
    }
}

#[gpui_kit::test]
fn the_arrows_go_on_past_the_4300th_row_of_a_table(cx: &mut TestAppContext) {
    let (page, cx) = listed(|state, page, _| trips_table(5000, state, page), cx);
    scroll_long(0, &page, cx);
    goes(&[("tab", "trip 0")], &page, cx);
    for row in 1..4400 {
        press("down", cx);
        enter(&format!("trip {row}"), &page, cx);
    }
    goes(
        &[("up", "trip 4398"), ("home", "trip 0"), ("end", "trip 4999")],
        &page,
        cx,
    );
}

// The row "own" unless `open`, and 100 others in a list of their own from the number in `picked` on.
fn passing(state: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let from = kept_rows(state, 1)[0];
    let c = dark();
    let own = ["first", "own"].map(|name| kit::stop(kit::row(name, &c).on_click(sayer(page, name)), &c, cx));
    let own = keys::over(div(), "Own", None).children(own);
    div()
        .when(!state.open, |d| d.child(own))
        .child(numbered("trip", from..from + 100, &[], page, cx))
        .into_any_element()
}

fn pass_10_000(page: &Entity<Page>, cx: &mut VisualTestContext) {
    let from = page.read_with(cx, |p, _| kept_rows(p, 1)[0]);
    for n in 1..=100 {
        keep([from + n * 100], page, cx);
    }
}

fn open_page(open: bool, page: &Entity<Page>, cx: &mut VisualTestContext) {
    page.update(cx, |p, cx| {
        p.open = open;
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_row_keeps_the_focus_while_10_000_others_come_and_go(cx: &mut TestAppContext) {
    let (page, cx) = listed(passing, cx);
    goes(&[("tab", "first"), ("down", "own")], &page, cx);
    let row = focus_now(cx);
    pass_10_000(&page, cx);
    assert_eq!(focus_now(cx), row);
    enter("own", &page, cx);
    goes(&[("up", "first"), ("down", "own")], &page, cx);

    // Also while it is not drawn.
    cx.update(|window, cx| keys::leave("Own", window, cx));
    open_page(true, &page, cx);
    pass_10_000(&page, cx);
    assert_eq!(focus_now(cx), row);

    // And with the focus somewhere else.
    cx.update(|window, cx| window.blur(cx));
    goes(&[("tab", "trip 20000")], &page, cx);
    pass_10_000(&page, cx);
    cx.update(|window, cx| keys::again("Own", window, cx));
    open_page(false, &page, cx);
    assert_eq!(focus_now(cx), row);
    enter("own", &page, cx);
}

#[gpui_kit::test]
fn a_dialog_gives_the_focus_back_to_a_row_after_10_000_others(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let to = page.clone();
            let close = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                to.update(cx, |p, cx| {
                    p.open = false;
                    cx.notify();
                });
            };
            div()
                .child(passing(state, page, cx))
                .when(state.open, |d| d.child(Modal::new("trip", "New trip", close)))
                .into_any_element()
        },
        cx,
    );
    goes(&[("tab", "first"), ("down", "own")], &page, cx);
    let row = focus_now(cx);
    open_page(true, &page, cx);
    assert_ne!(focus_now(cx), row);
    pass_10_000(&page, cx);
    press("escape", cx);
    assert!(!page.read_with(cx, |p, _| p.open));
    assert_eq!(focus_now(cx), row);
    enter("own", &page, cx);
}

#[gpui_kit::test]
fn tab_finds_the_row_it_left_after_many_others(cx: &mut TestAppContext) {
    let (page, cx) = listed(passing, cx);
    goes(&[("tab", "first"), ("down", "own"), ("tab", "trip 0")], &page, cx);
    open_page(true, &page, cx);
    // Each of these has the focus once.
    for n in 1..=3000 {
        keep([n * 100], &page, cx);
    }
    open_page(false, &page, cx);
    goes(&[("shift-tab", "own")], &page, cx);
}

#[gpui_kit::test]
fn the_next_row_of_a_long_list_gets_the_focus(cx: &mut TestAppContext) {
    for draw in [long_table, long_rows] {
        let (page, cx) = listed(draw, cx);
        scroll_long(0, &page, cx);
        goes(&[("tab", "trip 0")], &page, cx);
        keep(1..500, &page, cx);
        enter("trip 1", &page, cx);
        goes(&[("down", "trip 2"), ("down", "trip 3")], &page, cx);
        keep((1..500).filter(|i| *i != 3), &page, cx);
        enter("trip 4", &page, cx);
        goes(&[("up", "trip 2"), ("end", "trip 499")], &page, cx);
        keep((1..499).filter(|i| *i != 3), &page, cx);
        enter("trip 498", &page, cx);
        goes(&[("up", "trip 497")], &page, cx);
        // All that is left shows.
        keep([1, 2, 5], &page, cx);
        enter("trip 5", &page, cx);
        goes(&[("up", "trip 2")], &page, cx);
        keep([7, 8, 9], &page, cx);
        enter("trip 8", &page, cx);
        close(cx);
    }
}

// Days of one trip each. All rows of a day always show, but not all days.
fn long_days(state: &Page, page: &Entity<Page>, _: &App) -> AnyElement {
    let (rows, to) = (kept_rows(state, 100), page.clone());
    let days = vec![px(40.); rows.len()];
    let blocks = in_view::blocks_in_view(days, px(20.), move |day, _, _| {
        let (trip, to) = (rows[day], to.clone());
        let row = move |_, _: &mut Window, cx: &mut App| long_trip(trip, &to, cx).h(px(40.)).into_any_element();
        in_view::rows_in_view(1, px(40.), row).into_any_element()
    });
    let scroll = TABLE_SCROLL.with(Clone::clone);
    let rows = kit::page("rows", div().child(blocks)).track_scroll(&scroll).h(px(500.));
    keys::over(rows, "Rows", Some(&scroll)).into_any_element()
}

#[gpui_kit::test]
fn a_row_in_a_group_that_scrolled_out_of_view_keeps_the_focus(cx: &mut TestAppContext) {
    let (page, cx) = listed(long_days, cx);
    scroll_long(0, &page, cx);
    goes(&[("tab", "trip 0"), ("down", "trip 1")], &page, cx);
    let row = focus_now(cx);
    for to in [4, 8, 9, 12, 16, 40] {
        scroll_long(to, &page, cx);
        assert_eq!(focus_now(cx), row, "{to}");
    }
    scroll_long(0, &page, cx);
    enter("trip 1", &page, cx);
}

#[gpui_kit::test]
fn a_question_can_remove_the_row_it_came_from(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let ask = |open: bool, gone: bool| {
                let page = page.clone();
                move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                    page.update(cx, |p, cx| {
                        p.open = open;
                        if gone {
                            p.picked = Some("0 2 3".into());
                        }
                        cx.notify();
                    });
                }
            };
            let c = dark();
            let rows: Vec<_> = kept_rows(state, 4)
                .into_iter()
                .map(|i| {
                    let name = SharedString::from(format!("trip {i}"));
                    let row = kit::row(name.clone(), &c)
                        .child(Button::new(("delete", i), "Delete").on_click(ask(true, false)))
                        .on_click(sayer(page, name.to_string()));
                    kit::stop(row, &c, cx)
                })
                .collect();
            div()
                .child(keys::over(div(), "Trips", None).children(rows))
                .when(state.open, |d| {
                    d.child(kit::dialog(
                        "delete",
                        "Delete this trip?",
                        "It goes.",
                        "Delete trip",
                        ask(false, true),
                        ask(false, false),
                    ))
                })
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    goes(&[("tab", "trip 0"), ("down", "trip 1")], &page, cx);
    for key in ["tab", "enter", "tab"] {
        press(key, cx);
    }
    while focused_name(cx) != "Delete trip" {
        press("tab", cx);
    }
    press("enter", cx);
    assert!(!page.read_with(cx, |p, _| p.open));
    enter("trip 2", &page, cx);
}

#[gpui_kit::test]
fn home_and_end_go_to_the_ends_of_a_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let heard = page.clone();
            div()
                .on_key_down(move |e, _, cx| {
                    if ["home", "end"].contains(&e.keystroke.key.as_str()) {
                        say(&heard, format!("page {}", e.keystroke.key), cx);
                    }
                })
                .child(Button::new("before", "Before").on_click(sayer(page, "before")))
                .child(numbered("trip", 0..100, &[1], page, cx))
                .child(numbered("hotel", 0..5, &[], page, cx))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "before"),
            ("tab", "trip 0"),
            ("end", "trip 99"),
            ("end", "trip 99"),
            ("up", "trip 98"),
            // The stop of Tab went along, and the other list has its own.
            ("tab", "hotel 0"),
            ("end", "hotel 4"),
            ("shift-tab", "trip 98"),
            ("home", "trip 0"),
            ("tab", "hotel 4"),
            ("home", "hotel 0"),
            ("shift-tab", "trip 0"),
            ("down", "trip 1"),
            // From a button in a row too.
            ("tab", "edit trip 1"),
            ("end", "trip 99"),
            ("shift-end", "trip 99"),
            ("shift-tab", "before"),
        ],
        &page,
        cx,
    );
    let heard = said(&page, cx).into_iter().filter(|s| s.starts_with("page"));
    assert_eq!(heard.collect::<Vec<_>>(), ["page end"]);
    // Outside the rows the keys are the page's.
    press("home", cx);
    assert_eq!(said(&page, cx).last().map(String::as_str), Some("page home"));
    goes(&[("shift-home", "before")], &page, cx);
}

#[gpui_kit::test]
fn home_and_end_go_to_the_ends_of_a_table_that_draws_only_what_shows(cx: &mut TestAppContext) {
    thread_local! {
        static SCROLL: ScrollHandle = ScrollHandle::new();
    }
    let (page, cx) = listed(
        |_, page, _| {
            const COLUMNS: &[Column] = &[Column::first("Trip", "")];
            let scroll = SCROLL.with(Clone::clone);
            let to = page.clone();
            let trips = table::table(
                "trips",
                COLUMNS,
                Sort::up(""),
                |_, _, _| {},
                500,
                move |i, _, cx| {
                    let c = dark();
                    let row = kit::row(i, &c).on_click(sayer(&to, format!("trip {i}")));
                    Row {
                        frame: kit::stop(row, &c, cx),
                        cells: vec![div().child(format!("Trip {i}")).into_any_element()],
                    }
                },
            );
            // What comes after is higher than the window, so the end of the page is not the end of the table.
            let column = div().child(trips).child(div().h(px(3000.)));
            let rows = kit::page("rows", column).track_scroll(&scroll);
            div()
                .size_full()
                .child(keys::over(rows, "Rows", Some(&scroll)))
                .into_any_element()
        },
        cx,
    );
    let view = cx.update(|window, _| window.viewport_size().height);
    let y = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.render_frame(cx));
        SCROLL.with(ScrollHandle::offset).y
    };
    goes(&[("tab", "trip 0"), ("end", "trip 499")], &page, cx);
    let at_end = y(cx);
    let rows_h = in_view::list_height(500, px(52.));
    assert!(at_end < view - rows_h && at_end > view - rows_h - px(80.), "{at_end}");
    goes(
        &[("up", "trip 498"), ("down", "trip 499"), ("home", "trip 0")],
        &page,
        cx,
    );
    assert!(y(cx) > px(-60.), "{}", y(cx));
    goes(
        &[("down", "trip 1"), ("end", "trip 499"), ("tab", "trip 499")],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn home_and_end_go_to_the_ends_of_a_long_list(cx: &mut TestAppContext) {
    let (long, cx) = long(cx);
    for (key, row) in [
        ("tab", 0),
        ("end", 199),
        ("end", 199),
        ("up", 198),
        ("tab", 198),
        ("home", 0),
        ("down", 1),
        ("end", 199),
        ("home", 0),
    ] {
        press(key, cx);
        assert_eq!(opened(&long, cx), row, "{key}");
        let top = long.read_with(cx, |l, _| l.rows.at().row);
        assert!(if row < 100 { top == 0 } else { top > 150 }, "{key}: {top}");
    }
}

struct Fields {
    words: [Entity<InputState>; 2],
    picked: usize,
}

impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = dark();
        let row = |name: &'static str| kit::row(name, &c).aria_label(name);
        let pick = cx.listener(|fields: &mut Self, to: &usize, _, cx| {
            fields.picked = *to;
            cx.notify();
        });
        let tools = toolbar("tools", "Tools", &c)
            .child(Button::new("undo", "Undo"))
            .child(Button::new("pin", "Pin"));
        let rows = [
            row("Oslo"),
            row("Bergen").child(Field::text("Name", &self.words[1])),
            row("Molde").child(Choices::segments("how", "How", ["Day", "Week", "Year"], self.picked).on_pick(pick)),
            row("Bodø").child(tools),
            row("Hamar"),
        ];
        let rows = rows.map(|row| kit::stop(row, &c, cx));
        keys::over(div().id("page"), "Fields", None)
            .child(Field::text("Search", &self.words[0]))
            .children(rows)
    }
}

#[gpui_kit::test]
fn a_control_in_a_page_with_rows_keeps_home_and_end(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let words = [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx).default_value("snow")));
            cx.new(|_| Fields { words, picked: 1 })
        })
    });
    let (handle, fields) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    // One in the page and one in a row.
    for i in 0..2 {
        let words = fields.read_with(cx, |f, _| f.words[i].clone());
        cx.update(|window, cx| words.update(cx, |w, cx| w.focus(window, cx)));
        cx.run_until_parked();
        // Twice, as the second has nowhere to go.
        for (key, at) in [("end", 4), ("end", 4), ("home", 0), ("home", 0)] {
            press(key, cx);
            assert_eq!(words.read_with(cx, |w, _| w.cursor()), at, "{i}: {key}");
            assert!(
                cx.update(|window, cx| words.focus_handle(cx).is_focused(window)),
                "{i}: {key}"
            );
        }
    }
    press("down", cx);
    assert_eq!(focused_name(cx), "Molde");
    press("tab", cx);
    for (key, at) in [("end", 2), ("home", 0)] {
        press(key, cx);
        assert_eq!(focused_name(cx), "How", "{key}");
        assert_eq!(fields.read_with(cx, |f, _| f.picked), at, "{key}");
    }
    press("down", cx);
    press("tab", cx);
    for (key, name) in [("end", "Pin"), ("home", "Undo")] {
        press(key, cx);
        assert_eq!(focused_name(cx), name, "{key}");
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Page,
    Held,
    Rows,
    Dialog,
    Side,
}

// A control, and what shows of the area around it.
type Stand = (Bounds<Pixels>, Bounds<Pixels>);

// More controls than a window has room for, each in a part that tells where it stands and what shows of the area around.
struct Tall {
    place: Place,
    parts: Vec<(FocusHandle, Entity<InputState>)>,
    drawn: Rc<RefCell<Vec<Option<Stand>>>>,
    scroll: Option<ScrollHandle>,
    rows: in_view::LongList,
    pressed: Rc<RefCell<Vec<usize>>>,
}

const TALL: usize = 60;

fn part(
    i: usize,
    (focus, words): &(FocusHandle, Entity<InputState>),
    drawn: &Rc<RefCell<Vec<Option<Stand>>>>,
    pressed: &Rc<RefCell<Vec<usize>>>,
) -> AnyElement {
    let (drawn, pressed) = (drawn.clone(), pressed.clone());
    let press = move |_: &ClickEvent, _: &mut Window, _: &mut App| pressed.borrow_mut().push(i);
    let name = format!("Control {i}");
    let control = match i % 5 {
        0 => Button::new("control", name).on_click(press).into_any_element(),
        1 => kit::button("control", name, &dark()).on_click(press).into_any_element(),
        2 => Checkbox::new("control", name, false).into_any_element(),
        3 => Field::text(name, words).label_hidden().into_any_element(),
        _ => Link::new("control", name).on_click(press).into_any_element(),
    };
    div()
        .id(i)
        .track_focus(focus)
        .flex_none()
        .child(control)
        .on_prepaint(move |b, window, _| drawn.borrow_mut()[i] = Some((b, window.content_mask().bounds)))
        .into_any_element()
}

impl Render for Tall {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.drawn.replace(vec![None; TALL]);
        let (drawn, pressed) = (self.drawn.clone(), self.pressed.clone());
        let all = || (0..TALL).map(|i| part(i, &self.parts[i], &drawn, &pressed));
        let page = |column| {
            let page = kit::page("tall", column);
            match &self.scroll {
                Some(scroll) => page.track_scroll(scroll),
                None => page,
            }
        };
        let dialog = || {
            Modal::new("tall", "Tall", |_, _, _| {})
                .children(all())
                .button(Button::new("save", "Save"))
        };
        let head = || kit::title_bar("Tall", None, &dark());
        div().size_full().child(match self.place {
            Place::Page => page(kit::column().children(all())).into_any_element(),
            Place::Held => kit::held(head(), page(kit::body().children(all()))).into_any_element(),
            Place::Rows => {
                self.rows.set((0..TALL).map(|i| (i.to_string(), None)).collect(), None);
                let (parts, drawn, pressed) = (self.parts.clone(), drawn.clone(), pressed.clone());
                let row = move |i: usize, _: &mut Window, _: &mut App| part(i, &parts[i], &drawn, &pressed);
                kit::held(head(), self.rows.view(row)).into_any_element()
            }
            Place::Dialog => dialog().into_any_element(),
            Place::Side => dialog().side().into_any_element(),
        })
    }
}

fn tall(place: Place, scroll: Option<ScrollHandle>, cx: &mut TestAppContext) -> (Entity<Tall>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let new = |_| (cx.focus_handle(), cx.new(|cx| InputState::new(window, cx)));
            let parts = (0..TALL).map(new).collect();
            cx.new(|_| Tall {
                place,
                parts,
                drawn: Rc::default(),
                scroll,
                rows: in_view::LongList::default(),
                pressed: Rc::default(),
            })
        })
    });
    let (handle, tall) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (tall, cx)
}

// Where a control of the last frame stands, and what shows of the area around it.
fn stands(tall: &Entity<Tall>, i: usize, cx: &mut VisualTestContext) -> Stand {
    cx.update(|window, cx| window.render_frame(cx));
    tall.read_with(cx, |t, _| t.drawn.borrow()[i])
        .unwrap_or_else(|| panic!("control {i} is not drawn"))
}

fn focused(tall: &Entity<Tall>, cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| {
        let parts = tall.read(cx).parts.clone();
        parts.iter().position(|(focus, _)| focus.contains_focused(window, cx))
    })
}

// Presses `key` until the focus was on every control, and finds each inside what shows.
fn in_view_all_the_way(key: &'static str, tall: &Entity<Tall>, cx: &mut VisualTestContext) {
    let place = tall.read_with(cx, |t, _| t.place);
    let mut seen = vec![];
    // The close button and the one at the foot of a dialog come between.
    for _ in 0..TALL + 4 {
        press(key, cx);
        let Some(i) = focused(tall, cx) else { continue };
        let (at, view) = stands(tall, i, cx);
        assert!(
            at.top() >= view.top() && at.bottom() <= view.bottom(),
            "{place:?}: {key} to control {i} at {at:?} in {view:?}"
        );
        seen.push(i);
    }
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), TALL, "{place:?}: {key} reached {seen:?}");
}

#[gpui_kit::test]
fn a_page_scrolls_to_the_control_that_tab_reaches(cx: &mut TestAppContext) {
    for place in [Place::Page, Place::Held] {
        let (tall, cx) = tall(place, None, cx);
        in_view_all_the_way("tab", &tall, cx);
        in_view_all_the_way("shift-tab", &tall, cx);
    }
}

#[gpui_kit::test]
fn a_dialog_scrolls_to_the_control_that_tab_reaches(cx: &mut TestAppContext) {
    for place in [Place::Dialog, Place::Side] {
        let (tall, cx) = tall(place, None, cx);
        in_view_all_the_way("tab", &tall, cx);
        in_view_all_the_way("shift-tab", &tall, cx);
    }
}

#[gpui_kit::test]
fn a_long_list_scrolls_to_the_control_that_tab_reaches(cx: &mut TestAppContext) {
    let (tall, cx) = tall(Place::Rows, None, cx);
    let mut last = None;
    // The list builds only the rows near the view, and Tab goes to one more each time.
    for key in ["tab"; 50].into_iter().chain(["shift-tab"; 45]) {
        press(key, cx);
        let i = focused(&tall, cx).unwrap();
        let (at, view) = stands(&tall, i, cx);
        assert!(
            at.top() >= view.top() && at.bottom() <= view.bottom(),
            "{key}: {i} at {at:?} in {view:?}"
        );
        last = Some(i);
    }
    assert_eq!(last, Some(4));
}

#[gpui_kit::test]
fn a_page_keeps_the_scroll_of_the_app(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let (tall, cx) = tall(Place::Page, Some(scroll.clone()), cx);
    in_view_all_the_way("tab", &tall, cx);
    let (first, _) = stands(&tall, 0, cx);
    assert_eq!(scroll.offset().y + tokens::SPACE_32, first.top());
}

#[gpui_kit::test]
fn a_click_and_a_control_in_view_leave_the_scroll(cx: &mut TestAppContext) {
    let scroll = ScrollHandle::new();
    let (tall, cx) = tall(Place::Page, Some(scroll.clone()), cx);
    for i in [5, 6, 9] {
        // Its lower half stands at the top of the window.
        let (at, _) = stands(&tall, i, cx);
        scroll.set_offset(point(px(0.), scroll.offset().y - at.center().y));
        let (at, view) = stands(&tall, i, cx);
        assert!(at.top() < view.top() && at.bottom() > view.top());
        let before = scroll.offset();
        cx.simulate_click(point(at.left() + px(20.), at.bottom() - px(4.)), Default::default());
        cx.run_until_parked();
        assert_eq!(tall.read_with(cx, |t, _| t.pressed.borrow().last().copied()), Some(i));
        assert_eq!(focused(&tall, cx), Some(i));
        stands(&tall, i, cx);
        assert_eq!(scroll.offset(), before, "after a click on {i}");
        // The next one is in view.
        press("tab", cx);
        assert_eq!(focused(&tall, cx), Some(i + 1));
        stands(&tall, i, cx);
        assert_eq!(scroll.offset(), before, "after Tab from {i}");
    }
}

#[gpui_kit::test]
fn a_row_comes_into_view_with_room_beside_it(cx: &mut TestAppContext) {
    thread_local! {
        static SCROLL: ScrollHandle = ScrollHandle::new();
    }
    let scroll = SCROLL.with(Clone::clone);
    let (_, cx) = listed(
        |_, page, cx| {
            let c = dark();
            let scroll = SCROLL.with(Clone::clone);
            let rows = (0..60_usize).map(|i| {
                let row = kit::row(("row", i), &c).h(px(44.)).child(format!("Row {i}"));
                kit::stop(row, &c, cx)
            });
            let list = div().children(rows);
            let after = Button::new("after", "After").on_click(sayer(page, "after"));
            let page = kit::page("rows", div().child(list).child(after)).track_scroll(&scroll);
            div()
                .size_full()
                .child(keys::over(page, "Rows", Some(&scroll)))
                .into_any_element()
        },
        cx,
    );
    let view = cx.update(|window, _| window.viewport_size().height);
    press("tab", cx);
    press("tab", cx);
    let y = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.render_frame(cx));
        SCROLL.with(ScrollHandle::offset).y
    };
    // The button, and from there the first row.
    assert_eq!(y(cx), px(0.));
    let last = (view / px(44.)) as usize;
    for _ in 0..last {
        press("down", cx);
    }
    assert_eq!(y(cx), view - px(44.) * (last + 1) as f32 - px(8.));
    // Tab brings back a row that was scrolled away, now from below.
    scroll.set_offset(point(px(0.), px(0.)));
    press("tab", cx);
    press("shift-tab", cx);
    assert_eq!(y(cx), px(8.) - px(44.) * last as f32);
}

#[gpui_kit::test]
fn an_area_of_the_app_follows_the_focus_and_so_does_the_page_around_it(cx: &mut TestAppContext) {
    thread_local! {
        static SCROLLS: [ScrollHandle; 2] = [ScrollHandle::new(), ScrollHandle::new()];
    }
    let (_, cx) = shown(
        |_, _| {
            let [page, area] = SCROLLS.with(Clone::clone);
            let names = || (0..20).map(|i| kit::button(("stop", i as usize), format!("Stop {i}"), &dark()));
            let list = div().id("stops").h(px(200.)).overflow_y_scroll().track_scroll(&area);
            let list = in_view::follow_focus(list, &area).children(names());
            let column = kit::column().child(div().h(px(2000.))).child(list);
            kit::page("page", column).track_scroll(&page).into_any_element()
        },
        cx,
    );
    let offsets = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.render_frame(cx));
        SCROLLS.with(|all| all.clone().map(|s| s.offset().y))
    };
    let height = cx.update(|window, _| window.viewport_size().height);
    press("tab", cx);
    let [page, area] = offsets(cx);
    // Under the column's padding, the space and the gap, and measured inside the button's border.
    assert_eq!(page, height - px(32. + 2000. + 32. + 27. + 8.));
    assert_eq!(area, px(0.));
    for _ in 0..19 {
        press("tab", cx);
    }
    let [page, area] = offsets(cx);
    assert_eq!(area, px(200. - 20. * 28.));
    let foot = page + px(32. + 2000. + 32. + 200.);
    assert!(foot <= height, "{foot}");
}

// A sidebar of three groups with more rows than the window has room for.
struct Places {
    at: Option<usize>,
    narrow: bool,
    // The scroll of the app, when it has one.
    own: Option<ScrollHandle>,
    pressed: Rc<RefCell<Vec<usize>>>,
}

const PLACES_H: Pixels = px(500.);

impl Render for Places {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut side = Sidebar::new("places", "Places").folds().narrow(self.narrow);
        for (group, title) in ["Norway", "Sweden", "Denmark"].into_iter().enumerate() {
            let items = (group * 30..(group + 1) * 30).map(|i| {
                let pressed = self.pressed.clone();
                SideItem::new(i, format!("Place {i}"))
                    .on(self.at == Some(i))
                    .on_click(move |_, _, _| pressed.borrow_mut().push(i))
            });
            side = side.group(title, items);
        }
        if let Some(own) = &self.own {
            side = side.track_scroll(own);
        }
        div().size_full().child(side)
    }
}

fn places(
    at: usize,
    narrow: bool,
    own: Option<ScrollHandle>,
    cx: &mut TestAppContext,
) -> (Entity<Places>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(800.), PLACES_H));
        let options = gpui_kit::WindowOptions {
            window_bounds: Some(gpui_kit::WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |_, cx| {
            cx.new(|_| Places {
                at: Some(at),
                narrow,
                own,
                pressed: Rc::default(),
            })
        })
    });
    let (handle, places) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    (places, cx)
}

fn choose(places: &Entity<Places>, at: Option<usize>, cx: &mut VisualTestContext) {
    places.update(cx, |p, cx| {
        p.at = at;
        cx.notify();
    });
    cx.run_until_parked();
}

// The row that a click at this height presses.
fn row_at(y: Pixels, places: &Entity<Places>, cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| window.render_frame(cx));
    cx.simulate_click(point(px(26.), y), Default::default());
    cx.run_until_parked();
    places.read_with(cx, |p, _| p.pressed.borrow_mut().pop())
}

// The middles of a row that just came into view, 8px from the edge it came over.
fn first_and_last() -> (Pixels, Pixels) {
    let from_edge = px(8.) + tokens::H_NAV / 2.;
    (from_edge, PLACES_H - from_edge)
}

fn wheel(by: Pixels, cx: &mut VisualTestContext) {
    cx.simulate_event(ScrollEvent {
        position: point(px(26.), px(200.)),
        delta: ScrollDelta::Pixels(point(px(0.), by)),
        ..Default::default()
    });
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_sidebar_scrolls_to_the_row_that_is_chosen(cx: &mut TestAppContext) {
    let (first, last) = first_and_last();
    for (narrow, tracked) in [(false, false), (false, true), (true, false), (true, true)] {
        let scroll = ScrollHandle::new();
        let (places, cx) = places(28, narrow, tracked.then(|| scroll.clone()), cx);
        assert_eq!(row_at(last, &places, cx), Some(28), "narrow {narrow}, at first");
        let focus = cx.update(|window, cx| window.focused(cx));
        assert!(focus.is_some());
        choose(&places, Some(1), cx);
        assert_eq!(cx.update(|window, cx| window.focused(cx)), focus);
        assert_eq!(row_at(first, &places, cx), Some(1), "narrow {narrow}, from above");
        choose(&places, Some(27), cx);
        assert_eq!(row_at(last, &places, cx), Some(27), "narrow {narrow}, from below");
        // It shows already.
        choose(&places, Some(26), cx);
        assert_eq!(row_at(last, &places, cx), Some(27), "narrow {narrow}, in view");
        // The user scrolls away, and the same row stays the chosen one.
        wheel(px(2000.), cx);
        let left = row_at(last, &places, cx);
        assert!(left.is_some_and(|i| i < 20), "{left:?}");
        choose(&places, Some(26), cx);
        assert_eq!(row_at(last, &places, cx), left);
        if tracked {
            assert_eq!(scroll.offset().y, px(0.));
        }
        choose(&places, Some(88), cx);
        assert_eq!(row_at(last, &places, cx), Some(88), "narrow {narrow}, in another group");
        assert_eq!(tracked, scroll.offset().y < px(0.));
    }
}

#[gpui_kit::test]
fn a_closed_group_opens_when_a_row_in_it_is_chosen(cx: &mut TestAppContext) {
    let (_, last) = first_and_last();
    let (places, cx) = places(40, false, None, cx);
    let open = |cx: &mut VisualTestContext| named(cx).iter().any(|(_, name)| name == "Place 40");
    // The heading of the second group, under that of the first one, which is closed.
    let close = |cx: &mut VisualTestContext| {
        wheel(px(2000.), cx);
        let head = tokens::SPACE_12 + tokens::H_NAV + tokens::SPACE_2 + tokens::SPACE_12 + tokens::H_NAV / 2.;
        assert_eq!(row_at(head, &places, cx), None);
    };
    assert!(open(cx));
    close(cx);
    assert!(!open(cx));
    choose(&places, Some(40), cx);
    assert!(!open(cx), "the chosen row is the same");
    choose(&places, Some(3), cx);
    assert!(!open(cx), "the chosen row is in another group");
    choose(&places, Some(58), cx);
    assert!(open(cx));
    assert_eq!(row_at(last, &places, cx), Some(58));
    close(cx);
    assert!(!open(cx), "the user can close it again");
    choose(&places, None, cx);
    choose(&places, Some(58), cx);
    assert!(open(cx), "none was chosen before");
}

#[gpui_kit::test]
fn enter_folds_a_sidebar_group_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (_, cx) = places(3, false, None, cx);
    let shows = |cx: &mut VisualTestContext| named(cx).iter().any(|(_, name)| name == "Place 3");
    press("tab", cx);
    for _ in 0..4 {
        press("up", cx);
    }
    let focus = cx.update(|window, cx| window.focused(cx));
    assert!(focus.is_some() && shows(cx));
    for open in [false, true] {
        press("enter", cx);
        assert_eq!(shows(cx), open);
        assert_eq!(cx.update(|window, cx| window.focused(cx)), focus);
    }
}

#[gpui_kit::test]
fn a_sidebar_scrolls_to_the_row_that_tab_reaches(cx: &mut TestAppContext) {
    let (_, last) = first_and_last();
    let (places, cx) = places(28, false, None, cx);
    wheel(px(2000.), cx);
    press("tab", cx);
    assert_eq!(row_at(last, &places, cx), Some(28));
}

#[gpui_kit::test]
fn a_narrow_table_keeps_its_names_and_scrolls_to_the_heading_that_tab_reaches(cx: &mut TestAppContext) {
    const COLUMNS: &[Column] = &[
        Column::first("Trip", "name"),
        Column::new("Price", "price", px(110.)),
        Column::new("Nights", "nights", px(110.)),
    ];
    let (_, cx) = shown(
        |_, _| {
            let row = |i, _: &mut Window, _: &mut App| Row {
                frame: kit::row(i, &dark()),
                cells: vec![
                    div()
                        .w_full()
                        .debug_selector(|| "name".into())
                        .child("Oslo")
                        .into_any_element(),
                    table::number("4,200", dark().fg, None, &dark()),
                    div()
                        .w_full()
                        .debug_selector(|| "nights".into())
                        .child("3")
                        .into_any_element(),
                ],
            };
            let table = table::table("trips", COLUMNS, Sort::up("name"), |_, _, _| {}, 1, row);
            div().w(px(260.)).child(table).into_any_element()
        },
        cx,
    );
    let sides = |cell: &'static str, cx: &mut VisualTestContext| {
        cx.run_until_parked();
        let cell = cx.debug_bounds(cell).unwrap();
        (cell.left(), cell.right())
    };
    let start = kit::ROW_PAD + tokens::LINE;
    assert_eq!(sides("name", cx), (start, start + px(96.)));
    assert!(sides("nights", cx).1 > px(260.));
    cx.update(|window, _| window.activate_window());
    for _ in 0..3 {
        press("tab", cx);
    }
    let (left, right) = sides("nights", cx);
    assert!(left > px(0.) && right <= px(260.), "{left} to {right}");
    for _ in 0..2 {
        cx.simulate_keystrokes("shift-tab");
    }
    assert!(sides("name", cx).0 >= px(0.));
}

const LONG_TRIP: &str = "Name of the trip and where it goes to";
const LONG_STATE: &str = "Whether it is paid";
const LONG_PRICE: &str = "Price of all the nights together";

// In a box of 400: two headings that sort and one that does not, all too long, and a short one.
fn long_headings(state: &Page, page: &Entity<Page>) -> AnyElement {
    const COLUMNS: &[Column] = &[
        Column::first(LONG_TRIP, "name"),
        Column::new(LONG_STATE, "", px(60.)),
        Column::new(LONG_PRICE, "price", px(80.)),
        Column::new("Days", "days", px(80.)),
    ];
    let page = page.clone();
    let pick = move |to: &Sort, _: &mut Window, cx: &mut App| say(&page, to.by, cx);
    let row = |i: usize, _: &mut Window, _: &mut App| Row {
        frame: kit::row(i, &dark()),
        cells: vec![],
    };
    let by = if state.said.is_empty() { "days" } else { "price" };
    let table = table::table("trips", COLUMNS, Sort::down(by), pick, 1, row);
    div().w(px(400.)).child(table).into_any_element()
}

#[gpui_kit::test]
fn a_cut_heading_of_a_table_shows_in_full(cx: &mut TestAppContext) {
    let (page, cx) = shown(long_headings, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // From the left: 96 or more for the trip, and 16 between the columns.
    let start = f32::from(kit::ROW_PAD + tokens::LINE);
    let days = 400. - start - 40.;
    let (price, state) = (days - 96., days - 96. - 86.);
    for (x, name) in [(start + 20., LONG_TRIP), (state, LONG_STATE), (price, LONG_PRICE)] {
        assert_eq!(rests(x, 12., cx), 1, "{name}");
        assert_eq!(rests(600., 300., cx), 0);
    }
    assert_eq!(rests(400. - start - 10., 12., cx), 0);
    // The heading that does not sort is a text and has no name.
    for (name, shown) in [(LONG_TRIP, 1), ("", 1), (LONG_PRICE, 1), ("Days", 0)] {
        press("tab", cx);
        assert_eq!(focus_of(cx).1, name);
        assert_eq!(tooltips(cx), shown, "{name}");
    }
    cx.simulate_keystrokes("shift-tab");
    press("enter", cx);
    assert_eq!(said(&page, cx), ["price"]);
}

#[gpui_kit::test]
fn a_screen_reader_gets_each_heading_once_and_in_full(cx: &mut TestAppContext) {
    let (_, cx) = shown(long_headings, cx);
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let of = |role: &str, cx: &mut VisualTestContext| {
        let all = named(cx).into_iter().filter(|(is, _)| is == role);
        let mut names: Vec<_> = all.map(|(_, name)| name).collect();
        names.sort();
        names
    };
    assert_eq!(of("ColumnHeader", cx), ["Days", LONG_TRIP, LONG_PRICE, LONG_STATE]);
    // What the keys reach in them.
    assert_eq!(of("Button", cx), ["Days", LONG_TRIP, LONG_PRICE]);
    assert_eq!(texts(cx), [LONG_STATE]);
}

#[gpui_kit::test]
fn a_heading_that_fits_and_does_not_sort_is_no_stop_of_tab(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            const COLUMNS: &[Column] = &[Column::first("Trip", ""), Column::new("Days", "days", px(80.))];
            let row = |i: usize, _: &mut Window, _: &mut App| Row {
                frame: kit::row(i, &dark()),
                cells: vec![],
            };
            table::table("trips", COLUMNS, Sort::up("days"), |_, _, _| {}, 1, row).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    press("tab", cx);
    assert_eq!(focus_of(cx).1, "Days");
}

#[gpui_kit::test]
fn a_long_number_widens_its_column(cx: &mut TestAppContext) {
    const COLUMNS: &[Column] = &[
        Column::first("Trip", "name"),
        Column::new("Nights", "", px(60.)).wide_only(),
        Column::new("Price", "price", px(60.)),
    ];
    let (page, cx) = shown(
        |state, _| {
            let price = if state.said.is_empty() { "4" } else { "1,234,567,890.00" };
            let row = move |i: usize, _: &mut Window, _: &mut App| {
                let cell = |name: &'static str| div().w_full().debug_selector(move || name.into());
                let price = if i == 0 { "4" } else { price };
                Row {
                    frame: kit::row(i, &dark()),
                    cells: vec![
                        cell(["trip", "trip 2"][i]).child("Oslo").into_any_element(),
                        "3".into_any_element(),
                        div()
                            .debug_selector(move || ["price", "price 2"][i].into())
                            .child(table::number(price, dark().fg, None, &dark()))
                            .into_any_element(),
                    ],
                }
            };
            let table = table::table("trips", COLUMNS, Sort::up("name"), |_, _, _| {}, 2, row);
            div().w(px(400.)).child(table).into_any_element()
        },
        cx,
    );
    let end = px(400.) - kit::ROW_PAD - tokens::LINE;
    assert_eq!(bounds_of("trip", cx).right(), end - px(60.) - tokens::SPACE_16);
    cx.update(|_, cx| say(&page, "long", cx));
    cx.run_until_parked();
    let long = bounds_of("price 2", cx);
    assert!(long.size.width > px(60.), "{long:?}");
    assert_eq!(long.right(), end);
    // Both rows, so that they still line up.
    for name in ["trip", "trip 2"] {
        let gap = long.left() - bounds_of(name, cx).right();
        assert!((gap - tokens::SPACE_16).abs() <= px(1.), "{name}: {gap}");
    }
}

// A tree between two buttons.
struct Files {
    page: FocusHandle,
    tree: Entity<TreeState>,
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let tree = nav::tree(&self.tree, |_, _| "file").label("Trip files");
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.page))
            .child(Button::new("before", "Before"))
            .child(tree.h(px(72.)).w(px(240.)))
            .child(Button::new("after", "After"))
    }
}

fn files(items: Vec<TreeItem>, cx: &mut TestAppContext) -> (Entity<Files>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            let tree = cx.new(|cx| TreeState::new(cx).items(items));
            cx.new(|_| Files { page, tree })
        })
    });
    let (handle, files) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (files, cx)
}

// Archive is disabled, and so are the first row and the last.
fn trip_files() -> Vec<TreeItem> {
    let item = |name: &'static str| TreeItem::new(name, name);
    vec![
        item("Locked").disabled(true),
        item("Trips")
            .expanded(true)
            .child(item("Oslo").child(item("Map")))
            .child(item("Old trips")),
        item("Archive").disabled(true),
        item("Tickets"),
        item("Åre"),
        item("Trash").disabled(true),
    ]
}

fn chosen(files: &Entity<Files>, cx: &VisualTestContext) -> Option<String> {
    files.read_with(cx, |f, cx| {
        f.tree.read(cx).selected_item().map(|item| item.label.to_string())
    })
}

// The role and the name of what has the focus.
fn focus_of(cx: &mut VisualTestContext) -> (String, String) {
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let node = &tree["nodes"][tree["gpui_focus"].as_str().unwrap_or_default()]["aria"];
    let text = |key: &str| node[key].as_str().unwrap_or_default().to_owned();
    (text("role"), text("label"))
}

#[gpui_kit::test]
fn a_tree_is_one_stop_of_tab_on_both_sides(cx: &mut TestAppContext) {
    let (files, cx) = files(trip_files(), cx);
    let button = |name: &str| ("Button".to_owned(), name.to_owned());
    for (key, at) in [
        ("tab", button("Before")),
        ("tab", ("Tree".into(), String::new())),
        ("tab", button("After")),
        ("shift-tab", ("Tree".into(), String::new())),
        ("shift-tab", button("Before")),
    ] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(focus_of(cx), at, "{key}");
    }
    // Passing through chooses nothing.
    assert_eq!(chosen(&files, cx), None);
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_name_of_a_tree(cx: &mut TestAppContext) {
    let (_, cx) = files(trip_files(), cx);
    let nodes = nodes(cx);
    let group = nodes.iter().find(|n| n["aria"]["label"] == "Trip files").unwrap();
    assert_eq!(group["aria"]["role"], "Group");
    let named = named(cx);
    assert!(named.contains(&("TreeItem".into(), "Trips".into())), "{named:?}");
}

#[gpui_kit::test]
fn the_keys_move_all_through_a_tree(cx: &mut TestAppContext) {
    let (files, cx) = files(trip_files(), cx);
    press("tab", cx);
    press("tab", cx);
    for (key, at) in [
        // The first row that can be chosen has the focus already.
        ("down", "Oslo"),
        ("right", "Oslo"),
        ("down", "Map"),
        ("down", "Old trips"),
        ("down", "Tickets"),
        ("up", "Old trips"),
        ("end", "Åre"),
        ("home", "Trips"),
        ("left", "Trips"),
        ("down", "Tickets"),
    ] {
        press(key, cx);
        assert_eq!(chosen(&files, cx).as_deref(), Some(at), "{key}");
    }
}

#[gpui_kit::test]
fn left_and_right_work_on_the_row_where_tab_lands(cx: &mut TestAppContext) {
    let (files, cx) = files(trip_files(), cx);
    press("tab", cx);
    press("tab", cx);
    press("left", cx);
    assert_eq!(chosen(&files, cx).as_deref(), Some("Trips"));
    let is_open = |cx: &VisualTestContext| files.read_with(cx, |f, cx| f.tree.read(cx).entry(6).is_some());
    assert!(!is_open(cx));
    press("right", cx);
    assert!(is_open(cx));
}

#[gpui_kit::test]
fn letters_find_a_row_of_a_tree(cx: &mut TestAppContext) {
    let (files, cx) = files(trip_files(), cx);
    press("tab", cx);
    press("tab", cx);
    for (keys, at) in [
        // Trash is disabled, so it goes round.
        ("t", "Trips"),
        ("t t", "Trips"),
        ("t", "Tickets"),
        ("shift-t r", "Trips"),
        ("o l d space t", "Old trips"),
        ("å", "Åre"),
        // No such row, and a disabled one.
        ("x", "Åre"),
        ("a r c", "Åre"),
        ("space", "Åre"),
        ("cmd-o", "Åre"),
    ] {
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        assert_eq!(chosen(&files, cx).as_deref(), Some(at), "{keys}");
        cx.executor().advance_clock(Duration::from_secs(2));
    }
}

#[gpui_kit::test]
fn a_tree_scrolls_to_the_row_the_keys_reach(cx: &mut TestAppContext) {
    let items = (0..40).map(|i| TreeItem::new(format!("{i}"), format!("Day {i}")));
    let (files, cx) = files(items.collect(), cx);
    let scroll = files.read_with(cx, |f, cx| {
        f.tree.read(cx).scroll_handle().0.borrow().base_handle.clone()
    });
    let top = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.render_frame(cx));
        scroll.offset().y
    };
    press("tab", cx);
    press("tab", cx);
    press("end", cx);
    let end = tokens::H_TREE * 3. - tokens::H_TREE * 40.;
    assert_eq!(top(cx), end);
    press("home", cx);
    assert_eq!(top(cx), px(0.));
    cx.simulate_keystrokes("d a y space 3 9");
    assert_eq!(top(cx), end);
    // The chosen row is in view when Tab comes back.
    press("tab", cx);
    scroll.set_offset(point(px(0.), px(0.)));
    cx.simulate_keystrokes("shift-tab");
    assert_eq!(top(cx), end);
}

// A popover between two buttons, with two controls in it. Done closes it from the app.
fn price(state: &Page, page: &Entity<Page>) -> AnyElement {
    let (changed, before, after) = (page.clone(), page.clone(), page.clone());
    let inside = page.clone();
    let card = popover("price", Button::new("why", "4,200 in all"), move |_, _| {
        let (train, done) = (inside.clone(), inside.clone());
        div()
            .size(px(200.))
            .child(Button::new("train", "Train").on_click(move |_, _, cx| say(&train, "train", cx)))
            .child(Button::new("done", "Done").on_click(move |_, _, cx| {
                done.update(cx, |p, cx| {
                    p.open = false;
                    cx.notify();
                });
            }))
    })
    .open(state.open)
    .on_open_change(move |open, _, cx| {
        changed.update(cx, |p, cx| {
            p.open = *open;
            p.said.push(format!("open {open}"));
            cx.notify();
        });
    });
    div()
        .child(Button::new("before", "Before").on_click(move |_, _, cx| say(&before, "before", cx)))
        .child(card)
        .child(
            div()
                .pt(px(300.))
                .child(Button::new("after", "After").on_click(move |_, _, cx| say(&after, "after", cx))),
        )
        .into_any_element()
}

// Whether the control with this name says that it is open.
fn expanded(name: &str, cx: &mut VisualTestContext) -> Option<bool> {
    let nodes = nodes(cx);
    let node = nodes
        .iter()
        .find(|n| n["aria"]["role"] == "Button" && n["aria"]["label"] == name)
        .unwrap_or_else(|| panic!("no button {name}"));
    node["aria"]["expanded"].as_bool()
}

fn dialogs(cx: &mut VisualTestContext) -> Vec<Option<String>> {
    nodes(cx)
        .iter()
        .filter(|n| n["aria"]["role"] == "Dialog")
        .map(|n| n["aria"]["label"].as_str().map(str::to_owned))
        .collect()
}

fn focused_name(cx: &mut VisualTestContext) -> String {
    focus_of(cx).1
}

// A click near the left edge of the window.
fn click_at(y: f32, cx: &mut VisualTestContext) {
    cx.simulate_click(point(px(20.), px(y)), Default::default());
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_popover_has_the_name_of_its_button_which_says_whether_it_is_open(cx: &mut TestAppContext) {
    let (_, cx) = shown(price, cx);
    cx.simulate_accessibility_activation();
    assert_eq!(expanded("4,200 in all", cx), Some(false));
    assert_eq!(expanded("Before", cx), None);
    assert!(dialogs(cx).is_empty());
    for key in ["tab", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(expanded("4,200 in all", cx), Some(true));
    assert_eq!(dialogs(cx), [Some("4,200 in all".to_owned())]);
    press("escape", cx);
    assert_eq!(expanded("4,200 in all", cx), Some(false));
}

#[gpui_kit::test]
fn a_popover_takes_a_name_of_its_own_and_that_of_an_icon_button(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            div()
                .child(popover("a", Button::new("a", "Filters"), |_, _| "What to show").label("Filters of the trips"))
                .child(popover(
                    "b",
                    IconButton::new("b", "Help", "question"),
                    |_, _| "What it is",
                ))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    click_at(14., cx);
    assert_eq!(dialogs(cx), [Some("Filters of the trips".to_owned())]);
    press("escape", cx);
    click_at(42., cx);
    assert_eq!(dialogs(cx), [Some("Help".to_owned())]);
    assert_eq!(expanded("Help", cx), Some(true));
}

#[gpui_kit::test]
fn tab_stays_in_a_popover_both_ways(cx: &mut TestAppContext) {
    let (page, cx) = shown(price, cx);
    cx.simulate_accessibility_activation();
    for key in ["tab", "tab", "enter"] {
        press(key, cx);
    }
    for (key, name) in [
        ("tab", "Train"),
        ("tab", "Done"),
        ("tab", "Train"),
        ("shift-tab", "Done"),
        ("shift-tab", "Train"),
    ] {
        press(key, cx);
        assert_eq!(focused_name(cx), name, "after {key}");
    }
    press("enter", cx);
    assert_eq!(said(&page, cx), ["open true", "train"]);
    // Shift Tab as it opens goes to the last control.
    press("escape", cx);
    press("enter", cx);
    press("shift-tab", cx);
    assert_eq!(focused_name(cx), "Done");
}

#[gpui_kit::test]
fn the_focus_goes_back_to_the_button_of_a_popover(cx: &mut TestAppContext) {
    let (page, cx) = shown(price, cx);
    cx.simulate_accessibility_activation();
    let opens = |cx: &mut VisualTestContext| {
        press("enter", cx);
        press("tab", cx);
        assert_eq!(focused_name(cx), "Train");
    };
    let closed = |cx: &mut VisualTestContext| {
        page.read_with(cx, |p, _| assert!(!p.open));
        assert!(dialogs(cx).is_empty());
    };
    press("tab", cx);
    press("tab", cx);
    opens(cx);
    press("escape", cx);
    closed(cx);
    assert_eq!(focused_name(cx), "4,200 in all");
    // A button inside it.
    opens(cx);
    press("tab", cx);
    press("enter", cx);
    closed(cx);
    assert_eq!(focused_name(cx), "4,200 in all");
    // A click on nothing.
    opens(cx);
    cx.simulate_click(point(px(600.), px(250.)), Default::default());
    cx.run_until_parked();
    closed(cx);
    assert_eq!(focused_name(cx), "4,200 in all");
    // Its own button.
    opens(cx);
    click_at(42., cx);
    closed(cx);
    assert_eq!(focused_name(cx), "4,200 in all");
    // A click on another control, which gets the focus and does its work.
    opens(cx);
    click_at(370., cx);
    closed(cx);
    assert_eq!(focused_name(cx), "After");
    let said = said(&page, cx);
    assert_eq!(said.last().unwrap(), "after");
    assert_eq!(said.iter().filter(|s| *s == "open true").count(), 5);
    // Done closes it from the app, which knows.
    assert_eq!(said.iter().filter(|s| *s == "open false").count(), 4);
}

#[gpui_kit::test]
fn a_popover_with_only_text_keeps_tab_and_closes_with_escape(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let behind = page.clone();
            div()
                .child(popover("a", Button::new("a", "Filters"), |_, _| "What to show"))
                .child(Button::new("behind", "Behind").on_click(move |_, _, cx| say(&behind, "behind", cx)))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for key in ["tab", "space", "tab", "shift-tab", "tab", "enter"] {
        press(key, cx);
        if key != "tab" {
            assert_eq!(dialogs(cx).len(), 1, "after {key}");
        }
    }
    assert!(said(&page, cx).is_empty());
    press("escape", cx);
    assert!(dialogs(cx).is_empty());
    assert_eq!(focused_name(cx), "Filters");
}

struct Filters {
    city: Cities,
}

impl Render for Filters {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let city = self.city.clone();
        div()
            .size_full()
            .child(popover("filters", Button::new("open", "Filters"), move |_, _| {
                div().w(px(240.)).child(Field::select("City", &city))
            }))
    }
}

#[gpui_kit::test]
fn a_list_in_a_popover_opens_over_it_and_leaves_it_open(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let city = select_state(["Oslo", "Bergen"], None, window, cx);
            cx.new(|_| Filters { city })
        })
    });
    let (handle, filters) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    click_at(14., cx);
    let city = filters.read_with(cx, |f, _| f.city.clone());
    let list = gpui_kit::ElementId::from(("select", city.entity_id()));
    let open = |cx: &mut VisualTestContext| {
        let list = list.clone();
        let at = cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(list).bounds().center()
        });
        cx.simulate_click(at, Default::default());
        cx.run_until_parked();
    };
    open(cx);
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label("Bergen").bounds().center()
    });
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    let chosen = city.read_with(cx, |s, _| s.selected_value().cloned());
    assert_eq!(chosen.as_deref(), Some("Bergen"));
    assert_eq!(dialogs(cx), [Some("Filters".to_owned())]);
    // A click beside both closes both.
    open(cx);
    cx.simulate_click(point(px(900.), px(600.)), Default::default());
    cx.run_until_parked();
    assert!(dialogs(cx).is_empty());
    assert_eq!(focused_name(cx), "Filters");
}

#[gpui_kit::test]
fn the_buttons_of_menus_say_whether_they_are_open(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let entries = || vec![Entry::new("Rename", "", |_, _| ())];
            div()
                .child(menu::select("order", "Newest", Rc::new(entries())))
                .child(menu::filter("filter", entries()))
                .child(menu::count(
                    "who",
                    "3 people".into(),
                    "Who is here".into(),
                    entries(),
                    dark().fg,
                ))
                .child(menu::button("oslo", Rc::new(entries())).of("Oslo"))
                .child(Button::new("book", "Book now").others(entries()))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for name in ["Newest", "Filter", "3 people", "More for Oslo", "More"] {
        press("tab", cx);
        if name == "More" {
            assert_eq!(expanded("Book now", cx), None);
            press("tab", cx);
        }
        assert_eq!(focused_name(cx), name);
        assert_eq!(expanded(name, cx), Some(false), "{name}");
        press("enter", cx);
        assert_eq!(expanded(name, cx), Some(true), "{name}");
        press("escape", cx);
        assert_eq!(expanded(name, cx), Some(false), "{name}");
    }
}

#[gpui_kit::test]
fn escape_closes_a_popover_before_the_dialog_around_it(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let close = page.clone();
            Modal::new("trip", "New trip", move |_, _, cx| say(&close, "closed", cx))
                .child(popover("price", Button::new("why", "Price"), |_, _| {
                    Button::new("train", "Train")
                }))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    // After the cross of the dialog.
    for key in ["tab", "tab", "enter", "tab", "tab"] {
        press(key, cx);
    }
    assert_eq!(focused_name(cx), "Train");
    press("escape", cx);
    assert_eq!(focused_name(cx), "Price");
    assert!(said(&page, cx).is_empty());
    press("escape", cx);
    assert_eq!(said(&page, cx), ["closed"]);
}

// What the nodes with this role tell.
fn told(role: &str, cx: &mut VisualTestContext) -> Vec<serde_json::Value> {
    let nodes = nodes(cx).into_iter().map(|mut n| n["aria"].take());
    nodes.filter(|n| n["role"] == role).collect()
}

// The name and description of each row, by name.
fn rows_told(role: &str, cx: &mut VisualTestContext) -> Vec<(Option<String>, Option<String>)> {
    let text = |v: &serde_json::Value| v.as_str().map(str::to_owned);
    let mut rows: Vec<_> = told(role, cx)
        .iter()
        .map(|n| (text(&n["label"]), text(&n["description"])))
        .collect();
    rows.sort();
    rows
}

fn some(name: &str, more: Option<&str>) -> (Option<String>, Option<String>) {
    (Some(name.to_owned()), more.map(str::to_owned))
}

#[gpui_kit::test]
fn a_screen_reader_is_told_whether_a_task_is_done(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, _| {
            let c = dark();
            let task = |name: &'static str, done| kit::row(name, &c).aria_label(name).child(kit::check(done, &c));
            let rows = vec![
                task("Book the train", true).into_any_element(),
                task("Call the hotel", false).into_any_element(),
                // Its own state says it.
                task("Pack", true)
                    .role(Role::CheckBox)
                    .aria_toggled(true.into())
                    .into_any_element(),
            ];
            kit::card(&c).children(rows).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for _ in 0..2 {
        let rows = [
            some("Book the train", Some("done")),
            some("Call the hotel", Some("not done")),
        ];
        assert_eq!(rows_told("ListItem", cx), rows);
        assert_eq!(rows_told("CheckBox", cx), [some("Pack", None)]);
        assert_eq!(texts(cx), Vec::<String>::new());
    }
    // Without a row they say it themselves, also after one and twice in one parent.
    page.update(cx, |page, cx| {
        page.draw = |_, _| {
            let c = dark();
            let row = kit::row("oslo", &c).child(kit::lines("Oslo", None, &c));
            div()
                .child(row)
                .children([true, false, true].map(|done| kit::check(done, &c)))
                .into_any_element()
        };
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(texts(cx), ["Oslo", "done", "done", "not done"]);
    assert_eq!(rows_told("ListItem", cx), [some("Oslo", None)]);
}

#[gpui_kit::test]
fn a_row_without_a_name_takes_its_title(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let rows = [
                kit::row("oslo", &c).child(kit::lines("Oslo", Some("Four days".into()), &c)),
                kit::row("bergen", &c)
                    .aria_label("To Bergen")
                    .child(kit::lines("Bergen", None, &c)),
                kit::row("hamar", &c)
                    .child(kit::check(true, &c))
                    .child(kit::lines("Hamar", None, &c))
                    .child(kit::lines("Second", None, &c)),
                kit::row("lom", &c).child(kit::lines(div().child("Lom"), None, &c)),
            ];
            kit::list(rows.map(IntoElement::into_any_element).into(), kit::ROW_PAD, &c).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let rows = [
        (None, None),
        some("Hamar", Some("done")),
        some("Oslo", None),
        some("To Bergen", None),
    ];
    assert_eq!(rows_told("ListItem", cx), rows);
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_group_and_the_places_of_segments(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let part = |name: &'static str, on| {
                let page = page.clone();
                kit::seg_item(name, name, on, &c).on_click(move |_, _, cx| say(&page, name, cx))
            };
            div()
                .child(kit::segmented(
                    [part("Day", true), part("Week", false), part("Month", false)],
                    &c,
                ))
                .child(Choices::segments("view", "View", ["List", "Map"], 0))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for _ in 0..2 {
        // The one of `Choices` stays one group.
        let mut groups: Vec<_> = told("RadioGroup", cx)
            .iter()
            .map(|n| n["label"].as_str().map(str::to_owned))
            .collect();
        groups.sort();
        assert_eq!(groups, [None, Some("View".to_owned())]);
        let mut parts: Vec<_> = told("RadioButton", cx)
            .iter()
            .map(|n| {
                let name = n["label"].as_str().unwrap().to_owned();
                (
                    n["size_of_set"].as_u64().unwrap(),
                    n["position_in_set"].as_u64().unwrap(),
                    name,
                )
            })
            .collect();
        parts.sort();
        let all = [
            (2, 1, "List"),
            (2, 2, "Map"),
            (3, 1, "Day"),
            (3, 2, "Week"),
            (3, 3, "Month"),
        ];
        assert_eq!(parts, all.map(|(n, i, name)| (n, i, name.to_owned())));
    }
    for key in ["tab", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Week"]);
}

struct Diary(in_view::LongList);

impl Render for Diary {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.set((0..200).map(|i| (i.to_string(), None)).collect(), None);
        let rows = self.0.view(|i, _, _| {
            let c = dark();
            let row = |name: String| kit::row(SharedString::from(name.clone()), &c).child(kit::lines(name, None, &c));
            let row = match i {
                0 => kit::section("May", &c).into_any_element(),
                // A list in the list has places of its own.
                1 => kit::list(vec![row("Inner".into()).into_any_element()], kit::ROW_PAD, &c).into_any_element(),
                _ => in_view::card_row(row(format!("Day {i}")).into_any_element(), false, false, None, &c)
                    .into_any_element(),
            };
            in_view::in_column(row, px(0.)).into_any_element()
        });
        div().h(px(400.)).child(rows.aria_label("Days"))
    }
}

#[gpui_kit::test]
fn a_screen_reader_is_told_how_many_rows_a_long_list_has(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |_, cx| {
            cx.new(|_| Diary(in_view::LongList::default()))
        })
    });
    let (handle, diary) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    assert_eq!(lists(cx), [1, 200]);
    assert!(named(cx).contains(&("List".into(), "Days".into())));
    for top in [0, 120] {
        diary.update(cx, |diary, cx| {
            diary.0.put(in_view::Top {
                row: top,
                ..Default::default()
            });
            cx.notify();
        });
        cx.run_until_parked();
        let rows = told("ListItem", cx);
        assert!((5..50).contains(&rows.len()), "{}", rows.len());
        for row in rows {
            let name = row["label"].as_str().unwrap();
            let place = (row["position_in_set"].as_u64(), row["size_of_set"].as_u64());
            let own = name.strip_prefix("Day ").map(|i| i.parse::<u64>().unwrap() + 1);
            assert_eq!(place, (own, own.map(|_| 200)), "{name}");
        }
    }
}

struct Trip {
    leaves: Entity<DatePickerState>,
    note: Entity<InputState>,
    changes: Rc<RefCell<Vec<Date>>>,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(Field::date("Leaves", &self.leaves))
            .child(Field::text("Note", &self.note))
    }
}

type Leaves = fn(&mut Window, &mut Context<DatePickerState>) -> DatePickerState;

// A page with a date field that has the focus, and what it told the app.
fn trip(leaves: Leaves, cx: &mut TestAppContext) -> (Entity<Trip>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let leaves = cx.new(|cx| leaves(window, cx));
            let note = cx.new(|cx| InputState::new(window, cx));
            let changes = Rc::new(RefCell::new(vec![]));
            let told = changes.clone();
            cx.subscribe(&leaves, move |_, DatePickerEvent::Change(to), _| {
                told.borrow_mut().push(to.date());
            })
            .detach();
            cx.new(|_| Trip { leaves, note, changes })
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.focus_next(cx));
    (page, cx)
}

fn friday(window: &mut Window, cx: &mut Context<DatePickerState>) -> DatePickerState {
    let mut state = DatePickerState::new(window, cx);
    state.set_date(date(2027, 5, 14), window, cx);
    state
}

// The day the keys are on, and whether it is chosen. `None` while the calendar is closed.
fn day(cx: &mut VisualTestContext) -> Option<(String, bool)> {
    cx.run_until_parked();
    let nodes = nodes(cx);
    let day = nodes.iter().find(|n| n["aria"]["role"] == "GridCell")?;
    let name = day["aria"]["label"].as_str().unwrap().to_owned();
    Some((name, day["aria"]["selected"] == true))
}

fn on(name: &str, chosen: bool) -> Option<(String, bool)> {
    Some((name.to_owned(), chosen))
}

fn in_field(page: &Entity<Trip>, cx: &mut VisualTestContext) -> bool {
    cx.run_until_parked();
    cx.update(|window, cx| page.read(cx).leaves.focus_handle(cx).is_focused(window))
}

fn leaves(page: &Entity<Trip>, cx: &VisualTestContext) -> Date {
    page.read_with(cx, |p, cx| p.leaves.read(cx).date())
}

#[gpui_kit::test]
fn the_keys_choose_a_day(cx: &mut TestAppContext) {
    let (page, cx) = trip(friday, cx);
    assert_eq!(day(cx), None);
    press("enter", cx);
    assert_eq!(day(cx), on("Friday 14 May 2027", true));
    for (key, name) in [
        ("right", "Saturday 15 May 2027"),
        ("down", "Saturday 22 May 2027"),
        ("left", "Friday 21 May 2027"),
        ("pagedown", "Monday 21 June 2027"),
        ("up", "Monday 14 June 2027"),
        ("pageup", "Friday 14 May 2027"),
        ("pageup", "Wednesday 14 April 2027"),
    ] {
        press(key, cx);
        assert_eq!(day(cx), on(name, name == "Friday 14 May 2027"), "{key}");
    }
    assert_eq!(leaves(&page, cx), Date::Single(Some(date(2027, 5, 14))));
    assert!(page.read_with(cx, |p, _| p.changes.borrow().is_empty()));
    press("enter", cx);
    assert_eq!(day(cx), None);
    assert!(in_field(&page, cx));
    let april = Date::Single(Some(date(2027, 4, 14)));
    assert_eq!(leaves(&page, cx), april);
    assert_eq!(page.read_with(cx, |p, _| p.changes.borrow().clone()), [april]);
    // Again, and with Space.
    for key in ["enter", "right", "space"] {
        press(key, cx);
        cx.run_until_parked();
    }
    assert_eq!(leaves(&page, cx), Date::Single(Some(date(2027, 4, 15))));
}

#[gpui_kit::test]
fn escape_leaves_the_day_and_gives_the_focus_back(cx: &mut TestAppContext) {
    let (page, cx) = trip(friday, cx);
    for key in ["enter", "right", "pagedown", "escape"] {
        press(key, cx);
        cx.run_until_parked();
    }
    assert_eq!(day(cx), None);
    assert!(in_field(&page, cx));
    assert_eq!(leaves(&page, cx), Date::Single(Some(date(2027, 5, 14))));
    press("enter", cx);
    assert_eq!(day(cx), on("Friday 14 May 2027", true));
    press("delete", cx);
    assert_eq!(day(cx), None);
    assert!(in_field(&page, cx));
    assert_eq!(leaves(&page, cx), Date::Single(None));
}

#[gpui_kit::test]
fn a_calendar_without_a_day_opens_on_today(cx: &mut TestAppContext) {
    let (_, cx) = trip(DatePickerState::new, cx);
    let today = || jiff::ZonedDateTime::now().date().strftime("%A %-d %B %Y").to_string();
    let before = today();
    press("enter", cx);
    let (name, chosen) = day(cx).unwrap();
    assert!([before, today()].contains(&name), "{name}");
    assert!(!chosen);
}

#[gpui_kit::test]
fn the_keys_choose_a_period(cx: &mut TestAppContext) {
    let (page, cx) = trip(
        |window, cx| {
            let mut state = DatePickerState::range(window, cx).number_of_months(2);
            state.set_date((date(2027, 5, 14), date(2027, 5, 16)), window, cx);
            state
        },
        cx,
    );
    for key in ["enter", "right", "enter"] {
        press(key, cx);
        cx.run_until_parked();
    }
    // The first day, and then on to the last one.
    assert_eq!(day(cx), on("Saturday 15 May 2027", true));
    for key in ["pagedown", "pagedown", "down"] {
        press(key, cx);
    }
    assert_eq!(day(cx), on("Thursday 22 July 2027", false));
    press("enter", cx);
    assert!(in_field(&page, cx));
    let stay = Date::Range(Some(date(2027, 5, 15)), Some(date(2027, 7, 22)));
    assert_eq!(leaves(&page, cx), stay);
    assert_eq!(page.read_with(cx, |p, _| p.changes.borrow().clone()), [stay]);
    // A period that is not finished is dropped.
    for key in ["enter", "right", "enter", "escape"] {
        press(key, cx);
        cx.run_until_parked();
    }
    assert_eq!(leaves(&page, cx), stay);
    press("enter", cx);
    assert_eq!(day(cx), on("Saturday 15 May 2027", true));
}

#[gpui_kit::test]
fn the_keys_pass_by_a_disabled_day(cx: &mut TestAppContext) {
    let (page, cx) = trip(
        |window, cx| {
            let weekend = |day: &jiff::civil::Date| matches!(day.weekday(), Weekday::Saturday | Weekday::Sunday);
            let mut state = DatePickerState::new(window, cx).disabled_matcher(weekend);
            state.set_date(date(2027, 5, 14), window, cx);
            state
        },
        cx,
    );
    press("enter", cx);
    press("right", cx);
    assert_eq!(day(cx), on("Monday 17 May 2027", false));
    press("enter", cx);
    assert_eq!(leaves(&page, cx), Date::Single(Some(date(2027, 5, 17))));
}

#[gpui_kit::test]
fn a_calendar_with_a_time_stays_open_and_tab_reaches_the_time(cx: &mut TestAppContext) {
    let (page, cx) = trip(
        |window, cx| {
            let mut state = DatePickerState::new(window, cx).time_precision(TimePrecision::Minute);
            state.set_date(date(2027, 5, 14), window, cx);
            state
        },
        cx,
    );
    for key in ["enter", "right", "enter"] {
        press(key, cx);
        cx.run_until_parked();
    }
    assert_eq!(day(cx), on("Saturday 15 May 2027", true));
    for key in ["tab", "1", "8"] {
        press(key, cx);
        cx.run_until_parked();
    }
    assert!(day(cx).is_some());
    press("enter", cx);
    assert_eq!(day(cx), None);
    assert!(in_field(&page, cx));
    let at = page.read_with(cx, |p, cx| p.leaves.read(cx).date_time().start());
    assert_eq!(at, Some(date(2027, 5, 15).at(18, 0, 0, 0)));
}

#[gpui_kit::test]
fn tab_closes_the_calendar_and_goes_on(cx: &mut TestAppContext) {
    let (page, cx) = trip(friday, cx);
    press("enter", cx);
    press("tab", cx);
    assert_eq!(day(cx), None);
    assert!(cx.update(|window, cx| page.read(cx).note.focus_handle(cx).is_focused(window)));
    press("shift-tab", cx);
    press("enter", cx);
    press("shift-tab", cx);
    assert_eq!(day(cx), None);
    assert!(in_field(&page, cx));
}

#[gpui_kit::test]
fn the_pointer_and_the_keys_work_on_the_same_calendar(cx: &mut TestAppContext) {
    let (page, cx) = trip(DatePickerState::range, cx);
    let at = |id: &'static str, cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.click(id, cx));
        cx.run_until_parked();
    };
    page.update_in(cx, |p, window, cx| {
        p.leaves.update(cx, |s, cx| {
            s.set_date((date(2027, 5, 14), date(2027, 5, 16)), window, cx)
        });
    });
    press("enter", cx);
    press("enter", cx);
    press("right", cx);
    press("right", cx);
    at("calendar-2027-05-20-0-3", cx);
    let stay = Date::Range(Some(date(2027, 5, 14)), Some(date(2027, 5, 20)));
    assert_eq!(leaves(&page, cx), stay);
    // The first day with the pointer, and the last with the keys.
    press("enter", cx);
    at("calendar-2027-05-04-0-1", cx);
    assert_eq!(day(cx), on("Tuesday 4 May 2027", true));
    press("down", cx);
    press("enter", cx);
    let stay = Date::Range(Some(date(2027, 5, 4)), Some(date(2027, 5, 11)));
    assert_eq!(leaves(&page, cx), stay);
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_buttons_for_the_months(cx: &mut TestAppContext) {
    let (_, cx) = trip(friday, cx);
    press("enter", cx);
    let names = named(cx);
    for (role, name) in [
        ("Grid", "Leaves"),
        ("Button", "Previous month"),
        ("Button", "Next month"),
    ] {
        assert!(names.contains(&(role.into(), name.into())), "no {name}: {names:?}");
    }
}

// A page with a palette that `find` opens, in a dialog when `inside`.
struct Finds {
    page: FocusHandle,
    note: FocusHandle,
    said: Vec<&'static str>,
    dialog: bool,
    inside: bool,
    open: bool,
}

impl Render for Finds {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let does = |act: fn(&mut Finds)| {
            let this = this.clone();
            move |cx: &mut App| {
                this.update(cx, |f, cx| {
                    act(f);
                    cx.notify();
                })
            }
        };
        let (find, behind, close, leave) = (
            does(|f| f.open = true),
            does(|f| f.said.push("behind")),
            does(|f| f.open = false),
            does(|f| f.dialog = false),
        );
        let (new, export) = (does(|f| f.said.push("new")), does(|f| f.said.push("export")));
        let note = self.note.clone();
        let palette = self.open.then(|| {
            CommandPalette::new("commands", move |_, cx| close(cx))
                .command(
                    Command::new("New trip", "add", move |_, cx| new(cx))
                        .group("Trips")
                        .keys("f2"),
                )
                .command(Command::new("Export", "file", move |_, cx| export(cx)).group("Trips"))
                .command(Command::new("Write a note", "", move |window, cx| {
                    note.focus(window, cx)
                }))
        });
        let mut inner = Some(
            div()
                .child(Button::new("find", "Find").on_click(move |_, _, cx| find(cx)))
                .child(Button::new("behind", "Behind").on_click(move |_, _, cx| behind(cx)))
                .children(palette),
        );
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.page))
            .child(div().id("note").track_focus(&self.note))
            .when(self.dialog, |d| {
                d.child(Modal::new("trip", "Trip", move |_, _, cx| leave(cx)).children(inner.take_if(|_| self.inside)))
            })
            .children(inner)
    }
}

fn finds(dialog: bool, inside: bool, cx: &mut TestAppContext) -> (Entity<Finds>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            cx.new(|cx| Finds {
                page,
                note: cx.focus_handle(),
                said: vec![],
                dialog,
                inside,
                open: false,
            })
        })
    });
    let (handle, finds) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (finds, cx)
}

fn is_open(finds: &Entity<Finds>, cx: &VisualTestContext) -> bool {
    finds.read_with(cx, |f, _| f.open)
}

const PALETTE_FIELD: &str = "Find a command";

#[gpui_kit::test]
fn tab_stays_in_a_command_palette_and_escape_closes_it(cx: &mut TestAppContext) {
    let (page, cx) = finds(false, false, cx);
    press("tab", cx);
    press("enter", cx);
    assert!(is_open(&page, cx));
    for key in ["tab", "tab", "shift-tab", "shift-tab", "shift-tab"] {
        press(key, cx);
        assert_eq!(focused_name(cx), PALETTE_FIELD, "after {key}");
    }
    press("escape", cx);
    assert!(!is_open(&page, cx));
    assert_eq!(focused_name(cx), "Find");
    // Enter after Tab runs the marked command, and not the button behind it.
    press("enter", cx);
    press("tab", cx);
    press("enter", cx);
    assert!(!is_open(&page, cx));
    assert_eq!(page.read_with(cx, |f, _| f.said.clone()), ["new"]);
    assert_eq!(focused_name(cx), "Find");
}

#[gpui_kit::test]
fn escape_closes_a_command_palette_from_beside_its_field(cx: &mut TestAppContext) {
    let (page, cx) = finds(false, false, cx);
    press("tab", cx);
    press("enter", cx);
    cx.simulate_input("xyz");
    cx.run_until_parked();
    // The text for no result.
    let at = cx.update(|window, _| {
        let size = window.viewport_size();
        point(size.width / 2., size.height * 0.12 + px(75.))
    });
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert!(is_open(&page, cx));
    assert_ne!(focused_name(cx), PALETTE_FIELD);
    press("tab", cx);
    assert_eq!(focused_name(cx), PALETTE_FIELD);
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    // The first clears what was typed.
    press("escape", cx);
    assert!(is_open(&page, cx));
    press("escape", cx);
    assert!(!is_open(&page, cx));
    assert_eq!(focused_name(cx), "Find");
    assert!(page.read_with(cx, |f, _| f.said.is_empty()));
}

#[gpui_kit::test]
fn a_command_palette_runs_a_command_with_the_keys(cx: &mut TestAppContext) {
    let (page, cx) = finds(false, false, cx);
    press("tab", cx);
    for keys in [
        &["enter", "down", "enter"][..],
        &["enter", "down", "down", "up", "enter"],
    ] {
        for key in keys {
            press(key, cx);
        }
        assert!(!is_open(&page, cx));
        assert_eq!(focused_name(cx), "Find");
    }
    assert_eq!(page.read_with(cx, |f, _| f.said.clone()), ["export", "export"]);
    // A command that moves the focus.
    for key in ["enter", "up", "enter"] {
        press(key, cx);
    }
    assert!(!is_open(&page, cx));
    let note = page.read_with(cx, |f, _| f.note.clone());
    assert!(cx.update(|window, _| note.is_focused(window)));
}

fn gives_the_focus_back_to_a_dialog(inside: bool, cx: &mut TestAppContext) {
    let (page, cx) = finds(true, inside, cx);
    if !inside {
        page.update(cx, |f, cx| {
            f.open = true;
            cx.notify();
        });
        cx.run_until_parked();
    } else {
        press("tab", cx);
        press("tab", cx);
        assert_eq!(focused_name(cx), "Find");
        press("enter", cx);
    }
    assert!(is_open(&page, cx));
    press("tab", cx);
    assert_eq!(focused_name(cx), PALETTE_FIELD);
    press("escape", cx);
    assert!(!is_open(&page, cx));
    assert!(page.read_with(cx, |f, _| f.dialog), "the dialog stays open");
    assert_eq!(focused_name(cx), if inside { "Find" } else { "Trip" });
    press("escape", cx);
    assert!(!page.read_with(cx, |f, _| f.dialog));
}

#[gpui_kit::test]
fn a_command_palette_in_a_dialog_gives_the_focus_back_to_it(cx: &mut TestAppContext) {
    gives_the_focus_back_to_a_dialog(true, cx);
}

#[gpui_kit::test]
fn a_command_palette_over_a_dialog_gives_the_focus_back_to_it(cx: &mut TestAppContext) {
    gives_the_focus_back_to_a_dialog(false, cx);
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_results_of_a_command_palette(cx: &mut TestAppContext) {
    let (_, cx) = finds(false, false, cx);
    let news = |cx: &mut VisualTestContext| -> Vec<String> {
        let all = named(cx).into_iter().filter(|(role, _)| role == "Status");
        all.map(|(_, name)| name).collect()
    };
    let wait = |ms: u64, cx: &mut VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    let nothing = "No command has that name";
    press("tab", cx);
    press("enter", cx);
    wait(2000, cx);
    assert!(news(cx).is_empty(), "silent as it opens");
    // The groups of the two commands that have one, and the keys of the first.
    assert_eq!(texts(cx), ["F2", "Trips", "Trips"]);
    // One command, one command, none.
    for letter in ["x", "p", "q"] {
        cx.simulate_input(letter);
        wait(300, cx);
        assert!(news(cx).is_empty(), "after {letter}");
    }
    assert_eq!(texts(cx), [nothing]);
    wait(500, cx);
    assert_eq!(news(cx), [nothing]);
    press("backspace", cx);
    wait(800, cx);
    assert_eq!(news(cx), ["1 command"]);
    press("escape", cx);
    wait(800, cx);
    assert_eq!(news(cx), ["3 commands"]);
}

// A palette with more commands than a window is high. The last one has a long name and a shortcut.
fn many_commands(_: &Page, page: &Entity<Page>) -> AnyElement {
    let command = |i: usize| {
        let (page, name) = (page.clone(), command_name(i));
        let command = Command::new(name.clone(), "file", move |_, cx| say(&page, name.clone(), cx));
        match i {
            0..15 => command.group("Trips"),
            29 => command.group("Go to").keys("secondary-shift-n"),
            _ => command.group("Go to"),
        }
    };
    CommandPalette::new("many", |_, _| ())
        .commands((0..30).map(command))
        .into_any_element()
}

fn command_name(i: usize) -> String {
    match i {
        29 => "Show the harbour and the walk along the river".into(),
        _ => format!("Command {i}"),
    }
}

#[gpui_kit::test]
fn a_command_palette_stands_in_a_small_window(cx: &mut TestAppContext) {
    let row = |i: usize, cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.find_by_label(&command_name(i)).bounds()
        })
    };
    for (wide, high) in [(800., 400.), (320., 240.), (240., 300.)] {
        let (page, cx) = shown(many_commands, cx);
        let room = size(px(wide), px(high));
        cx.simulate_resize(room);
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let card = bounds_of("palette-card", cx);
        assert!(in_window(card, room), "{card:?} in {room:?}");
        assert!(card.bottom() <= room.height - tokens::SPACE_24, "{card:?} in {room:?}");
        // Up from the first goes to the last, and down from there to the first again and through all.
        let steps = std::iter::once(("up", 29)).chain((0..30).map(|i| ("down", i)));
        for (key, i) in steps {
            press(key, cx);
            let b = row(i, cx);
            assert!(b.size.height > px(20.), "{i}: {b:?}");
            assert!(b.is_contained_within(&card), "{i} is at {b:?} in {card:?}");
        }
        press("enter", cx);
        assert_eq!(said(&page, cx), [command_name(29)]);
        // The list keeps its place while it gets shorter.
        cx.simulate_input("command 1");
        cx.run_until_parked();
        assert_eq!(bounds_of("palette-card", cx).top(), card.top());
        cx.simulate_input("2");
        cx.run_until_parked();
        let short = bounds_of("palette-card", cx);
        assert!(short.top() == card.top() && short.bottom() < card.bottom(), "{short:?}");
    }
}

#[gpui_kit::test]
fn a_command_palette_is_as_high_as_before_in_a_large_window(cx: &mut TestAppContext) {
    let (_, cx) = shown(many_commands, cx);
    for high in [500., 600., 1000.] {
        cx.simulate_resize(size(px(800.), px(high)));
        cx.run_until_parked();
        let card = bounds_of("palette-card", cx);
        assert_eq!(card.top(), px(high * 0.12));
        assert_eq!(card.size.height, px(395.), "{high}");
    }
}

fn trip_entries(page: &Entity<Page>) -> Vec<Entry> {
    let entry = |name: &'static str| {
        let page = page.clone();
        Entry::new(name, "", move |_, cx| say(&page, name, cx))
    };
    vec![entry("Rename"), entry("Delete").danger()]
}

// Every button that opens a menu, between two others.
fn menu_buttons(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entries = || trip_entries(page);
    let people = ("3 people".into(), "Who is here".into());
    let buttons = [
        menu::select("order", "Newest", Rc::new(entries())).into_any_element(),
        menu::filter("filter", entries()).into_any_element(),
        menu::more("more", entries()).into_any_element(),
        menu::count("who", people.0, people.1, entries(), dark().fg).into_any_element(),
        menu::button("oslo", Rc::new(entries())).of("Oslo").into_any_element(),
        Button::new("book", "Book now").others(entries()).into_any_element(),
    ];
    div()
        .child(Button::new("before", "Before"))
        .children(buttons)
        .child(Button::new("after", "After"))
        .into_any_element()
}

fn menus_open(cx: &mut VisualTestContext) -> usize {
    told("Menu", cx).len()
}

#[gpui_kit::test]
fn tab_closes_a_menu_and_goes_on_from_its_button(cx: &mut TestAppContext) {
    let (page, cx) = shown(menu_buttons, cx);
    cx.simulate_accessibility_activation();
    let order = [
        "Before",
        "Newest",
        "Filter",
        "More",
        "3 people",
        "More for Oslo",
        "Book now",
        // The arrow of the split button.
        "More",
        "After",
    ];
    press("tab", cx);
    for around in order.windows(3) {
        let [before, name, after] = around else { unreachable!() };
        press("tab", cx);
        assert_eq!(focused_name(cx), *name);
        if *name == "Book now" {
            continue;
        }
        for (key, back, to) in [("tab", "shift-tab", after), ("shift-tab", "tab", before)] {
            press("enter", cx);
            press("down", cx);
            assert_eq!(menus_open(cx), 1, "{name}");
            press(key, cx);
            assert_eq!(menus_open(cx), 0, "{name}: {key}");
            assert_eq!(focused_name(cx), *to, "{name}: {key}");
            press(back, cx);
            assert_eq!(focused_name(cx), *name, "{name}: {back}");
        }
    }
    assert!(said(&page, cx).is_empty());
}

#[gpui_kit::test]
fn tab_goes_on_from_the_button_of_a_menu_that_a_click_opened(cx: &mut TestAppContext) {
    let (_, cx) = shown(menu_buttons, cx);
    cx.simulate_accessibility_activation();
    for (name, key, to) in [("Newest", "tab", "Filter"), ("3 people", "shift-tab", "More")] {
        let at = cx.update(|window, cx| {
            window.render_frame(cx);
            window.find_by_label(name).bounds().center()
        });
        cx.simulate_click(at, Default::default());
        cx.run_until_parked();
        assert_eq!(menus_open(cx), 1, "{name}");
        press(key, cx);
        assert_eq!(menus_open(cx), 0, "{name}");
        assert_eq!(focused_name(cx), to);
    }
}

#[gpui_kit::test]
fn tab_closes_a_menu_in_a_toolbar_and_leaves_the_toolbar(cx: &mut TestAppContext) {
    for (key, to) in [("tab", "after"), ("shift-tab", "before")] {
        let (page, cx) = shown(tools, cx);
        cx.simulate_accessibility_activation();
        for key in ["tab", "tab", "end", "left", "enter"] {
            press(key, cx);
        }
        assert_eq!(menus_open(cx), 1);
        press(key, cx);
        assert_eq!(menus_open(cx), 0);
        press("enter", cx);
        assert_eq!(said(&page, cx), [to]);
    }
}

#[gpui_kit::test]
fn tab_closes_a_menu_in_a_dialog_and_stays_in_the_dialog(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let close = page.clone();
            let trip = Modal::new("trip", "New trip", move |_, _, cx| say(&close, "closed", cx))
                .child(menu::more("more", trip_entries(page)));
            div()
                .child(Button::new("behind", "Behind"))
                .child(trip)
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let reach = |cx: &mut VisualTestContext| {
        for _ in 0..4 {
            if focused_name(cx) == "More" {
                return;
            }
            press("tab", cx);
        }
        panic!("Tab does not reach the menu");
    };
    for key in ["tab", "shift-tab"] {
        reach(cx);
        press("enter", cx);
        assert_eq!(menus_open(cx), 1);
        press(key, cx);
        assert_eq!(menus_open(cx), 0);
        assert_eq!(focused_name(cx), "Close", "{key}");
    }
    reach(cx);
    for key in ["enter", "end", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Delete"]);
}

fn rows_with_menus(_: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let c = dark();
    let rows = ["Oslo", "Bergen", "Molde"].map(|name| {
        let entries = Rc::new(trip_entries(page));
        let row = kit::row(name, &c)
            .child(name)
            .child(menu::button(name, entries.clone()).of(name))
            .on_click(sayer(page, name));
        menu::on_right_click(name, kit::stop(row, &c, cx), entries)
    });
    div()
        .child(Button::new("before", "Before").on_click(sayer(page, "before")))
        .child(keys::over(div(), "Trips", None).children(rows))
        .child(Button::new("after", "After").on_click(sayer(page, "after")))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_closes_the_menu_of_a_row_and_goes_on_from_the_row(cx: &mut TestAppContext) {
    let (page, cx) = listed(rows_with_menus, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    goes(
        &[("tab", "before"), ("tab", "after"), ("tab", "Oslo"), ("down", "Bergen")],
        &page,
        cx,
    );
    press("tab", cx);
    for (key, at) in [("shift-tab", "Bergen"), ("tab", "before")] {
        assert_eq!(focused_name(cx), "More for Bergen");
        press("enter", cx);
        assert_eq!(menus_open(cx), 1);
        press(key, cx);
        assert_eq!(menus_open(cx), 0);
        press("enter", cx);
        assert_eq!(said(&page, cx).last().map(String::as_str), Some(at), "{key}");
        press("tab", cx);
    }
}

#[gpui_kit::test]
fn tab_closes_the_menu_of_a_right_click(cx: &mut TestAppContext) {
    let (page, cx) = listed(rows_with_menus, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    goes(&[("tab", "before"), ("tab", "after"), ("tab", "Oslo")], &page, cx);
    let right_click = |cx: &mut VisualTestContext| {
        let row = cx.update(|window, cx| {
            window.render_frame(cx);
            window.find_all_by_label("More for Bergen")[0].bounds()
        });
        let at = point(px(20.), row.center().y);
        cx.simulate_mouse_down(at, MouseButton::Right, Default::default());
        cx.simulate_mouse_up(at, MouseButton::Right, Default::default());
        cx.run_until_parked();
        assert_eq!(menus_open(cx), 1);
    };
    // The press puts the focus on the row, and the list comes after the other controls.
    for (key, at) in [("tab", "More for Bergen"), ("shift-tab", "After")] {
        right_click(cx);
        press(key, cx);
        assert_eq!(menus_open(cx), 0);
        assert_eq!(focused_name(cx), at, "{key}");
    }
    right_click(cx);
    for key in ["end", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx).last().map(String::as_str), Some("Delete"));
}

#[gpui_kit::test]
fn shift_f10_opens_the_menu_of_the_focused_row(cx: &mut TestAppContext) {
    let (page, cx) = listed(rows_with_menus, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    goes(
        &[("tab", "before"), ("tab", "after"), ("tab", "Oslo"), ("end", "Molde")],
        &page,
        cx,
    );
    press("shift-f10", cx);
    assert_eq!(menus_open(cx), 1);
    // In the menu these keys are the menu's.
    press("home", cx);
    assert_eq!(menus_open(cx), 1);
    press("escape", cx);
    assert_eq!(menus_open(cx), 0);
    goes(&[("up", "Bergen"), ("down", "Molde")], &page, cx);
    press("shift-f10", cx);
    press("escape", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx).last().map(String::as_str), Some("Molde"));
}

fn grouped_menu(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entry = |name: &'static str| {
        let page = page.clone();
        Entry::new(name, "", move |_, cx| say(&page, name, cx))
    };
    let entries = vec![
        entry("Rename").keys("f2").group("Export this"),
        entry("Copy link"),
        entry("Copy text").apart(),
        entry("Export").group("All trips"),
        entry("Copy all"),
        entry("Delete").danger(),
    ];
    menu::more("more", entries).into_any_element()
}

#[gpui_kit::test]
fn home_end_and_letters_move_in_a_menu_with_groups(cx: &mut TestAppContext) {
    let (page, cx) = shown(grouped_menu, cx);
    press("tab", cx);
    let ways: [(&[&str], &str); 12] = [
        (&["end"], "Delete"),
        (&["end", "home"], "Rename"),
        (&["end", "down"], "Rename"),
        (&["home", "up"], "Delete"),
        (&["e"], "Export"),
        (&["c"], "Copy link"),
        (&["c", "c"], "Copy text"),
        (&["c", "c", "c", "c"], "Copy link"),
        (&["c", "o", "p", "y", "space", "a"], "Copy all"),
        (&["down", "down", "c"], "Copy text"),
        (&["home", "z"], "Rename"),
        (&["shift-d"], "Delete"),
    ];
    for (keys, name) in ways {
        press("enter", cx);
        for key in keys {
            cx.simulate_keystrokes(key);
        }
        press("enter", cx);
        assert_eq!(said(&page, cx).last().map(String::as_str), Some(name), "{keys:?}");
    }
    assert_eq!(said(&page, cx).len(), ways.len());
}

#[gpui_kit::test]
fn letters_go_to_an_entry_after_the_pointer_marked_another(cx: &mut TestAppContext) {
    let (page, cx) = shown(grouped_menu, cx);
    cx.simulate_accessibility_activation();
    for key in ["tab", "enter", "down"] {
        press(key, cx);
    }
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label("Copy all").bounds().center()
    });
    cx.simulate_mouse_move(at, None, Default::default());
    cx.run_until_parked();
    for key in ["c", "c", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Copy text"]);
}

#[gpui_kit::test]
fn the_keys_scroll_a_long_menu(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let people = (0..40).map(|i| {
                let page = page.clone();
                let name = format!("{} {i}", if i == 30 { "Zoe" } else { "Ada" });
                Entry::toggle(name.clone(), i == 0, move |_, cx| say(&page, name.clone(), cx))
            });
            let c = dark();
            menu::count("who", "40 people".into(), "Who is here".into(), people.collect(), c.fg).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for key in ["tab", "enter"] {
        press(key, cx);
    }
    for (key, name) in [("end", "Ada 39"), ("home", "Ada 0"), ("z", "Zoe 30")] {
        press(key, cx);
        let (menu, entry) = cx.update(|window, cx| {
            window.render_frame(cx);
            let menu = window.find("popup-menu").bounds();
            (menu, window.find_by_label(name).bounds())
        });
        assert!(
            menu.top() <= entry.top() && entry.bottom() <= menu.bottom(),
            "{name}: {entry:?} in {menu:?}"
        );
    }
    press("enter", cx);
    assert_eq!(said(&page, cx), ["Zoe 30"]);
}

#[gpui_kit::test]
fn a_button_that_is_disabled_keeps_the_focus_until_tab(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let at = state.said.last().map_or(1, |s| s.parse().unwrap_or(1));
            let (pick, off) = (page.clone(), page.clone());
            let toggle = move |_: &_, _: &mut _, cx: &mut App| {
                off.update(cx, |p, cx| {
                    p.open = true;
                    cx.notify();
                });
            };
            div()
                .child(Button::new("before", "Before"))
                .child(Pagination::new("pages", at, 3).on_pick(move |to, _, cx| say(&pick, to.to_string(), cx)))
                .child(
                    Button::new("send", "Send")
                        .disabled(state.open)
                        .on_click(toggle.clone()),
                )
                .child(
                    IconButton::new("bin", "Delete", "trash")
                        .disabled(state.open)
                        .on_click(toggle),
                )
                .child(Button::new("after", "After"))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let to = |name: &str, cx: &mut VisualTestContext| {
        for _ in 0..12 {
            if focused_name(cx) == name {
                return;
            }
            press("tab", cx);
        }
        panic!("Tab does not reach {name}");
    };
    for (name, next, before) in [("Next page", "Send", "Page 3"), ("Previous page", "Page 1", "Before")] {
        to(name, cx);
        for _ in 0..3 {
            press("enter", cx);
        }
        assert_eq!(focused_name(cx), name);
        press("tab", cx);
        assert_eq!(focused_name(cx), next);
        // Now it is passed.
        press("shift-tab", cx);
        assert_eq!(focused_name(cx), before);
    }
    assert_eq!(said(&page, cx), ["2", "1", "0"]);
    for (name, key, next) in [("Send", "tab", "After"), ("Delete", "shift-tab", "Page 3")] {
        page.update(cx, |p, cx| {
            p.open = false;
            p.said = vec!["2".into()];
            cx.notify();
        });
        cx.run_until_parked();
        to(name, cx);
        press("enter", cx);
        page.read_with(cx, |p, _| assert!(p.open));
        assert_eq!(focused_name(cx), name);
        press(key, cx);
        assert_eq!(focused_name(cx), next);
    }
}

#[gpui_kit::test]
fn numbers_and_a_split_button_keep_the_focus_as_they_are_disabled(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let (pick, send) = (page.clone(), page.clone());
            let busy = !state.said.is_empty();
            div()
                .child(
                    Pagination::new("pages", 0, 3)
                        .disabled(busy)
                        .on_pick(move |to, _, cx| say(&pick, to.to_string(), cx)),
                )
                .child(Button::new("send", "Send").disabled(busy).others(vec![Entry::new(
                    "Later",
                    "",
                    move |_, cx| say(&send, "later", cx),
                )]))
                .child(Button::new("after", "After"))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let number: &[&'static str] = &["tab", "tab", "enter"];
    let arrow: &[&'static str] = &["tab", "tab", "tab", "tab", "tab", "tab", "enter", "down", "enter"];
    for (keys, word, name) in [(number, "1", "Page 2"), (arrow, "later", "More")] {
        page.update(cx, |p, cx| {
            p.said.clear();
            cx.notify();
        });
        cx.run_until_parked();
        let focus = page.read_with(cx, |p, _| p.focus.clone());
        cx.update(|window, cx| focus.focus(window, cx));
        cx.run_until_parked();
        for key in keys {
            press(key, cx);
        }
        assert_eq!(said(&page, cx), [word]);
        assert_eq!(focused_name(cx), name);
        press("tab", cx);
        assert_eq!(focused_name(cx), "After");
    }
}

// What is open over a page, one after the other.
struct Steps {
    page: FocusHandle,
    at: &'static str,
    said: Vec<&'static str>,
}

impl Render for Steps {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let to = |at: &'static str| {
            let this = this.clone();
            move |cx: &mut App| {
                this.update(cx, |s, cx| {
                    s.at = at;
                    s.said.push(at);
                    cx.notify();
                })
            }
        };
        let button = |id: &'static str, at: &'static str| {
            let go = to(at);
            Button::new(id, id).on_click(move |_, _, cx| go(cx))
        };
        let inside = [button("Ask", "ask"), button("Edit", "form")];
        let changed = this.clone();
        let more = popover("options", Button::new("Options", "Options"), move |_, _| {
            div().children(inside.clone())
        })
        .open(self.at == "popover")
        .on_open_change(move |open, _, cx| {
            changed.update(cx, |s, cx| {
                s.at = if *open { "popover" } else { "" };
                cx.notify();
            })
        });
        let (menu, palette) = (to("form"), to("form"));
        let close = || {
            let close = to("");
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| close(cx)
        };
        let leave = to("");
        let over = match self.at {
            "ask" => Some(kit::dialog("ask", "Drop it?", "It is gone.", "Drop", close(), close()).into_any_element()),
            "form" => Some(
                Modal::new("form", "Trip", close())
                    .child(button("Next", "second"))
                    .child(button("Drop", "ask"))
                    .into_any_element(),
            ),
            "second" => Some(
                Modal::new("second", "Trip again", close())
                    .child(button("Ask again", "ask"))
                    .into_any_element(),
            ),
            "find" => Some(
                CommandPalette::new("find", move |_, cx| leave(cx))
                    .command(Command::new("Edit", "", move |_, cx| palette(cx)))
                    .into_any_element(),
            ),
            _ => None,
        };
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.page))
            .child(more)
            .child(button("Find", "find"))
            .child(menu::more("menu", vec![Entry::new("Edit", "", move |_, cx| menu(cx))]))
            .child(button("Behind", "behind"))
            .children(over)
    }
}

fn steps(cx: &mut TestAppContext) -> (Entity<Steps>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            cx.new(|_| Steps {
                page,
                at: "",
                said: vec![],
            })
        })
    });
    let (handle, steps) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (steps, cx)
}

#[gpui_kit::test]
fn the_focus_goes_back_past_a_part_that_is_gone(cx: &mut TestAppContext) {
    // The keys from the page on, what is open by then, and where the focus is after Escape and one more Tab.
    let runs: [(&[&'static str], _, _, _); 7] = [
        (&["tab", "enter", "tab", "enter"], "ask", "Options", "Find"),
        (&["tab", "enter", "tab", "tab", "enter"], "form", "Options", "Find"),
        // One dialog takes the place of the other, and then the question.
        (
            &["tab", "enter", "tab", "tab", "enter", "tab", "tab", "enter"],
            "second",
            "Options",
            "Find",
        ),
        (
            &["tab", "enter", "tab", "tab", "enter", "tab", "tab", "tab", "enter"],
            "ask",
            "Options",
            "Find",
        ),
        (
            &[
                "tab", "enter", "tab", "tab", "enter", "tab", "tab", "enter", "tab", "tab", "enter",
            ],
            "ask",
            "Options",
            "Find",
        ),
        (&["tab", "tab", "enter", "enter"], "form", "Find", "More"),
        (
            &["tab", "tab", "tab", "enter", "down", "enter"],
            "form",
            "More",
            "Behind",
        ),
    ];
    for (keys, at, back, next) in runs {
        let (page, cx) = steps(cx);
        for key in keys {
            press(key, cx);
        }
        page.read_with(cx, |s, _| assert_eq!(s.at, at, "{keys:?}"));
        press("escape", cx);
        page.read_with(cx, |s, _| assert_eq!(s.at, "", "{keys:?}"));
        assert_eq!(focused_name(cx), back, "{keys:?}");
        press("tab", cx);
        assert_eq!(focused_name(cx), next, "{keys:?}");
    }
}

#[gpui_kit::test]
fn a_question_from_a_popover_keeps_tab_and_takes_an_answer(cx: &mut TestAppContext) {
    let (page, cx) = steps(cx);
    for key in ["tab", "enter", "tab", "enter", "tab", "tab", "enter"] {
        press(key, cx);
    }
    page.read_with(cx, |s, _| assert_eq!((s.at, &s.said[..]), ("", &["ask", ""][..])));
    assert_eq!(focused_name(cx), "Options");
}

// Tags in two groups with a button between, and in two rows.
fn tags(state: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let tag = |name: &'static str| {
        let (this, field) = (page.clone(), state.field.clone());
        let moves = state.open;
        (!state.said.iter().any(|s| s == name)).then(|| {
            Tag::new(name, name).on_remove(move |_, window, cx| {
                if moves {
                    field.focus(window, cx);
                }
                say(&this, name, cx);
            })
        })
    };
    let c = dark();
    let row = |id: &'static str, names: [&'static str; 2]| {
        kit::stop(
            kit::row(id, &c)
                .aria_label(id)
                .children(names.map(tag).into_iter().flatten()),
            &c,
            cx,
        )
    };
    let rows = div()
        .id("rows")
        .child(row("Oslo", ["e", "f"]))
        .child(row("Bergen", ["g", "h"]));
    div()
        .child(div().id("field").track_focus(&state.field))
        .children(["a", "b", "c"].map(tag).into_iter().flatten())
        .child(Button::new("between", "Between"))
        .children(tag("d"))
        .child(keys::over(rows, "Rows of tags", None))
        .into_any_element()
}

#[gpui_kit::test]
fn the_focus_goes_to_the_tag_beside_one_that_goes(cx: &mut TestAppContext) {
    let (page, cx) = listed(tags, cx);
    cx.simulate_accessibility_activation();
    for (key, name) in [
        ("tab", "Remove a"),
        ("tab", "Remove b"),
        ("enter", "Remove c"),
        // The last of its group.
        ("enter", "Remove a"),
        ("tab", "Between"),
        ("shift-tab", "Remove a"),
        // Down to the last tag of a row.
        ("tab", "Between"),
        ("tab", "Remove d"),
        ("tab", "Oslo"),
        ("tab", "Remove e"),
        ("tab", "Remove f"),
        ("enter", "Remove e"),
        ("tab", "Remove a"),
    ] {
        press(key, cx);
        assert_eq!(focused_name(cx), name, "after {key}");
    }
    assert_eq!(said(&page, cx), ["b", "c", "f"]);
    // The last one of all leaves the focus nowhere, and Tab starts at the top.
    press("enter", cx);
    press("tab", cx);
    assert_eq!(focused_name(cx), "Between");
}

#[gpui_kit::test]
fn an_app_that_moves_the_focus_as_a_tag_goes_keeps_it_there(cx: &mut TestAppContext) {
    let (page, cx) = listed(tags, cx);
    page.update(cx, |p, _| p.open = true);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["a"]);
    let field = page.read_with(cx, |p, _| p.field.clone());
    assert!(cx.update(|window, _| field.is_focused(window)));
}

#[gpui_kit::test]
fn tab_starts_again_when_what_had_the_focus_is_gone(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            div()
                .child(Button::new("first", "First"))
                .children((!state.open).then(|| div().id("field").track_focus(&state.field)))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let field = page.read_with(cx, |p, _| p.field.clone());
    cx.update(|window, cx| field.focus(window, cx));
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    press("tab", cx);
    assert_eq!(focused_name(cx), "First");
}

// A slider with one handle, one that is off and one with two, in a page whose rows take the arrows.
struct Sliders {
    page: FocusHandle,
    volume: Entity<SliderState>,
    off: Entity<SliderState>,
    price: Entity<SliderState>,
    price_off: bool,
    heard: Vec<String>,
}

impl Render for Sliders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = dark();
        let row = kit::stop(kit::row("oslo", &c).child("Oslo").on_click(|_, _, _| ()), &c, cx);
        keys::over(div().id("page").track_focus(&self.page), "Trip", None)
            .child(Field::slider("Volume", &self.volume))
            .child(Field::slider("Off", &self.off).disabled(true))
            .child(Field::slider("Price", &self.price).disabled(self.price_off))
            .child(row)
    }
}

fn sliders(cx: &mut TestAppContext) -> (Entity<Sliders>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let page = cx.focus_handle();
            page.focus(window, cx);
            cx.new(|cx| {
                let price = cx.new(|_| SliderState::new().step(5.).default_value(20.0..60.0));
                cx.subscribe(&price, |sliders: &mut Sliders, _, e, _| {
                    sliders.heard.push(match e {
                        SliderEvent::Change(to) => format!("change {to}"),
                        SliderEvent::Release(to) => format!("release {to}"),
                    });
                })
                .detach();
                Sliders {
                    page,
                    volume: cx.new(|_| SliderState::new().default_value(40.)),
                    off: cx.new(|_| SliderState::new().default_value(20.0..60.0)),
                    price,
                    price_off: false,
                    heard: vec![],
                }
            })
        })
    });
    let (handle, sliders) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (sliders, cx)
}

// The tracks of the three.
fn tracks(cx: &mut VisualTestContext) -> [Bounds<Pixels>; 3] {
    let found = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_all("slider-bar-container")
    });
    let found: Vec<_> = found.iter().map(|track| track.bounds()).collect();
    found.try_into().unwrap()
}

fn range(sliders: &Entity<Sliders>, cx: &VisualTestContext) -> (f32, f32) {
    sliders.read_with(cx, |t, cx| {
        let value = t.price.read(cx).value();
        (value.start(), value.end())
    })
}

// Sliders whose texts are of many lengths.
struct Lengths(Vec<Entity<SliderState>>);

impl Render for Lengths {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let fields = self.0.iter().map(|state| Field::slider("Amount", state));
        div().flex().flex_col().children(fields)
    }
}

// The width of the track of each slider at each of its values.
fn track_widths(
    hooks: Hooks,
    sliders: Vec<(SliderState, Vec<SliderValue>)>,
    cx: &mut TestAppContext,
) -> Vec<Vec<Pixels>> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init_with(hooks, cx);
    });
    let (states, values): (Vec<_>, Vec<_>) = sliders.into_iter().unzip();
    let (page, cx) = cx.add_window_view(|_, cx| {
        let states = states.into_iter().map(|state| cx.new(|_| state));
        Lengths(states.collect())
    });
    let states = page.read_with(cx, |page, _| page.0.clone());
    let widths = states.iter().zip(values).enumerate().map(|(i, (state, values))| {
        let at_each = values.into_iter().map(|value| {
            cx.update(|window, cx| {
                state.update(cx, |state, cx| state.set_value(value, window, cx));
                window.render_frame(cx);
                window.find_all("slider-bar-container")[i].bounds().size.width
            })
        });
        at_each.collect()
    });
    widths.collect()
}

fn singles(values: &[f32]) -> Vec<SliderValue> {
    values.iter().map(|n| SliderValue::from(*n)).collect()
}

fn pairs(values: &[(f32, f32)]) -> Vec<SliderValue> {
    values.iter().map(|pair| SliderValue::from(*pair)).collect()
}

fn one_width(widths: &[Pixels]) -> Pixels {
    assert!(widths.iter().all(|w| *w == widths[0]), "{widths:?}");
    widths[0]
}

#[gpui_kit::test]
fn the_track_of_a_slider_keeps_its_width_at_every_value(cx: &mut TestAppContext) {
    let slider = |min, max, step| SliderState::new().min(min).max(max).step(step);
    let every: Vec<_> = (0..=100).map(|n| n as f32).collect();
    let sliders = vec![
        (slider(0., 100., 1.), singles(&every)),
        (slider(-100., 5., 5.), singles(&[5., 0., -5., -100.])),
        (slider(0., 1., 0.05), singles(&[0., 1., 0.5, 0.05])),
        // Stops anywhere, and one with more steps than are written.
        (slider(0., 1000., 0.), singles(&[0., 1000., 9.5, 999.99, 123.45])),
        (slider(-5., 100_000., 0.5), singles(&[0., -5., 99_999.5, 100_000.])),
        (
            slider(0., 3000., 100.).default_value(0.0..0.0),
            pairs(&[(0., 0.), (0., 900.), (900., 1000.), (3000., 3000.)]),
        ),
        (
            slider(-10., 10., 0.5).default_value(0.0..0.0),
            pairs(&[(0., 0.), (-10., 10.), (-9.5, -9.5), (10., 10.)]),
        ),
    ];
    let widths = track_widths(Hooks::default(), sliders, cx);
    let widths: Vec<_> = widths.iter().map(|widths| one_width(widths)).collect();
    // The longest text of the first is "100", of the second "−100" and of the sixth "3,000 - 3,000".
    let letter = widths[0] - widths[1];
    assert!(letter > px(0.));
    // The room is in whole pixels.
    assert!((widths[0] - widths[5] - letter * 10.).abs() <= px(3.), "{widths:?}");
}

#[gpui_kit::test]
fn the_track_of_a_slider_keeps_its_width_with_the_text_of_the_app(cx: &mut TestAppContext) {
    let hooks = Hooks {
        number_text: |n, _, _| match n {
            0. => "none at all".to_owned(),
            50. => "just about half of it".to_owned(),
            _ => format!("{n} %"),
        },
        ..Hooks::default()
    };
    let sliders = vec![
        (SliderState::new(), singles(&[0., 1., 50., 99., 100.])),
        (
            SliderState::new().default_value(0.0..0.0),
            pairs(&[(0., 0.), (0., 50.), (50., 50.), (99., 100.)]),
        ),
    ];
    for widths in track_widths(hooks, sliders, cx) {
        one_width(&widths);
    }
}

// An app may set a value that no step stops at. It fits, and the track does not change again after it.
#[gpui_kit::test]
fn a_slider_makes_room_for_a_value_between_its_steps(cx: &mut TestAppContext) {
    let slider = SliderState::new().step(5.).default_value(12.25);
    let widths = track_widths(Hooks::default(), vec![(slider, singles(&[12.25, 15., 100.]))], cx);
    one_width(&widths[0]);
}

#[gpui_kit::test]
fn tab_stops_at_each_handle_of_a_slider(cx: &mut TestAppContext) {
    let (sliders, cx) = sliders(cx);
    let steps = [
        ("tab", "Volume"),
        ("tab", "Price, lower value"),
        ("tab", "Price, upper value"),
        ("shift-tab", "Price, lower value"),
        ("shift-tab", "Volume"),
        ("tab", "Price, lower value"),
    ];
    for (key, name) in steps {
        press(key, cx);
        assert_eq!(focus_of(cx), ("Slider".to_owned(), name.to_owned()), "{key}");
    }
    // One that is disabled while it has the focus takes no more keys, and Tab goes on from it.
    sliders.update(cx, |t, cx| {
        t.price_off = true;
        cx.notify();
    });
    cx.run_until_parked();
    press("right", cx);
    assert_eq!(range(&sliders, cx), (20., 60.));
    press("shift-tab", cx);
    assert_eq!(focus_of(cx).1, "Volume");
    press("right", cx);
    assert_eq!(sliders.read_with(cx, |t, cx| t.volume.read(cx).value().end()), 41.);
    press("tab", cx);
    assert_ne!(focus_of(cx).0, "Slider");
}

#[gpui_kit::test]
fn the_keys_move_each_handle_of_a_slider_up_to_the_other(cx: &mut TestAppContext) {
    let (sliders, cx) = sliders(cx);
    press("tab", cx);
    let steps = [
        ("tab", (20., 60.)),
        ("right", (25., 60.)),
        ("up", (30., 60.)),
        ("left", (25., 60.)),
        ("down", (20., 60.)),
        ("pageup", (60., 60.)),
        ("right", (60., 60.)),
        ("pagedown", (10., 60.)),
        ("end", (60., 60.)),
        ("home", (0., 60.)),
        ("shift-right", (0., 60.)),
        ("tab", (0., 60.)),
        ("right", (0., 65.)),
        ("down", (0., 60.)),
        ("end", (0., 100.)),
        ("pagedown", (0., 50.)),
        ("home", (0., 0.)),
        ("left", (0., 0.)),
        ("pageup", (0., 50.)),
    ];
    for (i, (key, to)) in steps.into_iter().enumerate() {
        let before = range(&sliders, cx);
        sliders.update(cx, |t, _| t.heard.clear());
        press(key, cx);
        assert_eq!(range(&sliders, cx), to, "{key}, step {i}");
        let heard = sliders.read_with(cx, |t, _| t.heard.clone());
        let told = |word| format!("{word} {}..{}", to.0, to.1);
        let expected = if before == to {
            vec![]
        } else {
            vec![told("change"), told("release")]
        };
        assert_eq!(heard, expected, "{key}, step {i}");
    }
}

#[gpui_kit::test]
fn a_screen_reader_finds_both_values_of_a_slider(cx: &mut TestAppContext) {
    let (_, cx) = sliders(cx);
    press("tab", cx);
    press("tab", cx);
    press("right", cx);
    let number = |node: &serde_json::Value, key: &str| node["aria"][key].as_f64().unwrap();
    let mut found: Vec<_> = nodes(cx)
        .iter()
        .filter(|n| n["aria"]["role"] == "Slider")
        .map(|n| {
            let name = n["aria"]["label"].as_str().unwrap().to_owned();
            let ends = [
                number(n, "min_numeric_value"),
                number(n, "numeric_value"),
                number(n, "max_numeric_value"),
            ];
            (name, ends)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let expected = [
        ("Off, lower value", [0., 20., 60.]),
        ("Off, upper value", [20., 60., 100.]),
        ("Price, lower value", [0., 25., 60.]),
        ("Price, upper value", [25., 60., 100.]),
        ("Volume", [0., 40., 100.]),
    ];
    assert_eq!(found, expected.map(|(name, ends)| (name.to_owned(), ends)));
}

#[gpui_kit::test]
fn the_mouse_moves_a_handle_and_gives_it_the_focus(cx: &mut TestAppContext) {
    let (sliders, cx) = sliders(cx);
    let [_, off, bar] = tracks(cx);
    let at = |part: f32| point(bar.left() + bar.size.width * part, bar.center().y);
    // On the track, the nearer handle comes.
    for (part, to, name) in [(0.1, (10., 60.), "lower"), (0.8, (10., 80.), "upper")] {
        cx.simulate_click(at(part), Default::default());
        cx.run_until_parked();
        assert_eq!(range(&sliders, cx), to);
        assert_eq!(focus_of(cx).1, format!("Price, {name} value"));
    }
    // A handle stops at the other one while it is dragged, and says once that it was let go.
    sliders.update(cx, |t, _| t.heard.clear());
    cx.update(|window, cx| {
        window.pointer_move(at(0.1), None, cx);
        window.pointer_down(at(0.1), MouseButton::Left, cx);
        for part in [0.2, 0.3, 0.95] {
            window.pointer_move(at(part), Some(MouseButton::Left), cx);
        }
        window.pointer_up(at(0.95), MouseButton::Left, cx);
    });
    cx.run_until_parked();
    assert_eq!(range(&sliders, cx), (80., 80.));
    assert_eq!(focus_of(cx).1, "Price, lower value");
    let heard = sliders.read_with(cx, |t, _| t.heard.clone());
    assert_eq!(heard.last().unwrap(), "release 80..80");
    assert_eq!(heard.iter().filter(|h| h.starts_with("release")).count(), 1);
    // The next key goes to the handle that was dragged.
    press("left", cx);
    assert_eq!(range(&sliders, cx), (75., 80.));
    // One that is off stays as it is.
    cx.simulate_click(off.center(), Default::default());
    let value = sliders.read_with(cx, |t, cx| t.off.read(cx).value());
    assert_eq!((value.start(), value.end()), (20., 60.));
}

#[gpui_kit::test]
fn a_click_on_the_label_of_a_slider_focuses_its_first_handle(cx: &mut TestAppContext) {
    let (_, cx) = sliders(cx);
    let [volume, _, price] = tracks(cx);
    for (track, name) in [(price, "Price, lower value"), (volume, "Volume")] {
        // The label is right above the track.
        cx.simulate_click(track.origin + point(px(5.), px(-14.)), Default::default());
        cx.run_until_parked();
        assert_eq!(focus_of(cx).1, name);
    }
}

#[derive(Clone)]
struct Town {
    name: SharedString,
    full: bool,
}

impl SelectItem for Town {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.name.clone()
    }

    fn value(&self) -> &SharedString {
        &self.name
    }

    fn disabled(&self) -> bool {
        self.full
    }
}

type Towns = SearchableVec<Town>;

struct Journey {
    home: Entity<SelectState<Towns>>,
    away: Entity<SelectState<Towns>>,
    stops: Entity<ComboboxState<Towns>>,
    // What the select and the combobox told the app.
    told: Vec<String>,
}

impl Render for Journey {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(Field::select("Home", &self.home))
            .child(Field::select("Away", &self.away))
            .child(Field::combobox("Stops", &self.stops))
    }
}

// The first and the last town are full. Hamar is the home, and Oslo and Bergen are stops.
fn journey(cx: &mut TestAppContext) -> (Entity<Journey>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let towns = || {
                let names = ["Alta", "Bergen", "Bodø", "Hamar", "New Lund", "Nesbyen", "Oslo", "Voss"];
                let town = |name: &'static str| Town {
                    name: name.into(),
                    full: ["Alta", "Voss"].contains(&name),
                };
                SearchableVec::new(names.map(town).to_vec())
            };
            let home = cx.new(|cx| SelectState::new(towns(), Some(IndexPath::new(3)), window, cx));
            let away = cx.new(|cx| SelectState::new(towns(), None, window, cx).searchable(true));
            let stops = cx.new(|cx| {
                ComboboxState::new(towns(), vec![IndexPath::new(6), IndexPath::new(1)], window, cx)
                    .multiple(true)
                    .searchable(true)
            });
            cx.new(|cx| {
                cx.subscribe(&home, |this: &mut Journey, _, event, _| {
                    let SelectEvent::Confirm(town) = event;
                    this.told.push(town.clone().unwrap_or_default().to_string());
                })
                .detach();
                cx.subscribe(&stops, |this: &mut Journey, _, event, _| {
                    if let ComboboxEvent::Change(towns) = event {
                        this.told.push(towns.join(", "));
                    }
                })
                .detach();
                Journey {
                    home,
                    away,
                    stops,
                    told: vec![],
                }
            })
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (page, cx)
}

fn home(page: &Entity<Journey>, cx: &VisualTestContext) -> String {
    page.read_with(cx, |p, cx| p.home.read(cx).selected_value().unwrap().to_string())
}

fn pause(ms: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn home_end_and_letters_move_in_an_open_select(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    page.update_in(cx, |p, window, cx| p.home.update(cx, |s, cx| s.focus(window, cx)));
    for (keys, town) in [
        // Past Alta and Voss, which are full.
        (&["home"][..], "Bergen"),
        (&["end"], "Oslo"),
        (&["b"], "Bergen"),
        (&["b"], "Bodø"),
        (&["b", "b", "b"], "Bergen"),
        (&["h"], "Hamar"),
        (&["n"], "New Lund"),
        (&["n", "e", "s"], "Nesbyen"),
        (&["n", "e", "w", "space", "l"], "New Lund"),
        // Voss is full, and no name starts with x.
        (&["v"], "New Lund"),
        (&["x"], "New Lund"),
        (&["home", "down"], "Bodø"),
    ] {
        press("enter", cx);
        for key in keys {
            press(key, cx);
        }
        let before = page.read_with(cx, |p, _| p.told.len());
        press("enter", cx);
        assert_eq!(home(&page, cx), town, "after {keys:?}");
        assert_eq!(page.read_with(cx, |p, _| p.told.len()), before + 1, "after {keys:?}");
        pause(1100, cx);
    }
}

#[gpui_kit::test]
fn a_select_keeps_its_choice_until_enter(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    page.update_in(cx, |p, window, cx| p.home.update(cx, |s, cx| s.focus(window, cx)));
    for key in ["end", "o", "home"] {
        press("enter", cx);
        press(key, cx);
        assert_eq!(home(&page, cx), "Hamar", "after {key}");
        press("escape", cx);
        assert_eq!(home(&page, cx), "Hamar", "after {key} and Escape");
        pause(1100, cx);
    }
    // The mark is back on the choice.
    press("enter", cx);
    press("enter", cx);
    assert_eq!(home(&page, cx), "Hamar");
    assert_eq!(page.read_with(cx, |p, _| p.told.clone()), ["Hamar"]);
}

#[gpui_kit::test]
fn a_letter_opens_a_closed_select(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    page.update_in(cx, |p, window, cx| p.home.update(cx, |s, cx| s.focus(window, cx)));
    press("n", cx);
    press("e", cx);
    press("s", cx);
    assert_eq!(home(&page, cx), "Hamar");
    press("enter", cx);
    assert_eq!(home(&page, cx), "Nesbyen");
}

#[gpui_kit::test]
fn letters_in_a_list_with_a_search_field_go_to_it(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    let away = page.read_with(cx, |p, _| p.away.clone());
    // The first letter opens the list.
    away.update_in(cx, |s, window, cx| s.focus(window, cx));
    cx.simulate_keystrokes("s");
    cx.run_until_parked();
    cx.simulate_keystrokes("l home o");
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    let texts: Vec<_> = nodes(cx)
        .iter()
        .filter_map(|n| n["aria"]["value"].as_str().map(str::to_owned))
        .collect();
    assert!(texts.iter().any(|text| text == "osl"), "{texts:?}");
    press("enter", cx);
    let chosen = away.read_with(cx, |s, _| s.selected_value().cloned());
    assert_eq!(chosen.as_deref(), Some("Oslo"));
}

fn heard(cx: &mut VisualTestContext) -> Vec<String> {
    let all = named(cx).into_iter().filter(|(role, _)| role == "Status");
    all.map(|(_, name)| name).filter(|name| !name.is_empty()).collect()
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_results_of_a_combobox(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    cx.simulate_accessibility_activation();
    let stops = page.read_with(cx, |p, _| p.stops.clone());
    stops.update_in(cx, |s, window, cx| s.focus(window, cx));
    press("enter", cx);
    press("down", cx);
    pause(2000, cx);
    assert!(heard(cx).is_empty(), "silent as it opens");
    for _ in 0..3 {
        cx.simulate_input("z");
        pause(100, cx);
        assert!(heard(cx).is_empty(), "while it is typed");
    }
    assert!(texts(cx).contains(&"No results".to_owned()));
    pause(700, cx);
    assert_eq!(heard(cx), ["No results"]);
    for _ in 0..3 {
        press("backspace", cx);
    }
    pause(800, cx);
    assert_eq!(heard(cx), ["8 results"]);
    cx.simulate_input("b");
    pause(800, cx);
    // Bergen, Bodø and Nesbyen.
    assert_eq!(heard(cx), ["3 results"]);
    cx.simulate_input("o");
    pause(800, cx);
    assert_eq!(heard(cx), ["1 result"]);
    // The choice is as it was, and the app heard of no other.
    let chosen = |cx: &VisualTestContext| stops.read_with(cx, |s, _| s.selected_values().join(", "));
    assert_eq!(chosen(cx), "Oslo, Bergen");
    assert!(page.read_with(cx, |p, _| p.told.is_empty()));
    press("enter", cx);
    assert_eq!(chosen(cx), "Oslo, Bergen, Bodø");
    assert_eq!(heard(cx), ["1 result"]);
}

#[gpui_kit::test]
fn a_combobox_tells_no_number_of_entries_it_does_not_know(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    cx.simulate_accessibility_activation();
    let stops = page.read_with(cx, |p, _| p.stops.clone());
    stops.update_in(cx, |s, window, cx| s.focus(window, cx));
    press("enter", cx);
    cx.simulate_input("o");
    pause(800, cx);
    assert_eq!(heard(cx), ["3 results"]);
    // As an app does that searches by itself.
    let found = ["Bergen", "Oppdal", "Oslo", "Otta"].map(|name| Town {
        name: name.into(),
        full: false,
    });
    stops.update_in(cx, |s, window, cx| {
        s.set_items(SearchableVec::new(found.to_vec()), window, cx)
    });
    pause(800, cx);
    assert!(heard(cx).is_empty(), "{:?}", heard(cx));
}

const LONG: &str = "Everything to do and to see in Oslo in the first four days of May";

// How many tooltips show once the pointer has rested here.
fn rests(x: f32, y: f32, cx: &mut VisualTestContext) -> usize {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Default::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    tooltips(cx)
}

// Each part in a box of 240 by 100, first with short names and then with long ones.
fn boxed(draw: impl Fn(&'static str) -> AnyElement) -> AnyElement {
    let part = |(id, name)| div().id(id).w(px(240.)).h(px(100.)).child(draw(name));
    div()
        .children([("short", "Oslo"), ("long", LONG)].map(part))
        .into_any_element()
}

fn only_the_long_one(draw: Draw, spots: &[(f32, f32)], cx: &mut TestAppContext) {
    let (_, cx) = shown(draw, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    for (x, y) in spots {
        assert_eq!(rests(*x, *y, cx), 0, "short at {x}, {y}");
        assert_eq!(rests(*x, *y + 100., cx), 1, "long at {x}, {y}");
        assert_eq!(rests(600., 400., cx), 0, "beside {x}, {y}");
    }
}

#[gpui_kit::test]
fn a_cut_name_of_a_sidebar_shows_in_a_tooltip(cx: &mut TestAppContext) {
    // The heading of a group, and a row under it.
    let head = f32::from(tokens::SPACE_12 + tokens::H_NAV / 2.);
    let spots = [(40., head), (40., head + f32::from(tokens::H_NAV + tokens::SPACE_2))];
    let fixed: Draw = |_, _| {
        boxed(|name| {
            Sidebar::new(name, "Pages")
                .group(name, [SideItem::new("row", name).icon("globe").count(3)])
                .into_any_element()
        })
    };
    only_the_long_one(fixed, &spots, cx);
}

#[gpui_kit::test]
fn a_cut_name_of_a_sidebar_that_folds_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let head = f32::from(tokens::SPACE_12 + tokens::H_NAV / 2.);
    let folds: Draw = |_, _| {
        boxed(|name| {
            Sidebar::new(name, "Pages")
                .folds()
                .group(name, [SideItem::new("row", "Map")])
                .into_any_element()
        })
    };
    only_the_long_one(folds, &[(40., head)], cx);
}

#[gpui_kit::test]
fn a_cut_name_of_a_document_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let tabs: Draw = |_, _| {
        boxed(|name| {
            DocTabs::new("open", "Open trips", [DocTab::new(name).unsaved(true)], 0)
                .on_close(|_, _, _| {})
                .into_any_element()
        })
    };
    only_the_long_one(tabs, &[(30., 15.)], cx);
}

#[gpui_kit::test]
fn cut_text_of_rows_and_facts_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let lines: Draw = |_, _| boxed(|name| kit::lines(name, Some(name.into()), &dark()).into_any_element());
    only_the_long_one(lines, &[(10., 10.), (10., 30.)], cx);
    let meta: Draw = |_, _| boxed(|name| div().flex().child(kit::meta(name, dark().fg_muted)).into_any_element());
    only_the_long_one(meta, &[(10., 8.)], cx);
    let end: Draw = |_, _| boxed(|name| div().flex().child(kit::end(name, dark().fg_muted)).into_any_element());
    only_the_long_one(end, &[(60., 8.)], cx);
    // Two facts with the same name.
    let names: Draw = |_, _| boxed(|name| facts([(name, "2"), (name, "3")], &dark()).into_any_element());
    only_the_long_one(names, &[(10., 8.), (10., 36.)], cx);
}

#[gpui_kit::test]
fn a_cut_name_in_the_legend_of_a_chart_shows_in_a_tooltip(cx: &mut TestAppContext) {
    struct Two(Entity<chart::Cursor>);
    impl Render for Two {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let line = |name| Series::new(name, dark().chart1, [("2026-03-02".to_owned(), 1.)]);
            let lines = vec![line("Oslo"), line(LONG)];
            let chart = chart::chart("chart", &self.0, lines, chart::number_text);
            div().w(px(240.)).child(chart)
        }
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let (_, cx) = cx.add_window_view(|_, cx| Two(chart::cursor(cx)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // The name starts after the piece of its line, and the long one has a row of its own.
    for (y, shown) in [(8., 0), (40., 1)] {
        assert_eq!(rests(50., y, cx), shown, "{y}");
        assert_eq!(rests(600., 400., cx), 0);
    }
}

#[gpui_kit::test]
fn cut_labels_and_titles_show_in_a_tooltip(cx: &mut TestAppContext) {
    let section: Draw = |_, _| boxed(|name| kit::section(name, &dark()).into_any_element());
    only_the_long_one(section, &[(10., 12.)], cx);
    let cut: Draw = |_, _| boxed(|name| kit::cut(name).into_any_element());
    only_the_long_one(cut, &[(10., 8.)], cx);
    let changed: Draw = |_, _| {
        boxed(|name| {
            let c = dark();
            kit::changed(
                name,
                kit::button("mine", "Mine", &c),
                kit::button("theirs", "Theirs", &c),
                &c,
            )
            .into_any_element()
        })
    };
    only_the_long_one(changed, &[(20., 12.)], cx);
}

#[gpui_kit::test]
fn a_row_with_a_tooltip_of_its_own_shows_one(cx: &mut TestAppContext) {
    let rows: Draw = |_, _| {
        boxed(|name| {
            let row = kit::row("trip", &dark()).tab_index(0).tip("Four days in May");
            row.child(kit::lines(name, None, &dark())).into_any_element()
        })
    };
    let (_, cx) = shown(rows, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    // That of the row, over a title that is whole, and then the title that is cut.
    assert_eq!(rests(30., 20., cx), 1);
    assert_eq!(rests(30., 120., cx), 1);
    // The keys come to the long row, with the pointer over its title.
    press("tab", cx);
    press("tab", cx);
    assert_eq!(tooltips(cx), 1);
    assert_eq!(rests(32., 121., cx), 1);
}

#[gpui_kit::test]
fn the_keys_show_a_cut_name_in_a_sidebar(cx: &mut TestAppContext) {
    let wide: Draw = |_, _| {
        let row = |id: &'static str, name: &'static str| SideItem::new(id, name).on_click(|_, _, _| {});
        Sidebar::new("pages", "Pages")
            .folds()
            .group("Norway", [row("map", "Map").on(true), row("long", LONG)])
            .group(LONG, [])
            .into_any_element()
    };
    let steps = [
        ("tab", 0),
        ("down", 1),
        ("escape", 0),
        ("down", 1),
        ("up", 1),
        ("enter", 0),
        ("up", 0),
    ];
    walk(wide, &steps, cx);
}

#[gpui_kit::test]
fn the_keys_show_a_cut_name_of_a_document(cx: &mut TestAppContext) {
    let tabs: Draw = |state, page| {
        // The first goes when it is closed, and a long one takes its place.
        let names = ["Oslo", LONG, "Bergen", "Rome"];
        let at = state.said.last().map_or(0, |at| at.parse().unwrap());
        let (picked, closed) = (page.clone(), page.clone());
        let names = names.into_iter().skip(usize::from(state.open)).map(DocTab::new);
        let tabs = DocTabs::new("open", "Open trips", names, at)
            .on_pick(move |at, _, cx| say(&picked, at.to_string(), cx))
            .on_close(move |_, _, cx| {
                closed.update(cx, |p, cx| {
                    p.open = true;
                    cx.notify();
                });
            });
        div()
            .child(tabs)
            .child(Button::new("after", "After"))
            .into_any_element()
    };
    let steps = [
        ("tab", 0),
        ("right", 1),
        ("escape", 0),
        ("right", 0),
        ("left", 1),
        ("left", 0),
        ("delete", 1),
        ("tab", 0),
    ];
    walk(tabs, &steps, cx);
}

#[gpui_kit::test]
fn a_click_on_a_cut_document_shows_no_tooltip(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| DocTabs::new("open", "Open trips", [DocTab::new(LONG)], 0).into_any_element(),
        cx,
    );
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    press("tab", cx);
    assert_eq!(tooltips(cx), 1);
    // The pointer brings no second one.
    assert_eq!(rests(30., 15., cx), 1);
    cx.simulate_click(point(px(30.), px(15.)), Default::default());
    assert_eq!(tooltips(cx), 0);
}

#[gpui_kit::test]
fn a_cut_name_of_a_tree_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let item = |name: &'static str| TreeItem::new(name, name);
    let (_, cx) = files(vec![item("Oslo"), item(LONG), item("Bergen")], cx);
    cx.update(|window, _| window.activate_window());
    // The tree starts under a button.
    let row = |i: f32| f32::from(tokens::H_CONTROL + tokens::H_TREE * (i + 0.5));
    for (i, tips) in [(0., 0), (1., 1), (2., 0)] {
        assert_eq!(rests(60., row(i), cx), tips, "row {i}");
    }
    let steps = [
        ("tab", 0),
        ("tab", 0),
        ("down", 1),
        ("escape", 0),
        ("down", 0),
        ("up", 1),
    ];
    for (i, (key, tips)) in steps.into_iter().enumerate() {
        press(key, cx);
        assert_eq!(tooltips(cx), tips, "after {key}, step {i}");
    }
    // The pointer on the same row brings no second one.
    assert_eq!(rests(60., row(1.), cx), 1);
    press("tab", cx);
    assert_eq!(tooltips(cx), 0);
}

#[gpui_kit::test]
fn a_screen_reader_gets_a_cut_name_once(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let row = kit::row("row", &c).child(kit::lines("Trip", Some(LONG.into()), &c));
            div()
                .w(px(240.))
                .child(Sidebar::new("pages", "Pages").group("", [SideItem::new("side", LONG)]))
                .child(DocTabs::new("open", "Open trips", [DocTab::new(LONG)], 0))
                .child(row)
                .child(facts([(LONG, "2")], &c))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let mut roles: Vec<_> = named(cx).into_iter().filter(|(_, name)| name == LONG).collect();
    roles.sort();
    let once = |role: &str| (role.to_owned(), LONG.to_owned());
    assert_eq!(roles, [once("ListItem"), once("Tab")]);
    // The muted line and the name of the fact.
    assert_eq!(texts(cx).iter().filter(|text| *text == LONG).count(), 2);
}

const TRIP: &str = "let trip = 4;";
const PRICE: &str = "let price = 90;";

fn codes(_: &Page, page: &Entity<Page>) -> AnyElement {
    let c = dark();
    let page = page.clone();
    let block = |id: &'static str, code| div().h(px(100.)).child(code_block(id, code, "rust", &c));
    div()
        .child(block("trip", TRIP))
        .child(block("price", PRICE))
        .child(Button::new("next", "Next").on_click(move |_, _, cx| say(&page, "next", cx)))
        .into_any_element()
}

fn clipboard(cx: &VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

// What the tooltips say.
fn tips(cx: &mut VisualTestContext) -> Vec<String> {
    let nodes = nodes(cx);
    let tips = nodes.iter().filter(|n| n["aria"]["role"] == "Tooltip");
    tips.map(|n| n["aria"]["label"].as_str().unwrap_or_default().to_owned())
        .collect()
}

// The middle of the copy button of the first block.
fn copy_at(cx: &mut VisualTestContext) -> gpui_kit::Point<Pixels> {
    let wide = cx.update(|window, _| window.viewport_size().width);
    let inset = tokens::LINE + tokens::SPACE_8 + tokens::H_CONTROL / 2.;
    point(wide - inset, inset)
}

// The name of each copy button, whether it has the focus and where it stands.
fn copies(cx: &mut VisualTestContext) -> Vec<String> {
    let nodes = nodes(cx);
    let copies = nodes.iter().filter(|n| n["aria"]["label"] == "Copy");
    let mut copies: Vec<_> = copies.map(|n| n["bounds"].to_string()).collect();
    copies.sort();
    copies
}

#[gpui_kit::test]
fn a_click_on_copy_copies_and_says_so_for_two_seconds(cx: &mut TestAppContext) {
    let (page, cx) = shown(codes, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let (at, rest) = (copy_at(cx), copies(cx));
    assert_eq!(rest.len(), 2);
    assert!(heard(cx).is_empty() && tips(cx).is_empty());
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some(TRIP));
    assert_eq!((heard(cx).len(), tips(cx).len()), (1, 1));
    assert_eq!(heard(cx), ["Copied"]);
    assert_eq!(copies(cx), rest);
    // A second press copies again, and the time starts anew without a second message.
    pause(1500, cx);
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("else".into()));
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some(TRIP));
    pause(1500, cx);
    assert_eq!((heard(cx).len(), tips(cx).len()), (1, 1));
    pause(600, cx);
    assert_eq!((heard(cx).len(), tips(cx).len()), (0, 0));
    assert_eq!(copies(cx), rest);
    // The focus is still on the button: the next stops are the other one and Next.
    for key in ["tab", "tab", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["next"]);
}

#[gpui_kit::test]
fn a_quick_click_on_copy_shows_one_tooltip(cx: &mut TestAppContext) {
    let (_, cx) = shown(codes, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    let at = copy_at(cx);
    // The usual tooltip starts to wait before the button is drawn again.
    cx.update(|window, cx| {
        window.pointer_move(at, None, cx);
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_up(at, MouseButton::Left, cx);
        window.pointer_move(at, None, cx);
    });
    cx.run_until_parked();
    for _ in 0..3 {
        assert_eq!(tips(cx).len(), 1);
        pause(600, cx);
    }
}

#[gpui_kit::test]
fn enter_on_copy_keeps_the_focus(cx: &mut TestAppContext) {
    let (page, cx) = shown(codes, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("tab", cx);
    assert_eq!(tips(cx).len(), 1);
    press("enter", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(PRICE));
    assert_eq!(heard(cx), ["Copied"]);
    // In place of the usual tooltip, which stays away afterwards.
    assert_eq!(tips(cx).len(), 1);
    pause(2100, cx);
    assert!(heard(cx).is_empty() && tips(cx).is_empty());
    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string("else".into()));
    press("enter", cx);
    assert_eq!(clipboard(cx).as_deref(), Some(PRICE));
    assert_eq!(heard(cx), ["Copied"]);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["next"]);
}

// A question whose text is longer than a small window.
fn long_question(state: &Page, page: &Entity<Page>) -> AnyElement {
    let on = |word: &'static str| {
        let page = page.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, word, cx)
    };
    let text = "One more stop is left out. ".repeat(20);
    let title = if state.open {
        "Leave out all of these stops? ".repeat(12)
    } else {
        "Leave them out?".into()
    };
    kit::dialog("ask", title, text, "Leave out", on("yes"), on("no")).into_any_element()
}

#[gpui_kit::test]
fn a_long_question_keeps_its_buttons_in_a_small_window(cx: &mut TestAppContext) {
    let (page, cx) = shown(long_question, cx);
    let room = size(px(320.), px(240.));
    cx.simulate_resize(room);
    cx.simulate_accessibility_activation();
    // With a short title, and with one that is itself longer than the window.
    for long in [false, true] {
        page.update(cx, |p, cx| {
            p.open = long;
            cx.notify();
        });
        cx.run_until_parked();
        for name in ["question-cancel", "question-act"] {
            let b = cx.debug_bounds(name).unwrap();
            let window = Bounds::new(point(px(0.), px(0.)), room);
            assert!(b.is_contained_within(&window), "{name} is at {b:?}");
            cx.simulate_click(b.center(), Default::default());
            cx.run_until_parked();
        }
        let pressed = page.update(cx, |p, _| std::mem::take(&mut p.said));
        assert_eq!(pressed, ["no", "yes"]);
    }
}

#[gpui_kit::test]
fn a_long_name_of_a_button_stays_whole_in_a_question(cx: &mut TestAppContext) {
    let question: Draw = |state, page| {
        let page = page.clone();
        let act = if state.open { "Delete" } else { LONG };
        kit::dialog(
            "ask",
            "Delete it?",
            "It is gone.",
            act,
            move |_, _, cx| say(&page, "yes", cx),
            |_, _, _| (),
        )
        .deletes()
        .into_any_element()
    };
    let (page, cx) = shown(question, cx);
    cx.simulate_accessibility_activation();
    for (wide, high) in [(240., 300.), (300., 300.), (320., 240.), (800., 400.)] {
        let room = size(px(wide), px(high));
        cx.simulate_resize(room);
        for short in [false, true] {
            page.update(cx, |p, cx| {
                p.open = short;
                cx.notify();
            });
            cx.run_until_parked();
            let act = bounds_of("question-act", cx);
            assert!(in_window(act, room), "{act:?} in {room:?}");
            assert_eq!(act.size.height > tokens::H_CONTROL, !short, "{act:?} in {room:?}");
            assert!(in_window(bounds_of("question-cancel", cx), room), "{room:?}");
            assert_eq!(count("Button", if short { "Delete" } else { LONG }, cx), 1);
            assert!(!texts(cx).iter().any(|text| text == LONG));
            cx.simulate_click(act.center(), Default::default());
            cx.run_until_parked();
        }
    }
    assert_eq!(said(&page, cx).len(), 8);
}

#[gpui_kit::test]
fn the_keys_and_the_wheel_scroll_a_long_question(cx: &mut TestAppContext) {
    let (page, cx) = shown(long_question, cx);
    cx.simulate_resize(size(px(320.), px(240.)));
    let text = |cx: &mut VisualTestContext| {
        let place = |name: &'static str, cx: &mut VisualTestContext| cx.debug_bounds(name).unwrap();
        (place("question-text", cx), place("question-words", cx))
    };
    let (start, view) = text(cx);
    assert!(start.bottom() > view.bottom());
    let end = view.bottom() - start.size.height;
    let page_down = view.size.height - tokens::SPACE_24;
    let from = start.top();
    for (key, top) in [
        ("up", from),
        ("down", from - px(40.)),
        ("up", from),
        ("pagedown", from - page_down),
        ("pageup", from),
        ("end", end),
        ("down", end),
        ("home", from),
        // On a button too.
        ("tab", from),
        ("end", end),
    ] {
        press(key, cx);
        assert_eq!(text(cx).0.top(), top, "after {key}");
    }
    cx.simulate_event(ScrollEvent {
        position: view.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(30.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert_eq!(text(cx).0.top(), end + px(30.));
    assert!(said(&page, cx).is_empty());
}

// How many parts with this role and name a screen reader finds.
fn count(role: &str, name: &str, cx: &mut VisualTestContext) -> usize {
    let is = |(r, n): &&(String, String)| r == role && n == name;
    named(cx).iter().filter(is).count()
}

const RAW: &str = "missing field `id`";

#[gpui_kit::test]
fn two_failures_with_one_line_open_apart(cx: &mut TestAppContext) {
    let calls: Draw = |state, _| {
        let c = dark();
        div()
            .children((!state.open).then(|| kit::failed(RAW, None, &c)))
            .child(kit::failed(RAW, None, &c))
            .into_any_element()
    };
    let retries: Draw = |state, _| {
        let c = dark();
        let cards = ["trips", "bills"].into_iter().skip(state.open.into());
        let cards = cards.map(|id| kit::failed(RAW, Some(kit::button(id, "Retry", &c)), &c));
        div().children(cards).into_any_element()
    };
    let reasons: Draw = |state, _| {
        let whys = ["missing field `id`", "missing field `name`"];
        let whys = whys.into_iter().skip(state.open.into());
        div()
            .children(whys.map(|why| kit::failed(why, None, &dark())))
            .into_any_element()
    };
    // Retry stands between the two buttons.
    for (draw, to_lower) in [(calls, 1), (retries, 2), (reasons, 1)] {
        let (page, cx) = shown(draw, cx);
        cx.simulate_accessibility_activation();
        assert_eq!(count("Status", "Could not load this", cx), 2);
        assert_eq!(count("Button", "Details", cx), 2);
        // The lower one opens, and stays open when the one above it goes.
        press("tab", cx);
        for _ in 0..to_lower {
            press("tab", cx);
        }
        press("enter", cx);
        assert_eq!(count("Button", "Details", cx), 1);
        assert_eq!(count("Button", "Hide", cx), 1);
        for (gone, left) in [(true, 0), (false, 1)] {
            page.update(cx, |p, cx| {
                p.open = gone;
                cx.notify();
            });
            cx.run_until_parked();
            assert_eq!(count("Button", "Details", cx), left);
            assert_eq!(count("Button", "Hide", cx), 1);
        }
    }
}

#[gpui_kit::test]
fn a_loop_of_the_same_failures_opens_one(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let cards = (0..2).map(|_| kit::failed(RAW, None, &dark()));
            div().children(cards).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for open in 0..3 {
        assert_eq!(count("Button", "Details", cx), 2 - open);
        assert_eq!(count("Button", "Hide", cx), open);
        assert_eq!(count("Status", "Could not load this", cx), 2);
        press("tab", cx);
        press("enter", cx);
    }
}

#[gpui_kit::test]
fn two_notes_fields_and_names_with_one_text_are_apart(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let note = || kit::note("Copied", c.fg, vec![], &c);
            let field = || Field::new("Room", div()).error(Some("Choose one"));
            let name = || kit::cut("Oslo");
            div()
                .children([note(), note()])
                .child(kit::note("Copied", c.fg, vec![], &c))
                .children([field(), field()])
                .child(Field::new("Room", div()).error(Some("Choose one")))
                .children([name(), name()])
                .child(kit::cut("Oslo"))
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    for _ in 0..2 {
        assert_eq!(count("Status", "Copied", cx), 3);
        assert_eq!(count("Status", "Choose one", cx), 3);
        assert_eq!(texts(cx), ["Oslo"; 3]);
    }
}

// The ids of the parts that a screen reader hears by themselves.
fn news_ids(cx: &mut VisualTestContext) -> Vec<String> {
    let news = nodes(cx).into_iter().filter(|n| n["aria"]["role"] == "Status");
    news.map(|n| n["accesskit_id"].to_string()).collect()
}

#[gpui_kit::test]
fn a_note_is_the_same_part_when_its_text_changes(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, _| {
            let c = dark();
            let text = if state.open { "Saved" } else { "Saving" };
            kit::note(text, c.fg, vec![], &c).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let before = news_ids(cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(count("Status", "Saved", cx), 1);
    assert_eq!(news_ids(cx), before);
}

#[gpui_kit::test]
fn two_sidebar_groups_with_one_name_open_apart(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            Sidebar::new("pages", "Pages")
                .folds()
                .group("Trips", [SideItem::new("oslo", "Oslo")])
                .group("Trips", [SideItem::new("lom", "Lom")])
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    assert_eq!(count("Button", "Trips", cx), 2);
    for key in ["tab", "down", "enter"] {
        press(key, cx);
    }
    let rows = |name: &str, cx: &mut VisualTestContext| count("ListItem", name, cx);
    assert_eq!((rows("Oslo", cx), rows("Lom", cx)), (0, 1));
}

const SMALL: gpui_kit::Size<Pixels> = size(px(320.), px(240.));
const REASON: &str = "The server did not take the trip, because a day in it has no place to stay. ";

fn bounds_of(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is not drawn"))
}

fn in_window(b: Bounds<Pixels>, room: gpui_kit::Size<Pixels>) -> bool {
    b.is_contained_within(&Bounds::new(point(px(0.), px(0.)), room))
}

fn wheel_at(at: gpui_kit::Point<Pixels>, by: f32, cx: &mut VisualTestContext) {
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
    cx.run_until_parked();
}

fn long_popover(_: &Page, page: &Entity<Page>) -> AnyElement {
    let page = page.clone();
    let boxes = move |_: &mut Window, _: &mut App| {
        div().flex().flex_col().children((0..20u32).map(|i| {
            let page = page.clone();
            div().debug_selector(move || format!("City {i}")).child(
                Checkbox::new(("box", i), format!("City {i}"), false)
                    .on_change(move |_, _, cx| say(&page, format!("City {i}"), cx)),
            )
        }))
    };
    div()
        .flex()
        .child(popover("cities", Button::new("open", "Cities"), boxes))
        .into_any_element()
}

#[gpui_kit::test]
fn tab_and_the_wheel_reach_the_end_of_a_long_popover(cx: &mut TestAppContext) {
    for wheels in [false, true] {
        let (page, cx) = shown(long_popover, cx);
        cx.simulate_resize(SMALL);
        press("tab", cx);
        press("enter", cx);
        assert!(!in_window(bounds_of("City 19", cx), SMALL));
        if wheels {
            wheel_at(point(px(40.), px(120.)), -2000., cx);
        } else {
            for _ in 0..20 {
                press("tab", cx);
            }
        }
        let last = bounds_of("City 19", cx);
        assert!(in_window(last, SMALL), "{last:?}");
        cx.simulate_click(last.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(said(&page, cx), ["City 19"]);
        // A click beside it closes it, also once it has scrolled.
        cx.simulate_click(point(px(310.), px(120.)), Default::default());
        cx.run_until_parked();
        assert!(cx.debug_bounds("City 19").is_none());
    }
}

#[gpui_kit::test]
fn a_list_in_a_small_window_scrolls_in_a_popover_and_a_dialog(cx: &mut TestAppContext) {
    fn rows() -> AnyElement {
        let c = dark();
        let rows = (0..20u32).map(|i| {
            div()
                .debug_selector(move || format!("Row {i}"))
                .child(format!("Row {i}"))
                .into_any_element()
        });
        kit::list(rows.collect(), px(12.), &c).into_any_element()
    }
    let over: Draw = |_, _| {
        div()
            .flex()
            .child(popover("rows", Button::new("open", "Rows"), |_, _| rows()))
            .into_any_element()
    };
    let dialog: Draw = |_, _| {
        Modal::new("rows", "Rows", |_, _, _| {})
            .child(rows())
            .into_any_element()
    };
    for (draw, opens) in [(over, true), (dialog, false)] {
        let (_, cx) = shown(draw, cx);
        cx.simulate_resize(SMALL);
        if opens {
            press("tab", cx);
            press("enter", cx);
        }
        wheel_at(point(px(40.), px(120.)), -2000., cx);
        let last = bounds_of("Row 19", cx);
        assert!(in_window(last, SMALL), "{opens} {last:?}");
    }
}

#[gpui_kit::test]
fn a_dialog_with_long_words_keeps_its_buttons_and_room_for_its_content(cx: &mut TestAppContext) {
    fn long(state: &Page, page: &Entity<Page>, side: bool) -> AnyElement {
        let (save, close) = (page.clone(), page.clone());
        let modal = Modal::new(
            "trip",
            if state.open { REASON.repeat(4) } else { "Trip".into() },
            move |_, _, cx| say(&close, "close", cx),
        );
        let modal = if state.open {
            modal
        } else {
            modal.text(REASON.repeat(12))
        };
        let modal = if side { modal.side() } else { modal };
        let boxed = page.clone();
        modal
            .held()
            .child(
                div().debug_selector(|| "Keep a copy".into()).child(
                    Checkbox::new("box", "Keep a copy", false).on_change(move |_, _, cx| say(&boxed, "box", cx)),
                ),
            )
            .button(Button::new("save", "Save").on_click(move |_, _, cx| say(&save, "save", cx)))
            .into_any_element()
    }
    let middle: Draw = |state, page| long(state, page, false);
    let side: Draw = |state, page| long(state, page, true);
    for draw in [middle, side] {
        for room in [SMALL, size(px(800.), px(600.))] {
            for title in [false, true] {
                let (page, cx) = shown(draw, cx);
                cx.simulate_resize(room);
                page.update(cx, |p, cx| {
                    p.open = title;
                    cx.notify();
                });
                cx.run_until_parked();
                for name in ["Save", "Close"] {
                    let b = bounds_of(name, cx);
                    assert!(in_window(b, room), "{name} is at {b:?}");
                    cx.simulate_click(b.center(), Default::default());
                    cx.run_until_parked();
                }
                assert_eq!(said(&page, cx), ["save", "close"]);
                // Past Close.
                press("tab", cx);
                press("tab", cx);
                let b = bounds_of("Keep a copy", cx);
                assert!(b.size.height > px(12.) && in_window(b, room), "{title} {room:?} {b:?}");
                assert!(b.bottom() <= bounds_of("Save", cx).top());
                cx.simulate_click(b.center(), Default::default());
                cx.run_until_parked();
                assert_eq!(said(&page, cx).last().unwrap(), "box");
            }
        }
    }
}

// A toast that stays or not, with an Undo that says its name to the list.
fn undoes(name: &'static str, stays: bool, undone: &Rc<RefCell<Vec<&'static str>>>) -> Toast {
    let undone = undone.clone();
    let toast = Toast::new(name).action("Undo", move |_, _| undone.borrow_mut().push(name));
    if stays { toast.stays() } else { toast }
}

fn shown_toasts(news: &Entity<News>, cx: &VisualTestContext) -> Vec<String> {
    let all = held(&news.read_with(cx, |n, _| n.toasts.clone()), cx);
    let names = all.split("text: \"").skip(1);
    names.map(|t| t.split('"').next().unwrap().to_owned()).collect()
}

fn move_to(at: gpui_kit::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(at, None, Default::default());
    cx.run_until_parked();
}

fn pass(seconds: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

const AWAY: gpui_kit::Point<Pixels> = gpui_kit::Point { x: px(1.), y: px(1.) };
const MORE: [&str; 4] = ["One", "Two", "Three", "Four"];

#[gpui_kit::test]
fn undo_stays_under_the_pointer_when_toasts_come(cx: &mut TestAppContext) {
    for stays in [false, true] {
        for before in 1..=3 {
            for many in 1..=4 {
                let at = format!("stays: {stays}, before: {before}, new: {many}");
                let (news, cx) = news(cx);
                let undone = Rc::default();
                for name in &["Oslo", "Bergen", "Molde"][..before] {
                    tell(&news, undoes(name, stays, &undone), cx);
                }
                // The Undo drawn last is that of the newest.
                let (card, undo) = (bounds_of("toast-0", cx), bounds_of("Undo", cx).center());
                move_to(undo, cx);
                for name in &MORE[..many] {
                    tell(&news, undoes(name, stays, &undone), cx);
                    pass(3, cx);
                }
                assert_eq!(bounds_of("toast-0", cx), card, "{at}");
                assert_eq!(shown_toasts(&news, cx).len(), before, "{at}");
                cx.simulate_mouse_down(undo, MouseButton::Left, Default::default());
                tell(&news, Toast::new("Five"), cx);
                cx.simulate_mouse_up(undo, MouseButton::Left, Default::default());
                assert_eq!(*undone.borrow(), [["Oslo", "Bergen", "Molde"][before - 1]], "{at}");
            }
        }
    }
}

#[gpui_kit::test]
fn toasts_stay_while_the_pointer_goes_from_one_to_the_next(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let undone = Rc::default();
    for name in ["Oslo", "Bergen"] {
        tell(&news, undoes(name, false, &undone), cx);
    }
    let (upper, lower) = (bounds_of("toast-0", cx), bounds_of("toast-1", cx));
    move_to(upper.center(), cx);
    tell(&news, undoes("Molde", false, &undone), cx);
    let gap = point(upper.center().x, (upper.bottom() + lower.top()) / 2.);
    let undo = bounds_of("Undo", cx).center();
    for at in [gap, undo] {
        move_to(at, cx);
        assert_eq!(shown_toasts(&news, cx), ["Oslo", "Bergen"]);
    }
    // The hand moves a little during the press.
    cx.simulate_mouse_down(undo, MouseButton::Left, Default::default());
    cx.simulate_mouse_move(undo + point(px(1.), px(1.)), MouseButton::Left, Default::default());
    cx.run_until_parked();
    assert_eq!(bounds_of("toast-1", cx), lower);
    cx.simulate_mouse_up(undo, MouseButton::Left, Default::default());
    assert_eq!(*undone.borrow(), ["Bergen"]);
}

#[gpui_kit::test]
fn the_focus_stays_on_a_toast_when_others_come(cx: &mut TestAppContext) {
    for tone in [Tone::Neutral, Tone::Err] {
        for on_cross in [false, true] {
            let (news, cx) = news(cx);
            let undone = Rc::default();
            tell(&news, undoes("Oslo", false, &undone), cx);
            press("tab", cx);
            if on_cross {
                press("tab", cx);
            }
            let focus = focus_now(cx);
            for name in MORE {
                tell(&news, Toast::new(name).tone(tone), cx);
                pass(3, cx);
            }
            assert_eq!(focus_now(cx), focus, "{tone:?}");
            assert_eq!(shown_toasts(&news, cx), ["Oslo"], "{tone:?}");
            press("enter", cx);
            assert_eq!(undone.borrow().len(), usize::from(!on_cross), "{tone:?}");
            assert!(has_focus(&news, |n| &n.page, cx), "{tone:?}");
            assert_eq!(shown_toasts(&news, cx), MORE[..3], "{tone:?}");
        }
    }
}

#[gpui_kit::test]
fn toasts_that_waited_show_for_their_full_time(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    tell(&news, Toast::new("Copied"), cx);
    move_to(bounds_of("toast-0", cx).center(), cx);
    for name in MORE {
        tell(&news, Toast::new(name), cx);
    }
    pass(20, cx);
    assert_eq!(shown_toasts(&news, cx), ["Copied"]);
    move_to(AWAY, cx);
    assert_eq!(shown_toasts(&news, cx), ["Copied", "One", "Two"]);
    // Behind those that still wait.
    tell(&news, Toast::new("Five"), cx);
    pass(4, cx);
    assert_eq!(shown_toasts(&news, cx), ["Copied", "One", "Two"]);
    pass(2, cx);
    assert_eq!(shown_toasts(&news, cx), ["Three", "Four", "Five"]);
    pass(3, cx);
    assert_eq!(shown_toasts(&news, cx), ["Three", "Four", "Five"]);
    pass(3, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
}

#[gpui_kit::test]
fn every_error_that_waited_shows(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let error = |name| Toast::new(name).tone(Tone::Err);
    for name in ["Oslo", "Bergen", "Molde"] {
        tell(&news, error(name), cx);
    }
    move_to(bounds_of("toast-1", cx).center(), cx);
    pass(6, cx);
    for name in MORE {
        tell(&news, error(name), cx);
    }
    tell(&news, Toast::new("Copied"), cx);
    assert_eq!(shown_toasts(&news, cx), ["Oslo", "Bergen", "Molde"]);
    move_to(AWAY, cx);
    assert_eq!(shown_toasts(&news, cx), MORE[..3]);
    pass(4, cx);
    assert_eq!(shown_toasts(&news, cx), MORE[..3]);
    pass(2, cx);
    assert_eq!(shown_toasts(&news, cx), ["Two", "Three", "Four", "Copied"]);
    pass(6, cx);
    assert_eq!(shown_toasts(&news, cx), ["Two", "Three", "Four"]);
}

#[gpui_kit::test]
fn toasts_closed_under_the_pointer_make_room_when_all_are_gone(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let undone = Rc::default();
    for name in ["Oslo", "Bergen"] {
        tell(&news, undoes(name, false, &undone), cx);
    }
    let cross = bounds_of("Close", cx).center();
    move_to(cross, cx);
    for name in MORE {
        tell(&news, undoes(name, false, &undone), cx);
    }
    for left in [&["Oslo"][..], &MORE[..3]] {
        cx.simulate_click(cross, Default::default());
        cx.run_until_parked();
        assert_eq!(shown_toasts(&news, cx), left);
    }
    // The pointer did not move and is on the new ones, which stay.
    let card = bounds_of("toast-2", cx);
    pass(20, cx);
    tell(&news, undoes("Five", false, &undone), cx);
    assert_eq!(shown_toasts(&news, cx), MORE[..3]);
    assert_eq!(bounds_of("toast-2", cx), card);
    move_to(AWAY, cx);
    pass(9, cx);
    assert_eq!(shown_toasts(&news, cx), MORE[..3]);
    pass(2, cx);
    assert_eq!(shown_toasts(&news, cx), ["Four", "Five"]);
    pass(11, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
}

#[gpui_kit::test]
fn clear_takes_the_toasts_that_wait(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    tell(&news, Toast::new("Copied"), cx);
    move_to(bounds_of("toast-0", cx).center(), cx);
    tell(&news, Toast::new("Not saved").tone(Tone::Err), cx);
    news.update(cx, |n, cx| n.toasts.update(cx, |t, cx| t.clear(cx)));
    cx.run_until_parked();
    move_to(AWAY, cx);
    pass(6, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
    tell(&news, Toast::new("Moved"), cx);
    assert_eq!(shown_toasts(&news, cx), ["Moved"]);
}

fn leave_window(cx: &mut VisualTestContext) {
    cx.deactivate_window();
    cx.run_until_parked();
}

fn come_back(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
}

#[gpui_kit::test]
fn toasts_wait_while_the_user_is_in_another_window(cx: &mut TestAppContext) {
    for many in [1, 3] {
        let (news, cx) = news(cx);
        let undone = Rc::default();
        let names = &MORE[..many];
        for name in names {
            tell(&news, undoes(name, false, &undone), cx);
            pass(1, cx);
        }
        leave_window(cx);
        pass(60, cx);
        assert_eq!(shown_toasts(&news, cx), names);
        come_back(cx);
        // Each has had a second more than the next.
        pass(9 - many as u64, cx);
        assert_eq!(shown_toasts(&news, cx), names);
        for gone in 1..=many {
            pass(1, cx);
            assert_eq!(shown_toasts(&news, cx), names[gone..]);
        }
    }
}

#[gpui_kit::test]
fn a_toast_that_comes_while_the_user_is_away_has_its_full_time(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    leave_window(cx);
    for name in MORE {
        tell(&news, Toast::new(name), cx);
        pass(60, cx);
    }
    assert_eq!(shown_toasts(&news, cx), MORE[1..], "the oldest made room");
    come_back(cx);
    pass(4, cx);
    // Again, with a second left, which is too short to read it.
    leave_window(cx);
    pass(60, cx);
    come_back(cx);
    pass(1, cx);
    assert_eq!(shown_toasts(&news, cx), MORE[1..]);
    pass(1, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
}

#[gpui_kit::test]
fn toasts_that_wait_are_there_when_the_user_comes_back(cx: &mut TestAppContext) {
    for tone in [Tone::Neutral, Tone::Err] {
        let (news, cx) = news(cx);
        for name in ["Oslo", "Bergen", "Molde"] {
            tell(&news, Toast::new(name).tone(tone), cx);
        }
        move_to(bounds_of("toast-1", cx).center(), cx);
        for name in MORE {
            tell(&news, Toast::new(name).tone(tone), cx);
        }
        // The window goes first, and the pointer leaves it after that.
        leave_window(cx);
        move_to(AWAY, cx);
        pass(60, cx);
        assert_eq!(shown_toasts(&news, cx), ["Oslo", "Bergen", "Molde"], "{tone:?}");
        come_back(cx);
        pass(4, cx);
        assert_eq!(shown_toasts(&news, cx), ["Oslo", "Bergen", "Molde"], "{tone:?}");
        pass(1, cx);
        assert_eq!(shown_toasts(&news, cx), MORE[..3], "{tone:?}");
        leave_window(cx);
        pass(60, cx);
        assert_eq!(shown_toasts(&news, cx), MORE[..3], "{tone:?}");
        come_back(cx);
        pass(5, cx);
        let left = if tone == Tone::Err { &MORE[1..] } else { &MORE[3..] };
        assert_eq!(shown_toasts(&news, cx), left, "{tone:?}");
        pass(5, cx);
        let left = if tone == Tone::Err { &MORE[1..] } else { &[] };
        assert_eq!(shown_toasts(&news, cx), left, "{tone:?}");
    }
}

#[gpui_kit::test]
fn undo_works_after_the_pointer_or_the_focus_slipped_off(cx: &mut TestAppContext) {
    // How long it had been there before the user came to it.
    for before in [0, 9] {
        for by_key in [false, true] {
            let at = format!("before: {before}, by key: {by_key}");
            let (news, cx) = news(cx);
            let field = news.read_with(cx, |n, _| n.field.clone());
            let undone = Rc::default();
            tell(&news, undoes("Oslo", false, &undone), cx);
            pass(before, cx);
            let undo = bounds_of("Undo", cx).center();
            for _ in 0..2 {
                if by_key {
                    press("f8", cx);
                } else {
                    move_to(undo, cx);
                }
                pass(11, cx);
                assert_eq!(shown_toasts(&news, cx), ["Oslo"], "{at}");
                if by_key {
                    cx.update(|window, cx| field.focus(window, cx));
                    cx.run_until_parked();
                } else {
                    move_to(AWAY, cx);
                }
                pass(1, cx);
                assert_eq!(shown_toasts(&news, cx), ["Oslo"], "{at}");
            }
            if by_key {
                press("f8", cx);
                press("enter", cx);
            } else {
                move_to(undo, cx);
                cx.simulate_click(undo, Default::default());
            }
            assert_eq!(*undone.borrow(), ["Oslo"], "{at}");
        }
    }
}

#[gpui_kit::test]
fn a_cleared_toast_takes_no_time_from_a_later_one(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    tell(&news, Toast::new("Copied"), cx);
    pass(3, cx);
    news.update(cx, |n, cx| n.toasts.update(cx, |t, cx| t.clear(cx)));
    tell(&news, Toast::new("Saved"), cx);
    pass(4, cx);
    assert_eq!(shown_toasts(&news, cx), ["Saved"]);
    pass(1, cx);
    assert_eq!(shown_toasts(&news, cx), [""; 0]);
}

#[gpui_kit::test]
fn a_toast_that_waits_is_read_out_once(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    cx.simulate_accessibility_activation();
    tell(&news, Toast::new("Copied"), cx);
    move_to(bounds_of("toast-0", cx).center(), cx);
    let before = news_ids(cx);
    tell(&news, undoes("Oslo", false, &Rc::default()), cx);
    assert!(cx.debug_bounds("toast-1").is_none());
    let waits = news_ids(cx);
    assert_eq!((before.len(), waits.len()), (1, 2));
    pass(6, cx);
    move_to(AWAY, cx);
    assert!(cx.debug_bounds("toast-1").is_some());
    pass(6, cx);
    let shows = news_ids(cx);
    assert!(shows.len() == 1 && !before.contains(&shows[0]) && waits.contains(&shows[0]));
}

#[gpui_kit::test]
fn long_toasts_fit_in_a_small_window_and_close(cx: &mut TestAppContext) {
    for (many, acts) in [(1, false), (3, false), (1, true), (3, true)] {
        let (news, cx) = news(cx);
        cx.simulate_resize(SMALL);
        for i in 0..many {
            let toast = Toast::new(format!("{i} {}", REASON.repeat(14))).tone(Tone::Err);
            let toast = if acts { toast.action("Undo", |_, _| ()) } else { toast };
            tell(&news, toast, cx);
        }
        cx.run_until_parked();
        for left in (0..many).rev() {
            for key in 0..=left {
                let card = bounds_of(["toast-0", "toast-1", "toast-2"][key], cx);
                assert!(in_window(card, SMALL), "{card:?}");
            }
            let cross = bounds_of("Close", cx);
            assert!(in_window(cross, SMALL), "{cross:?}");
            cx.simulate_click(cross.center(), Default::default());
            cx.run_until_parked();
        }
        let toasts = news.read_with(cx, |n, _| n.toasts.clone());
        assert_eq!(held(&toasts, cx), "[]");
    }
}

#[gpui_kit::test]
fn the_wheel_and_the_keys_scroll_a_long_toast(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    cx.simulate_resize(SMALL);
    tell(&news, Toast::new(REASON.repeat(14)).tone(Tone::Err), cx);
    let card = bounds_of("toast-0", cx);
    let start = bounds_of("toast-text-0", cx);
    assert!(start.bottom() > card.bottom());
    wheel_at(point(px(100.), card.center().y), -2000., cx);
    assert!(bounds_of("toast-text-0", cx).bottom() <= card.bottom());
    press("f8", cx);
    press("home", cx);
    assert_eq!(bounds_of("toast-text-0", cx), start);
    press("end", cx);
    assert!(bounds_of("toast-text-0", cx).bottom() <= card.bottom());
}

#[gpui_kit::test]
fn the_keys_scroll_a_long_text_in_a_popover_and_a_dialog(cx: &mut TestAppContext) {
    fn text() -> AnyElement {
        let text = div().debug_selector(|| "text".into()).child(REASON.repeat(14));
        text.into_any_element()
    }
    let over: Draw = |_, _| {
        let why = popover("why", Button::new("open", "Why"), |_, _| {
            div().w(px(200.)).child(text())
        });
        div().flex().child(why).into_any_element()
    };
    let dialog: Draw = |_, _| {
        let modal = Modal::new("why", "Why", |_, _, _| {}).child(text());
        modal.button(Button::new("ok", "OK")).into_any_element()
    };
    for (draw, opens) in [(over, true), (dialog, false)] {
        let (_, cx) = shown(draw, cx);
        cx.simulate_resize(SMALL);
        if opens {
            press("tab", cx);
            press("enter", cx);
        }
        let start = bounds_of("text", cx);
        assert!(!in_window(start, SMALL));
        press("end", cx);
        assert!(bounds_of("text", cx).bottom() < SMALL.height);
        press("home", cx);
        assert_eq!(bounds_of("text", cx), start);
        if !opens {
            // From a button too.
            press("tab", cx);
            press("tab", cx);
            press("pagedown", cx);
            assert!(bounds_of("text", cx).top() < start.top());
        }
    }
}

#[gpui_kit::test]
fn a_long_hover_card_stays_in_the_window_and_scrolls(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let rows = |_: &mut Window, _: &mut App| {
                let row = |i| {
                    div()
                        .debug_selector(move || format!("Row {i}"))
                        .child(format!("Row {i}"))
                };
                div().w(px(120.)).children((0..20).map(row))
            };
            let card = tilework_gpui::hover_card("who", div().size(px(28.)), rows);
            div().flex().child(card).into_any_element()
        },
        cx,
    );
    cx.simulate_resize(SMALL);
    cx.run_until_parked();
    for x in [200., 10.] {
        cx.simulate_mouse_move(point(px(x), px(20.)), None, Default::default());
        cx.run_until_parked();
    }
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    let first = bounds_of("Row 0", cx);
    assert!(in_window(first, SMALL) && !in_window(bounds_of("Row 19", cx), SMALL));
    wheel_at(point(first.left() + px(10.), px(150.)), -2000., cx);
    let last = bounds_of("Row 19", cx);
    assert!(in_window(last, SMALL), "{last:?}");
}

struct Choosing(Cities);

impl Render for Choosing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let city = self.0.clone();
        let content = move |_: &mut Window, _: &mut App| {
            div().w(px(200.)).child(div().h(px(400.))).child(
                div()
                    .debug_selector(|| "city".into())
                    .child(Field::select("City", &city)),
            )
        };
        div().size_full().child(
            div()
                .flex()
                .child(popover("trip", Button::new("open", "Trip"), content)),
        )
    }
}

#[gpui_kit::test]
fn a_select_opens_over_a_popover_that_scrolled(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let city = select_state(["Oslo", "Bergen", "Bodo", "Hamar"], None, window, cx);
            cx.new(|_| Choosing(city))
        })
    });
    let (handle, view) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.simulate_resize(SMALL);
    let button = bounds_of("Trip", cx).center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    wheel_at(point(px(100.), px(120.)), -2000., cx);
    let field = bounds_of("city", cx);
    assert!(in_window(field, SMALL), "{field:?}");
    cx.simulate_click(point(field.center().x, field.bottom() - px(10.)), Default::default());
    cx.run_until_parked();
    let at = cx.update(|window, cx| {
        window.render_frame(cx);
        window.find_by_label("Hamar").bounds()
    });
    // Not cut by the popover, which ends 8px over the edge of the window.
    assert!(at.size.height > px(20.) && in_window(at, SMALL), "{at:?}");
    cx.simulate_click(at.center(), Default::default());
    cx.run_until_parked();
    let chosen = view.read_with(cx, |v, cx| v.0.read(cx).selected_value().cloned());
    assert_eq!(chosen.as_deref(), Some("Hamar"));
    // The popover is still open.
    assert!(cx.debug_bounds("city").is_some());
}

// A banner with two buttons and a cross, which say what was pressed.
fn offline(page: &Entity<Page>) -> Banner {
    let say = |word: &'static str| {
        let page = page.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, word, cx)
    };
    Banner::new("offline", Tone::Warn, "You are offline")
        .text("Changes are saved on this device.")
        .button(Button::new("retry", "Try again").on_click(say("retry")))
        .button(Button::new("work", "Work offline").on_click(say("work")))
        .on_close(say("close"))
}

#[gpui_kit::test]
fn a_banner_keeps_its_text_readable_beside_its_buttons(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let banner = div().debug_selector(|| "banner".into()).child(offline(page));
            banner.into_any_element()
        },
        cx,
    );
    for wide in (240..=640).step_by(10) {
        cx.simulate_resize(size(px(wide as f32), px(500.)));
        cx.run_until_parked();
        let banner = bounds_of("banner", cx);
        let words = bounds_of("banner-words", cx);
        assert!(words.size.width >= px(160.), "{wide}: {words:?}");
        assert!(banner.size.height < px(180.), "{wide}: {banner:?}");
        let cross = bounds_of("Close", cx);
        for (name, word) in [("Try again", "retry"), ("Work offline", "work"), ("Close", "close")] {
            let button = bounds_of(name, cx);
            assert!(button.is_contained_within(&banner), "{wide}: {name} {button:?}");
            assert!(!button.intersects(&words), "{wide}: {name} {button:?}");
            assert_eq!(cross.right(), banner.right() - tokens::SPACE_6);
            cx.simulate_click(button.center(), Default::default());
            cx.run_until_parked();
            assert_eq!(said(&page, cx).last().unwrap(), word, "{wide}");
        }
        if bounds_of("Try again", cx).top() >= words.bottom() {
            assert_eq!(cross.top(), banner.top() + tokens::SPACE_6, "{wide}");
        } else {
            assert_eq!(cross.center().y, banner.center().y, "{wide}");
        }
    }
    // The text, both buttons and the cross stand in one line, in the order of Tab at each width.
    assert_eq!(bounds_of("banner", cx).size.height, px(54.));
    for wide in [640., 300.] {
        cx.simulate_resize(size(px(wide), px(500.)));
        page.update(cx, |p, _| p.said.clear());
        cx.update(|window, cx| page.read(cx).focus.clone().focus(window, cx));
        for key in ["tab", "enter", "tab", "enter", "tab", "enter"] {
            press(key, cx);
        }
        assert_eq!(said(&page, cx), ["retry", "work", "close"]);
    }
}

#[gpui_kit::test]
fn a_toast_keeps_its_text_readable_beside_a_long_action(cx: &mut TestAppContext) {
    let (news, cx) = news(cx);
    let room = |wide| size(px(wide), px(500.));
    cx.simulate_resize(room(240.));
    let text = "The trip to Oslo was moved to the archive";
    tell(&news, Toast::new(text).action("Show the archive", |_, _| ()), cx);
    let (card, words) = (bounds_of("toast-0", cx), bounds_of("toast-text-0", cx));
    let (action, cross) = (bounds_of("Show the archive", cx), bounds_of("Close", cx));
    assert!(in_window(card, room(240.)), "{card:?}");
    assert!(words.size.width > px(120.), "{words:?}");
    assert!(action.top() >= words.bottom() && action.is_contained_within(&card));
    assert!(cross.bottom() <= action.top() && cross.is_contained_within(&card));
    // Beside it with room for both, and the card is as wide as they are.
    cx.simulate_resize(room(800.));
    let (card, action) = (bounds_of("toast-0", cx), bounds_of("Show the archive", cx));
    assert_eq!(action.center().y, card.center().y);
    assert_eq!(card.size.height, px(38.));
    assert_eq!(bounds_of("Close", cx).center().y, card.center().y);
    assert_eq!(bounds_of("Close", cx).left(), action.right() + tokens::SPACE_8);
    cx.simulate_click(action.center(), Default::default());
    cx.run_until_parked();
    let toasts = news.read_with(cx, |n, _| n.toasts.clone());
    assert_eq!(held(&toasts, cx), "[]");
}

#[gpui_kit::test]
fn a_note_and_a_failure_keep_their_text_readable_beside_their_buttons(cx: &mut TestAppContext) {
    let note: Draw = |_, _| {
        let c = dark();
        let button = |name: &'static str| kit::button(name, name, &c).debug_selector(move || name.into());
        let text = "The trip to Oslo was moved to the archive";
        kit::note(text, c.fg, vec![button("Undo"), button("Show")], &c)
            .debug_selector(|| "part".into())
            .into_any_element()
    };
    let failed: Draw = |_, _| {
        let c = dark();
        let retry = kit::button("Show", "Try again", &c).debug_selector(|| "Show".into());
        kit::failed("Could not load the trips: HTTP 500", Some(retry), &c)
            .debug_selector(|| "part".into())
            .into_any_element()
    };
    for (draw, narrow, wide) in [(note, 90., 38.), (failed, 90., 38.)] {
        let (_, cx) = shown(draw, cx);
        for (width, most) in [(240., narrow), (640., wide)] {
            let room = size(px(width), px(500.));
            cx.simulate_resize(room);
            let (part, button) = (bounds_of("part", cx), bounds_of("Show", cx));
            assert!(button.is_contained_within(&part), "{part:?} {button:?}");
            assert!(part.size.height <= px(most), "{part:?}");
        }
    }
}

const WAY: [&str; 5] = ["Trips", "Norway", "Oslo", "Day 2", "Hotels"];

fn long_way(_: &Page, page: &Entity<Page>) -> AnyElement {
    let path = WAY.into_iter().fold(Breadcrumbs::new("path"), |path, name| {
        let page = page.clone();
        path.step(name, move |_, cx| say(&page, name, cx))
    });
    path.here("Harbour view").into_any_element()
}

fn steps_shown(cx: &mut VisualTestContext) -> Vec<String> {
    let steps = named(cx).into_iter().filter(|(role, _)| role == "Link");
    steps.map(|(_, name)| name).collect()
}

#[gpui_kit::test]
fn a_long_path_folds_its_middle_into_a_menu(cx: &mut TestAppContext) {
    let (page, cx) = shown(long_way, cx);
    cx.simulate_accessibility_activation();
    let mut before = usize::MAX;
    for wide in (180..=800).rev().step_by(20) {
        cx.simulate_resize(size(px(wide as f32), px(400.)));
        cx.run_until_parked();
        let steps = steps_shown(cx);
        let more = count("Button", "More of the path", cx);
        assert_eq!(more, usize::from(steps.len() < WAY.len()), "{wide}: {steps:?}");
        assert!(steps.len() <= before, "{wide}: {steps:?}");
        assert!(steps.contains(&"Hotels".to_owned()), "{wide}: {steps:?}");
        assert_eq!(count("Label", "Harbour view", cx), 1, "{wide}");
        before = steps.len();
    }
    assert_eq!(before, 1);
    // The keys open the menu and go to a step in it.
    for key in ["tab", "enter", "down", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Norway"]);
    cx.simulate_resize(size(px(800.), px(400.)));
    cx.run_until_parked();
    assert_eq!(steps_shown(cx).len(), WAY.len());
}

// The path in `said` between two buttons. A step opens its page, and with `open` the app then moves the focus to a field.
fn open_way(state: &Page, page: &Entity<Page>) -> AnyElement {
    let (here, above) = state.said.split_last().unwrap();
    let path = above
        .iter()
        .enumerate()
        .fold(Breadcrumbs::new("path"), |path, (i, name)| {
            let (page, leave, field) = (page.clone(), state.open, state.field.clone());
            path.step(name.clone(), move |window, cx| {
                page.update(cx, |p, cx| {
                    p.said.truncate(i + 1);
                    cx.notify();
                });
                if leave {
                    field.focus(window, cx);
                }
            })
        });
    let field = div().id("field").role(Role::Button).aria_label("Field");
    div()
        .child(Button::new("before", "Before"))
        .child(path.here(here.clone()))
        .child(Button::new("after", "After"))
        .child(field.track_focus(&state.field).size_4())
        .into_any_element()
}

const FULL_WAY: [&str; 6] = ["Trips", "Norway", "Oslo", "Day 2", "Hotels", "Harbour view"];

fn way(width: f32, cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    let start: Draw = |state, page| match state.said.is_empty() {
        true => div().into_any_element(),
        false => open_way(state, page),
    };
    let (page, cx) = shown(start, cx);
    cx.simulate_accessibility_activation();
    wide(width, cx);
    now(&FULL_WAY, &page, cx);
    (page, cx)
}

// Whether a part shows the ring of the focus.
fn ringed(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        window.render_frame(cx);
        let color = tilework_gpui::Theme::of(cx).c.focus;
        let quads = window.painted_quads();
        quads.iter().any(|q| q.border_color == color)
    })
}

#[gpui_kit::test]
fn the_focus_stays_on_a_step_that_was_opened(cx: &mut TestAppContext) {
    let (page, cx) = way(800., cx);
    for key in ["enter", "space"] {
        for (i, name) in FULL_WAY[..5].iter().enumerate() {
            for (next, after) in [
                ("tab", "After"),
                ("shift-tab", if i == 0 { "Before" } else { FULL_WAY[i - 1] }),
            ] {
                now(&FULL_WAY, &page, cx);
                tab_to(name, &page, cx);
                press(key, cx);
                assert_eq!(said(&page, cx), FULL_WAY[..=i], "{key}");
                assert_eq!(focus_of(cx), ("Label".into(), (*name).into()), "{key}");
                assert!(ringed(cx), "{key}, {name}");
                press(next, cx);
                assert_eq!(focused_name(cx), after, "{key}, {name}, {next}");
            }
        }
    }
    // The page that shows is no stop of Tab.
    now(&["Trips", "Oslo"], &page, cx);
    tab_to("Trips", &page, cx);
    press("tab", cx);
    assert_eq!(focused_name(cx), "After");
}

#[gpui_kit::test]
fn the_focus_goes_to_a_step_that_was_opened_from_the_menu(cx: &mut TestAppContext) {
    let (page, cx) = way(240., cx);
    let steps = steps_shown(cx);
    let folded: Vec<_> = FULL_WAY[..5]
        .iter()
        .filter(|name| !steps.contains(&(**name).to_owned()))
        .collect();
    assert!(folded.len() > 2, "{steps:?}");
    // Some of the paths that open still have a menu.
    let mut menus = 0;
    // What opens the menu. Enter chooses in it.
    for key in ["enter", "space"] {
        for (i, name) in folded.iter().enumerate() {
            now(&FULL_WAY, &page, cx);
            tab_to("More of the path", &page, cx);
            press(key, cx);
            for _ in 0..=i {
                press("down", cx);
            }
            press("enter", cx);
            assert_eq!(said(&page, cx).last().unwrap(), **name);
            assert_eq!(focus_of(cx), ("Label".into(), (**name).into()), "{key}");
            assert!(ringed(cx), "{key}, {name}");
            menus += count("Button", "More of the path", cx);
            press("tab", cx);
            assert_eq!(focused_name(cx), "After", "{key}, {name}");
        }
    }
    assert!(menus > 0);
    // Closed without a choice, the menu keeps the focus.
    now(&FULL_WAY, &page, cx);
    tab_to("More of the path", &page, cx);
    press("enter", cx);
    press("escape", cx);
    now(
        &["Trips", "Norway", "Oslo", "Day 2", "Hotels", "Bryggen house"],
        &page,
        cx,
    );
    assert_eq!(focused_name(cx), "More of the path");
}

#[gpui_kit::test]
fn the_focus_of_a_step_that_folds_goes_to_the_menu_and_back(cx: &mut TestAppContext) {
    let (page, cx) = way(800., cx);
    for name in &FULL_WAY[..5] {
        wide(800., cx);
        tab_to(name, &page, cx);
        wide(240., cx);
        let stays = steps_shown(cx).contains(&(*name).to_owned());
        assert_eq!(focused_name(cx), if stays { name } else { "More of the path" });
        // The button of the menu draws its own.
        assert_eq!(ringed(cx), stays, "{name}");
        wide(800., cx);
        assert_eq!(focused_name(cx), *name);
    }
    // The user came to the menu, open or not: the first step that was in it.
    for open in [false, true] {
        wide(240., cx);
        let steps = steps_shown(cx);
        let first = FULL_WAY
            .iter()
            .find(|name| !steps.contains(&(**name).to_owned()))
            .unwrap();
        tab_to("More of the path", &page, cx);
        if open {
            press("enter", cx);
        }
        wide(800., cx);
        assert_eq!(focused_name(cx), *first, "{open}");
    }
    // The app shows another page.
    tab_to("Oslo", &page, cx);
    now(&["Trips", "Oslo", "Museum"], &page, cx);
    assert_eq!(focus_of(cx), ("Link".into(), "Oslo".into()));
    now(&["Trips", "Bergen"], &page, cx);
    assert_eq!(focus_of(cx), ("Label".into(), "Bergen".into()));
}

#[gpui_kit::test]
fn an_app_can_move_the_focus_from_a_step(cx: &mut TestAppContext) {
    let (page, cx) = way(800., cx);
    page.update(cx, |p, _| p.open = true);
    for name in &FULL_WAY[..5] {
        now(&FULL_WAY, &page, cx);
        tab_to(name, &page, cx);
        press("enter", cx);
        assert_eq!(said(&page, cx).last().unwrap(), name);
        assert_eq!(focused_name(cx), "Field");
    }
    wide(240., cx);
    now(&FULL_WAY, &page, cx);
    tab_to("More of the path", &page, cx);
    for key in ["enter", "down", "enter"] {
        press(key, cx);
    }
    assert!(said(&page, cx).len() < FULL_WAY.len());
    assert_eq!(focused_name(cx), "Field");
}

#[gpui_kit::test]
fn a_step_that_was_clicked_has_the_focus_without_a_ring(cx: &mut TestAppContext) {
    let (page, cx) = way(800., cx);
    // On "Trips", under the button.
    let y = tokens::H_CONTROL * 1.5;
    cx.simulate_click(point(px(12.), y), Default::default());
    cx.run_until_parked();
    assert_eq!(said(&page, cx), ["Trips"]);
    assert_eq!(focused_name(cx), "Trips");
    assert!(!ringed(cx));
    press("tab", cx);
    assert_eq!(focused_name(cx), "After");
    assert!(ringed(cx));
}

const MANY: [(&str, bool); 5] = [
    ("Trip", false),
    ("Nights", true),
    ("Price", false),
    ("Guests", true),
    ("State", true),
];

// The columns in `said`, or all. Those of `MANY` with `true` go in a narrow table, and "State" does not sort.
fn many_columns(state: &Page, page: &Entity<Page>) -> AnyElement {
    let shown = |name: &str| state.said.is_empty() || state.said.iter().any(|said| said == name);
    let columns = MANY
        .into_iter()
        .filter(|(name, _)| shown(name))
        .map(|(name, wide_only)| {
            let key = if name == "State" { "" } else { name };
            let column = if name == "Trip" {
                Column::first(name, key)
            } else {
                Column::new(name, key, px(80.))
            };
            if wide_only { column.wide_only() } else { column }
        });
    let columns: Vec<_> = columns.collect();
    let row = |i: usize, _: &mut Window, _: &mut App| Row {
        frame: kit::row(i, &dark()),
        cells: vec![],
    };
    let page = page.clone();
    let pick = move |to: &Sort, _: &mut Window, cx: &mut App| page.update(cx, |p, _| p.picked = Some(to.by.into()));
    table::table("trips", columns, Sort::up("Trip"), pick, 1, row).into_any_element()
}

#[gpui_kit::test]
fn the_focus_follows_the_column_of_a_heading(cx: &mut TestAppContext) {
    let (page, cx) = shown(many_columns, cx);
    cx.simulate_accessibility_activation();
    for (name, narrow) in [
        ("Trip", "Trip"),
        ("Price", "Price"),
        ("Nights", "Price"),
        ("Guests", "Price"),
    ] {
        wide(900., cx);
        tab_to(name, &page, cx);
        wide(500., cx);
        assert_eq!(focused_name(cx), narrow, "{name}");
        assert!(ringed(cx), "{name}");
        press("enter", cx);
        assert_eq!(page.update(cx, |p, _| p.picked.take()), Some(narrow.to_owned()));
        wide(900., cx);
        assert_eq!(focused_name(cx), narrow, "{name}");
    }
    // The app takes columns away and brings them back.
    tab_to("Guests", &page, cx);
    now(&["Trip", "Guests"], &page, cx);
    assert_eq!(focused_name(cx), "Guests");
    now(&[], &page, cx);
    assert_eq!(focused_name(cx), "Guests");
    // "State" is as near and cannot have it.
    now(&["Trip", "Price", "State"], &page, cx);
    assert_eq!(focused_name(cx), "Price");
    now(&["Trip", "State"], &page, cx);
    assert_eq!(focused_name(cx), "Trip");
}

#[gpui_kit::test]
fn a_heading_that_is_no_longer_cut_keeps_the_focus_until_tab(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            const COLUMNS: &[Column] = &[Column::first(LONG_TRIP, ""), Column::new("Days", "days", px(80.))];
            let row = |i: usize, _: &mut Window, _: &mut App| Row {
                frame: kit::row(i, &dark()),
                cells: vec![],
            };
            table::table("trips", COLUMNS, Sort::up("days"), |_, _, _| {}, 1, row).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    wide(240., cx);
    press("tab", cx);
    assert_eq!(focus_of(cx).0, "Label");
    wide(900., cx);
    assert_eq!(focus_of(cx).0, "Label");
    for _ in 0..2 {
        press("tab", cx);
        assert_eq!(focused_name(cx), "Days");
    }
}

#[gpui_kit::test]
fn a_status_bar_cuts_its_longest_item_and_keeps_the_last_in_view(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |_, _| {
            let c = dark();
            let item = |name: &'static str, label: &'static str| {
                status_item(name, label, "check", &c)
                    .on_click(|_, _, _| ())
                    .debug_selector(move || name.into())
            };
            status_bar(&c)
                .child(item("saved", "Saved 14:02"))
                .child(item("place", LONG))
                .child(div().flex_1())
                .child(item("zoom", "100%"))
                .into_any_element()
        },
        cx,
    );
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(1200.), px(400.)));
    cx.run_until_parked();
    let whole = ["saved", "zoom"].map(|name| bounds_of(name, cx).size.width);
    for wide in [420., 300.] {
        cx.simulate_resize(size(px(wide), px(400.)));
        cx.run_until_parked();
        assert_eq!(["saved", "zoom"].map(|name| bounds_of(name, cx).size.width), whole);
        assert_eq!(bounds_of("zoom", cx).right(), px(wide) - tokens::SPACE_8);
    }
    let place = bounds_of("place", cx).center();
    let (x, y) = (f32::from(place.x), f32::from(place.y));
    assert_eq!(rests(x, y, cx), 1);
    assert_eq!(rests(200., 300., cx), 0);
    // The keys show the whole text of the one that is cut.
    for tips in [0, 1, 0] {
        press("tab", cx);
        assert_eq!(tooltips(cx), tips);
    }
}

#[gpui_kit::test]
fn a_cut_status_text_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let bar: Draw = |_, _| {
        boxed(|name| {
            let c = dark();
            status_bar(&c)
                .child(status_item("place", name, "", &c))
                .into_any_element()
        })
    };
    only_the_long_one(bar, &[(20., 11.)], cx);
}

#[gpui_kit::test]
fn titles_keep_their_room_beside_two_actions(cx: &mut TestAppContext) {
    let heads: Draw = |_, _| {
        let c = dark();
        let two = |head: gpui_kit::Div, names: [&'static str; 2]| {
            head.children(names.map(|name| kit::button(name, name, &c).debug_selector(move || name.into())))
        };
        let views = ["Day", "Week", "Month", "Quarter", "Year"];
        let view = Choices::segments("view", "View", views, 1);
        let view = div().max_w_full().debug_selector(|| "view".into()).child(view);
        div()
            .child(two(
                kit::heading("Notebooks", None, &c),
                ["Import notes", "New notebook"],
            ))
            .child(two(kit::section("This week", &c), ["Show the archive", "Add a trip"]))
            .child(kit::setting("Start with", None, view, &c))
            .into_any_element()
    };
    let (_, cx) = shown(heads, cx);
    for wide in [240., 300., 420.] {
        let room = size(px(wide), px(500.));
        cx.simulate_resize(room);
        cx.run_until_parked();
        for name in ["Import notes", "New notebook", "Show the archive", "Add a trip", "view"] {
            let part = bounds_of(name, cx);
            assert!(
                part.left() >= px(0.) && part.right() <= px(wide),
                "{wide}: {name} {}",
                f32::from(part.right())
            );
        }
        // Beside the title, or on a line of its own.
        let import = bounds_of("Import notes", cx);
        assert!(
            import.left() == px(0.) || import.left() >= px(160.),
            "{wide}: {import:?}"
        );
    }
    // Side by side where there is room.
    cx.simulate_resize(size(px(700.), px(500.)));
    cx.run_until_parked();
    assert_eq!(bounds_of("Import notes", cx).top(), bounds_of("New notebook", cx).top());
    assert_eq!(bounds_of("view", cx).size.height, px(30.));
}

// Draws again with these words in `said`, which the parts of an accordion are made from.
fn now(words: &[&str], page: &Entity<Page>, cx: &mut VisualTestContext) {
    page.update(cx, |p, cx| {
        p.said = words.iter().map(|word| (*word).to_owned()).collect();
        cx.notify();
    });
    cx.run_until_parked();
}

// The titles of the open parts of an accordion, sorted.
fn open_parts(cx: &mut VisualTestContext) -> Vec<String> {
    let heads = nodes(cx).into_iter().filter(|n| n["aria"]["role"] == "Button");
    let open = heads.filter(|n| n["aria"]["expanded"] == true);
    let mut open: Vec<_> = open.map(|n| n["aria"]["label"].as_str().unwrap().to_owned()).collect();
    open.sort();
    open
}

// "+" starts open and "-" is disabled. What follows "#" is the id.
fn questions(state: &Page) -> Accordion {
    state.said.iter().fold(Accordion::new("help"), |all, word| {
        let (title, id) = word.split_once('#').map_or((&**word, None), |(t, id)| (t, Some(id)));
        let all = match title.split_at(1) {
            ("+", title) => all.open_part(title.to_owned(), "Text"),
            ("-", title) => all.disabled_part(title.to_owned()),
            _ => all.part(title.to_owned(), "Text"),
        };
        match id {
            Some(id) => all.part_id(id.to_owned()),
            None => all,
        }
    })
}

fn asked<'a>(words: &[&str], one: bool, cx: &'a mut TestAppContext) -> (Entity<Page>, &'a mut VisualTestContext) {
    let draw: Draw = if one {
        |state, _| questions(state).one_at_a_time().into_any_element()
    } else {
        |state, _| questions(state).into_any_element()
    };
    let (page, cx) = shown(draw, cx);
    cx.simulate_accessibility_activation();
    now(words, &page, cx);
    (page, cx)
}

#[gpui_kit::test]
fn a_part_stays_open_with_the_focus_as_others_come_go_and_move(cx: &mut TestAppContext) {
    let (page, cx) = asked(&["One", "Two"], false, cx);
    press("tab", cx);
    press("enter", cx);
    let orders: [&[&str]; 5] = [
        &["New", "One", "Two"],
        &["One", "Two"],
        &["Two", "New", "One"],
        &["-New", "One"],
        &["One"],
    ];
    for words in orders {
        now(words, &page, cx);
        assert_eq!(open_parts(cx), ["One"], "{words:?}");
        assert_eq!(focused_name(cx), "One", "{words:?}");
    }
    // The keys still reach it.
    now(&["Two", "One"], &page, cx);
    press("enter", cx);
    assert!(open_parts(cx).is_empty());
}

#[gpui_kit::test]
fn a_part_starts_as_it_says_and_comes_back_as_it_was_left(cx: &mut TestAppContext) {
    let (page, cx) = asked(&["One", "+Two"], false, cx);
    assert_eq!(open_parts(cx), ["Two"]);
    press("tab", cx);
    press("enter", cx);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(open_parts(cx), ["One"]);
    now(&["+Three", "-Four"], &page, cx);
    assert_eq!(open_parts(cx), ["Three"]);
    now(&["+Two", "One", "+Three", "+Four"], &page, cx);
    assert_eq!(open_parts(cx), ["Four", "One", "Three"]);
    // Closed while it is disabled, and then as it was.
    now(&["-One", "+Two"], &page, cx);
    assert!(open_parts(cx).is_empty());
    now(&["One", "+Two"], &page, cx);
    assert_eq!(open_parts(cx), ["One"]);
}

#[gpui_kit::test]
fn two_parts_with_one_title_open_apart(cx: &mut TestAppContext) {
    let (page, cx) = asked(&["Trip", "Trip"], false, cx);
    assert_eq!(count("Button", "Trip", cx), 2);
    press("tab", cx);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(open_parts(cx), ["Trip"]);
    now(&["New", "Trip", "Trip"], &page, cx);
    assert_eq!(open_parts(cx), ["Trip"]);
    // It is still the lower one.
    press("shift-tab", cx);
    press("enter", cx);
    assert_eq!(open_parts(cx), ["Trip", "Trip"]);
}

#[gpui_kit::test]
fn a_part_with_an_id_stays_open_as_its_title_changes(cx: &mut TestAppContext) {
    let (page, cx) = asked(&["Trip#oslo", "Trip#lom", "lom"], false, cx);
    press("tab", cx);
    press("tab", cx);
    press("enter", cx);
    now(&["Trip#lom", "lom"], &page, cx);
    assert_eq!(open_parts(cx), ["Trip"]);
    now(&["lom", "Trip#oslo", "2 trips#lom"], &page, cx);
    assert_eq!(open_parts(cx), ["2 trips"]);
    assert_eq!(focused_name(cx), "2 trips");
}

#[gpui_kit::test]
fn one_at_a_time_leaves_at_most_one_open_as_parts_come_and_go(cx: &mut TestAppContext) {
    let (page, cx) = asked(&["+One", "+Two"], true, cx);
    assert_eq!(open_parts(cx), ["One"]);
    press("tab", cx);
    press("tab", cx);
    press("enter", cx);
    assert_eq!(open_parts(cx), ["Two"]);
    // The one that stood open stays, also below one that comes open.
    now(&["+New", "One", "Two"], &page, cx);
    assert_eq!(open_parts(cx), ["Two"]);
    // Another opens while it is gone, so it comes back closed.
    now(&["One", "+Three"], &page, cx);
    assert_eq!(open_parts(cx), ["Three"]);
    now(&["Two", "One", "+Three"], &page, cx);
    assert_eq!(open_parts(cx), ["Three"]);
    // And open when nothing else did.
    now(&["Two", "One"], &page, cx);
    assert!(open_parts(cx).is_empty());
    now(&["Two", "One", "Three"], &page, cx);
    assert_eq!(open_parts(cx), ["Three"]);
}

#[gpui_kit::test]
fn a_row_cuts_its_other_parts_before_its_title(cx: &mut TestAppContext) {
    let rows: Draw = |_, _| {
        let c = dark();
        let row = |name: &'static str, title: &'static str| {
            kit::row(name, &c)
                .debug_selector(move || format!("row {name}"))
                .child(kit::lines(title, Some(LONG.into()), &c).debug_selector(move || format!("title {name}")))
                .child(Tag::new("state", "Waiting for payment"))
                .child(kit::end("22 Dec", c.fg_muted).debug_selector(move || format!("end {name}")))
        };
        let short = row("short", "Oslo");
        div().child(row("long", LONG)).child(short).into_any_element()
    };
    let (_, cx) = shown(rows, cx);
    let mut whole = px(0.);
    for wide in [800., 360., 300., 240.] {
        cx.simulate_resize(size(px(wide), px(400.)));
        cx.run_until_parked();
        let end = bounds_of("end long", cx);
        assert_eq!(end.right(), px(wide) - kit::ROW_PAD, "{wide}");
        assert!(bounds_of("title long", cx).size.width >= px(96.), "{wide}");
        // All rows are as high as in a wide page.
        let high = bounds_of("row long", cx).size.height;
        if wide == 800. {
            whole = high;
            assert_eq!(end.size.width, kit::END_W);
        }
        assert_eq!(high, whole, "{wide}");
        assert_eq!(bounds_of("row short", cx).size.height, whole, "{wide}");
    }
}

#[gpui_kit::test]
fn the_keys_reach_every_tool_in_a_narrow_toolbar(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let names = ["a", "b", "c", "d", "e", "f", "Share", "Export"];
            let tools = names.map(|name| {
                let page = page.clone();
                let tool = if name.len() == 1 {
                    kit::icon_button(name, name, "edit", &c)
                } else {
                    kit::button(name, name, &c)
                };
                tool.debug_selector(move || name.into())
                    .on_click(move |_, _, cx| say(&page, name, cx))
            });
            let bar = toolbar("tools", "Tools", &c).debug_selector(|| "bar".into());
            // Without another control End comes round to the first tool.
            let after = Button::new("after", "After");
            div().child(bar.children(tools)).child(after).into_any_element()
        },
        cx,
    );
    for wide in [240., 300., 640.] {
        let room = size(px(wide), px(300.));
        cx.simulate_resize(room);
        cx.run_until_parked();
        let bar = bounds_of("bar", cx);
        assert_eq!((bar.left(), bar.right()), (px(0.), px(wide)));
        for name in ["a", "f", "Share", "Export"] {
            let tool = bounds_of(name, cx);
            assert!(tool.is_contained_within(&bar), "{wide}: {name} {tool:?}");
        }
        // As high as before where one line is enough.
        assert_eq!(
            bar.size.height == tokens::H_HEADER + tokens::SPACE_6,
            wide == 640.,
            "{wide}"
        );
    }
    cx.simulate_resize(size(px(240.), px(300.)));
    for key in ["tab", "end", "enter", "left", "enter", "home", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Export", "Share", "a"]);
}

#[gpui_kit::test]
fn the_buttons_of_a_changed_field_stand_in_a_narrow_pane(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let c = dark();
            let [mine, other] = ["Keep my version", "Take the new version"].map(|name| {
                let page = page.clone();
                let button = kit::button(name, name, &c).debug_selector(move || name.into());
                button.on_click(move |_, _, cx| say(&page, name, cx))
            });
            kit::changed(LONG, mine, other, &c).into_any_element()
        },
        cx,
    );
    let names = ["Keep my version", "Take the new version"];
    for wide in [240., 300., 420.] {
        let room = size(px(wide), px(300.));
        cx.simulate_resize(room);
        cx.run_until_parked();
        for name in names {
            let button = bounds_of(name, cx);
            assert!(in_window(button, room), "{wide}: {name} {button:?}");
            press("tab", cx);
            press("enter", cx);
        }
    }
    assert_eq!(said(&page, cx), [names, names, names].concat());
}

#[gpui_kit::test]
fn a_long_chip_is_cut_and_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let chips: Draw = |_, _| {
        boxed(|name| {
            let chip = kit::chip("chip", name, false, &dark()).debug_selector(move || name.into());
            div().flex().flex_wrap().child(chip).into_any_element()
        })
    };
    only_the_long_one(chips, &[(20., 13.)], cx);
    let (_, cx) = shown(chips, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    assert_eq!(bounds_of(LONG, cx).size.width, px(240.));
    assert_eq!(count("Button", LONG, cx), 1);
    assert!(!texts(cx).iter().any(|text| text == LONG));
    // The keys show it too.
    for tips in [0, 1, 0] {
        press("tab", cx);
        assert_eq!(tooltips(cx), tips);
    }
}

#[gpui_kit::test]
fn a_cut_choice_of_a_select_shows_in_a_tooltip(cx: &mut TestAppContext) {
    let selects: Draw = |_, _| {
        boxed(|name| {
            let id = if name == LONG { "long" } else { "short" };
            let entry = Entry::new(name, "", |_, _| ());
            menu::select(id, name, Rc::new(vec![entry])).into_any_element()
        })
    };
    only_the_long_one(selects, &[(20., 16.)], cx);
    let (_, cx) = shown(selects, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    assert_eq!(count("Button", LONG, cx), 1);
    assert!(!texts(cx).iter().any(|text| text == LONG));
    // The keys show it too, until the menu opens.
    for tips in [0, 1] {
        press("tab", cx);
        assert_eq!(tooltips(cx), tips);
    }
    press("enter", cx);
    assert_eq!((menus_open(cx), tooltips(cx)), (1, 0));
}

fn long_menu(_: &Page, page: &Entity<Page>) -> AnyElement {
    let entry = |name: &'static str| {
        let page = page.clone();
        Entry::new(name, "", move |_, cx| say(&page, name, cx))
    };
    let entries = vec![
        entry(LONG).keys("f2").group(LONG),
        entry("Everything else, with a name as long as that of the first entry of this menu"),
        entry("Copy"),
    ];
    menu::more("more", entries).into_any_element()
}

#[gpui_kit::test]
fn a_cut_entry_of_a_menu_works_as_the_others_do(cx: &mut TestAppContext) {
    let (page, cx) = shown(long_menu, cx);
    cx.simulate_resize(size(px(240.), px(400.)));
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("enter", cx);
    // The name of the group is not told, as before.
    assert_eq!(count("MenuItem", LONG, cx), 1);
    assert!(!texts(cx).iter().any(|text| text.starts_with("Everything")));
    let places = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.render_frame(cx);
            [LONG, "Copy"].map(|name| window.find_by_label(name).bounds())
        })
    };
    let [long, copy] = places(cx);
    assert_eq!(long.size, copy.size);
    let middle = |b: Bounds<Pixels>| (f32::from(b.left()) + 40., f32::from(b.center().y));
    let ((x, y), (_, below)) = (middle(long), middle(copy));
    assert_eq!(rests(x, below, cx), 0);
    assert_eq!(rests(x, y, cx), 1);
    cx.simulate_click(point(px(x), px(y)), Default::default());
    cx.run_until_parked();
    // And with the keys.
    press("enter", cx);
    for key in ["home", "down", "enter"] {
        press(key, cx);
    }
    let all = said(&page, cx);
    assert_eq!(all[0], LONG);
    assert!(all[1].starts_with("Everything else"), "{all:?}");
}

#[gpui_kit::test]
fn a_screen_reader_gets_a_cut_label_once_and_in_full(cx: &mut TestAppContext) {
    let labels: Draw = |_, _| {
        let c = dark();
        let part = |part: AnyElement| div().flex().child(part);
        div()
            .w(px(240.))
            .child(part(kit::button("a", LONG, &c).into_any_element()))
            .child(part(kit::primary("b", LONG, "add", &c).into_any_element()))
            .child(kit::more_row("c", LONG, &c))
            .child(kit::section("Trips", &c).child(kit::more_link("f", LONG, &c)))
            .child(menu::count("d", LONG.into(), "Who is here".into(), vec![], c.fg))
            .child(kit::segmented([kit::seg_item("e", LONG, true, &c)], &c))
            .into_any_element()
    };
    let (_, cx) = shown(labels, cx);
    cx.simulate_accessibility_activation();
    assert_eq!(count("Button", LONG, cx), 4);
    assert_eq!(count("RadioButton", LONG, cx), 1);
    assert_eq!(count("Link", LONG, cx), 1);
    assert!(!texts(cx).iter().any(|text| text == LONG));
}

#[gpui_kit::test]
fn avatars_without_room_are_counted(cx: &mut TestAppContext) {
    let people: Draw = |_, _| {
        let people = (0..12).map(|i| tilework_gpui::Avatar::new(format!("Kim {i}")));
        tilework_gpui::avatars(people, 10, &dark()).into_any_element()
    };
    let (_, cx) = shown(people, cx);
    cx.simulate_accessibility_activation();
    for wide in [800., 240., 120., 20.] {
        cx.simulate_resize(size(px(wide), px(100.)));
        cx.run_until_parked();
        let faces = told("Image", cx).len();
        assert_eq!(texts(cx), [format!("+{}", 12 - faces)], "{wide}");
        match wide {
            800. => assert_eq!(faces, 10),
            20. => assert_eq!(faces, 1),
            _ => assert!((2..10).contains(&faces), "{faces} at {wide}"),
        }
    }
}

#[gpui_kit::test]
fn a_chip_with_a_tooltip_of_its_own_shows_one(cx: &mut TestAppContext) {
    let chips: Draw = |_, _| {
        boxed(|name| {
            let chip = kit::chip("chip", name, false, &dark()).tip("Only these trips");
            div().flex().flex_wrap().child(chip).into_any_element()
        })
    };
    let (_, cx) = shown(chips, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    for _ in 0..2 {
        press("tab", cx);
        assert_eq!(tooltips(cx), 1);
    }
}

// A row of tabs over a page that scrolls.
struct Strip {
    docs: bool,
    names: Vec<String>,
    at: usize,
    wide: Pixels,
    page: ScrollHandle,
}

impl Render for Strip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = self.names.clone();
        let pick = cx.listener(|strip, at: &usize, _, cx| {
            strip.at = *at;
            cx.notify();
        });
        let tabs = if self.docs {
            let tabs = names.into_iter().map(DocTab::new);
            DocTabs::new("tabs", "Trips", tabs, self.at)
                .on_pick(pick)
                .into_any_element()
        } else {
            Choices::tabs("tabs", "Trips", names, self.at)
                .on_pick(pick)
                .into_any_element()
        };
        div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.page)
            .child(div().w(self.wide).child(tabs))
            .child(div().h(px(3000.)))
    }
}

const WIDE: Pixels = px(300.);

fn strip(
    docs: bool,
    n: usize,
    at: usize,
    wide: Pixels,
    cx: &mut TestAppContext,
) -> (Entity<Strip>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |_, cx| {
            cx.new(|_| Strip {
                docs,
                names: (0..n).map(|i| format!("Journey {i}")).collect(),
                at,
                wide,
                page: ScrollHandle::new(),
            })
        })
    });
    let (handle, strip) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (strip, cx)
}

fn change(strip: &Entity<Strip>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Strip)) {
    strip.update(cx, |strip, cx| {
        change(strip);
        cx.notify();
    });
    cx.run_until_parked();
}

// The line of the chosen tab, which tells where the tab stands, unless none of it shows.
fn tab_line(cx: &mut VisualTestContext) -> Option<(f32, f32)> {
    cx.update(|window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let color = tilework_gpui::Theme::of(cx).c.accent_2;
        let quads = window.painted_quads();
        let line = quads.iter().find(|q| q.background == color.into())?;
        Some((
            line.bounds.left().as_f32() / scale,
            line.bounds.right().as_f32() / scale,
        ))
    })
}

fn chosen_shows(strip: &Entity<Strip>, cx: &mut VisualTestContext) -> bool {
    let wide = strip.read_with(cx, |s, _| s.wide.as_f32());
    tab_line(cx).is_some_and(|(left, right)| left >= 0. && right <= wide)
}

// Whether the left and the right side show that there are more tabs.
fn shades(wide: Pixels, cx: &mut VisualTestContext) -> [bool; 2] {
    cx.update(|window, cx| {
        window.render_frame(cx);
        let scale = window.scale_factor();
        let quads = window.painted_quads();
        [px(0.), wide - tokens::SPACE_16].map(|left| {
            quads.iter().any(|q| {
                let at = |v: gpui_kit::ScaledPixels, to: Pixels| (v.as_f32() / scale - to.as_f32()).abs() < 0.1;
                at(q.bounds.left(), left) && at(q.bounds.size.width, tokens::SPACE_16)
            })
        })
    })
}

fn scroll_tabs(by: gpui_kit::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(12.)),
        delta: ScrollDelta::Pixels(by),
        ..Default::default()
    });
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_chosen_tab_stays_in_view(cx: &mut TestAppContext) {
    for docs in [false, true] {
        let (strip, cx) = strip(docs, 7, 5, px(900.), cx);
        assert!(chosen_shows(&strip, cx));
        change(&strip, cx, |s| s.wide = WIDE);
        assert!(chosen_shows(&strip, cx), "narrower, documents {docs}");
        // One before it is closed, and a longer one comes before it, so that its place stays the same.
        change(&strip, cx, |s| {
            s.names.remove(0);
            s.names.insert(0, "Around the whole coast by train".into());
        });
        assert!(chosen_shows(&strip, cx), "another before it, documents {docs}");
        change(&strip, cx, |s| {
            s.names.insert(0, "First".into());
            s.at += 1;
        });
        assert!(chosen_shows(&strip, cx), "added before it, documents {docs}");
        change(&strip, cx, |s| {
            s.names.drain(..3);
            s.at -= 3;
        });
        assert!(chosen_shows(&strip, cx), "closed before it, documents {docs}");
        // The one after the closed one takes its place.
        change(&strip, cx, |s| {
            s.names.remove(s.at);
        });
        assert!(chosen_shows(&strip, cx), "closed, documents {docs}");
    }
}

#[gpui_kit::test]
fn tabs_stay_where_the_user_scrolled_them(cx: &mut TestAppContext) {
    for docs in [false, true] {
        let (strip, cx) = strip(docs, 9, 0, WIDE, cx);
        let (left, _) = tab_line(cx).unwrap();
        scroll_tabs(point(px(-30.), px(0.)), cx);
        let there = tab_line(cx);
        assert_eq!(there.unwrap().0, left - 30., "documents {docs}");
        for _ in 0..3 {
            change(&strip, cx, |_| ());
            assert_eq!(tab_line(cx), there, "documents {docs}");
        }
        for new in [
            (|s| s.wide -= px(20.)) as fn(&mut Strip),
            |s| s.names.insert(1, "New".into()),
            |s| s.at = 1,
        ] {
            change(&strip, cx, new);
            assert!(chosen_shows(&strip, cx), "documents {docs}");
            scroll_tabs(point(px(-250.), px(0.)), cx);
            assert!(!chosen_shows(&strip, cx), "documents {docs}");
        }
    }
}

#[gpui_kit::test]
fn a_shade_shows_at_the_side_where_more_tabs_are(cx: &mut TestAppContext) {
    for docs in [false, true] {
        for (n, at, sides) in [
            (2, 1, [false, false]),
            (9, 0, [false, true]),
            (9, 4, [true, true]),
            (9, 8, [true, false]),
        ] {
            let (_, cx) = strip(docs, n, at, WIDE, cx);
            assert_eq!(shades(WIDE, cx), sides, "{at} of {n}, documents {docs}");
        }
        // A press on the shade goes to the tab under it, and the next one comes into view.
        let (strip, cx) = strip(docs, 9, 4, WIDE, cx);
        for at in [5, 6] {
            cx.simulate_click(point(WIDE - px(4.), px(12.)), Default::default());
            cx.run_until_parked();
            assert_eq!(strip.read_with(cx, |s, _| s.at), at, "documents {docs}");
            assert!(chosen_shows(&strip, cx), "documents {docs}");
        }
    }
}

#[gpui_kit::test]
fn a_plain_wheel_moves_document_tabs_and_scrolls_the_page_over_others(cx: &mut TestAppContext) {
    for (docs, n) in [(false, 9), (true, 9), (true, 2)] {
        let (strip, cx) = strip(docs, n, 0, WIDE, cx);
        let moves = docs && n == 9;
        let (before, _) = tab_line(cx).unwrap();
        let page = |cx: &VisualTestContext| strip.read_with(cx, |s, _| s.page.offset().y);
        scroll_tabs(point(px(0.), px(-1.)), cx);
        let (left, _) = tab_line(cx).unwrap();
        assert_eq!(left - before, if moves { -1. } else { 0. }, "documents {docs}, {n}");
        assert_eq!(page(cx), if moves { px(0.) } else { px(-1.) }, "documents {docs}, {n}");
        if moves {
            // At the last tab the page goes on.
            scroll_tabs(point(px(0.), px(-5000.)), cx);
            assert_eq!((shades(WIDE, cx), page(cx)), ([true, false], px(0.)));
            scroll_tabs(point(px(0.), px(-10.)), cx);
            assert_eq!(page(cx), px(-10.));
        }
    }
}

// A part over a page that scrolls, in a window that goes back and forward with a swipe.
type Part = fn(&mut Window, &mut App) -> AnyElement;

struct Swiped {
    part: Part,
    page: ScrollHandle,
    went: Option<bool>,
}

impl Render for Swiped {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = cx.entity().downgrade();
        let listen = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                    let swipe = cx.default_global::<Swipe>();
                    if phase == DispatchPhase::Capture {
                        swipe.feed(event.delta, event.touch_phase);
                    } else if let Some(back) = swipe.finish() {
                        let _ = root.update(cx, |root, _| root.went = Some(back));
                    }
                });
            },
        );
        let page = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&self.page)
            .child(div().w(WIDE).child((self.part)(window, cx)))
            .child(div().h(px(3000.)));
        div()
            .relative()
            .size_full()
            .child(listen.absolute().inset_0())
            .child(page)
    }
}

fn swiped(part: Part, cx: &mut TestAppContext) -> (Entity<Swiped>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |_, cx| {
            cx.new(|_| Swiped {
                part,
                page: ScrollHandle::new(),
                went: None,
            })
        })
    });
    let (handle, root) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    (root, cx)
}

// Two fingers that move three times by `by` and lift. True when the page went back, false when it went forward.
fn swipe(by: gpui_kit::Point<Pixels>, root: &Entity<Swiped>, cx: &mut VisualTestContext) -> Option<bool> {
    let none = point(px(0.), px(0.));
    let moved = (by, TouchPhase::Moved);
    for (by, touch_phase) in [
        (none, TouchPhase::Started),
        moved,
        moved,
        moved,
        (none, TouchPhase::Ended),
    ] {
        cx.simulate_event(ScrollEvent {
            position: point(px(100.), px(20.)),
            delta: ScrollDelta::Pixels(by),
            touch_phase,
            ..Default::default()
        });
        cx.run_until_parked();
    }
    root.update(cx, |root, _| root.went.take())
}

// Where a swipe to the right and one to the left go, after the part was scrolled to its start and then by `x`.
fn ways(x: f32, root: &Entity<Swiped>, cx: &mut VisualTestContext) -> [Option<bool>; 2] {
    [40., -40.].map(|by| {
        for x in [5000., x] {
            scroll_tabs(point(px(x), px(0.)), cx);
        }
        swipe(point(px(by), px(0.)), root, cx)
    })
}

const BACK: Option<bool> = Some(true);
const FORWARD: Option<bool> = Some(false);

fn trips(n: usize) -> impl Iterator<Item = String> {
    (0..n).map(|i| format!("Journey {i}"))
}

fn page_tabs(n: usize) -> AnyElement {
    Choices::tabs("tabs", "Trips", trips(n), 0).into_any_element()
}

fn doc_tabs(n: usize) -> AnyElement {
    DocTabs::new("tabs", "Trips", trips(n).map(DocTab::new), 0).into_any_element()
}

fn code_of(times: usize) -> AnyElement {
    code_block("code", "let trip = 1; ".repeat(times), "rust", &dark()).into_any_element()
}

fn table_of(columns: &'static [Column]) -> AnyElement {
    let row = |i, _: &mut Window, _: &mut App| Row {
        frame: kit::row(i, &dark()),
        cells: vec![],
    };
    table::table("trips", columns, Sort::up("name"), |_, _, _| {}, 1, row).into_any_element()
}

fn wide_table(_: &mut Window, _: &mut App) -> AnyElement {
    const COLUMNS: &[Column] = &[
        Column::first("Trip", "name"),
        Column::new("Price", "price", px(200.)),
        Column::new("Nights", "nights", px(200.)),
    ];
    table_of(COLUMNS)
}

fn small_table(_: &mut Window, _: &mut App) -> AnyElement {
    const COLUMNS: &[Column] = &[Column::first("Trip", "name")];
    table_of(COLUMNS)
}

fn words(times: usize, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    window.use_keyed_state("words", cx, |window, cx| {
        InputState::new(window, cx).default_value("snow ".repeat(times))
    })
}

fn text_of(times: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    Field::text("Name", &words(times, window, cx))
        .label_hidden()
        .into_any_element()
}

fn number_of(times: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    Field::number("Name", &words(times, window, cx))
        .label_hidden()
        .into_any_element()
}

fn search_of(times: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    kit::search(&words(times, window, cx), &dark()).into_any_element()
}

#[gpui_kit::test]
fn a_swipe_leaves_the_page_only_where_a_part_has_no_more_to_show(cx: &mut TestAppContext) {
    let parts: [(&str, Part, Part); 7] = [
        ("tabs", |_, _| page_tabs(9), |_, _| page_tabs(2)),
        ("documents", |_, _| doc_tabs(9), |_, _| doc_tabs(1)),
        ("code", |_, _| code_of(9), |_, _| code_of(1)),
        ("table", wide_table, small_table),
        ("text", |w, cx| text_of(40, w, cx), |w, cx| text_of(1, w, cx)),
        ("number", |w, cx| number_of(40, w, cx), |w, cx| number_of(1, w, cx)),
        ("search", |w, cx| search_of(40, w, cx), |w, cx| search_of(1, w, cx)),
    ];
    for (name, wide, fits) in parts {
        let (root, cx) = swiped(wide, cx);
        assert_eq!(ways(0., &root, cx), [BACK, None], "{name} at the start");
        assert_eq!(ways(-130., &root, cx), [None, None], "{name} in the middle");
        assert_eq!(ways(-5000., &root, cx), [None, FORWARD], "{name} at the end");
        let (root, cx) = swiped(fits, cx);
        assert_eq!(ways(0., &root, cx), [BACK, FORWARD], "{name} that fit");
    }
}

#[gpui_kit::test]
fn an_upright_swipe_over_tabs_goes_nowhere(cx: &mut TestAppContext) {
    let tabs: [(Part, f32); 3] = [
        (|_, _| page_tabs(9), -120.),
        // They move first.
        (|_, _| doc_tabs(9), 0.),
        (|_, _| doc_tabs(1), -120.),
    ];
    for (i, (part, page)) in tabs.into_iter().enumerate() {
        let (root, cx) = swiped(part, cx);
        assert_eq!(swipe(point(px(0.), px(-40.)), &root, cx), None, "{i}");
        assert_eq!(root.read_with(cx, |r, _| r.page.offset().y), px(page), "{i}");
    }
}

// Each in a pane of 300: a short title and a long one, with a button after it.
fn bars(_: &Page, _: &Entity<Page>) -> AnyElement {
    let bar = |(id, name)| {
        let bar = window_bar(name, &dark()).child(IconButton::new("find", "Search", "search"));
        div().id(id).w(px(300.)).h(px(100.)).child(bar)
    };
    div()
        .children([("short", "Oslo"), ("long", LONG)].map(bar))
        .into_any_element()
}

#[gpui_kit::test]
fn a_cut_title_of_a_window_bar_shows_in_a_tooltip(cx: &mut TestAppContext) {
    only_the_long_one(bars, &[(100., 17.)], cx);
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_whole_title_of_a_window_bar_once(cx: &mut TestAppContext) {
    let (_, cx) = shown(bars, cx);
    cx.simulate_accessibility_activation();
    assert_eq!(texts(cx).iter().filter(|text| *text == LONG).count(), 1);
    assert!(!named(cx).iter().any(|(_, name)| name == LONG));
}

// A window of a test cannot be moved, and panics when it is asked to.
#[gpui_kit::test]
#[should_panic(expected = "not implemented")]
fn a_window_moves_by_its_cut_title(cx: &mut TestAppContext) {
    let (_, cx) = shown(bars, cx);
    // The tooltip shows as the press comes.
    cx.simulate_accessibility_activation();
    assert_eq!(rests(100., 117., cx), 1);
    let at = point(px(100.), px(117.));
    cx.simulate_mouse_down(at, MouseButton::Left, Default::default());
    cx.simulate_mouse_move(point(px(103.), px(117.)), Some(MouseButton::Left), Default::default());
}

// A text and a number field with this before and after their values, each in a box of 240 by 100.
struct Between([Entity<InputState>; 2], &'static str);

impl Render for Between {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let [text, number] = &self.0;
        let fields = [Field::text("Text", text), Field::number("Number", number)];
        let fields = fields.map(|field| field.label_hidden().prefix(self.1).suffix(self.1));
        div()
            .size_full()
            .children(fields.map(|field| div().w(px(240.)).h(px(100.)).child(field)))
    }
}

fn between<'a>(side: &'static str, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let states = [(); 2].map(|()| cx.new(|cx| InputState::new(window, cx).default_value("31")));
            cx.new(|_| Between(states, side))
        })
    });
    let (handle, _) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.update(|window, _| window.activate_window());
    cx.simulate_accessibility_activation();
    cx
}

#[gpui_kit::test]
fn a_cut_text_beside_a_value_shows_in_a_tooltip(cx: &mut TestAppContext) {
    for (side, tips) in [("kg", 0), (LONG, 1)] {
        let cx = between(side, cx);
        // Before and after the value of the text field, and then of the number.
        for (x, y) in [(15., 14.), (222., 14.), (40., 114.), (198., 114.)] {
            assert_eq!(rests(x, y, cx), tips, "{side} at {x}, {y}");
            assert_eq!(rests(600., 400., cx), 0, "{side} beside {x}, {y}");
        }
        // Over the value.
        assert_eq!(rests(120., 14., cx), 0, "{side}");
    }
}

#[gpui_kit::test]
fn a_screen_reader_gets_a_cut_unit_once_and_in_full(cx: &mut TestAppContext) {
    let cx = between(LONG, cx);
    let names: Vec<_> = named(cx).into_iter().map(|(_, name)| name).collect();
    for field in ["Text", "Number"] {
        let name = format!("{field}, {LONG}");
        assert_eq!(names.iter().filter(|n| **n == name).count(), 1, "{names:?}");
    }
    assert_eq!(names.iter().filter(|name| name.contains(LONG)).count(), 2, "{names:?}");
    assert!(!texts(cx).iter().any(|text| text.contains(LONG)));
}

thread_local! {
    static TRIPS: ScrollHandle = ScrollHandle::new();
    static BILLS: ScrollHandle = ScrollHandle::new();
}

// Rows whose ids are their numbers. A press says `name` and the number.
fn by_number(name: &'static str, rows: &[usize], page: &Entity<Page>, cx: &App) -> Vec<kit::Stop> {
    let c = dark();
    let row = |i: &usize| {
        let row = kit::row(*i, &c).child(format!("{name} {i}"));
        kit::stop(row, &c, cx).on_click(sayer(page, format!("{name} {i}")))
    };
    rows.iter().map(row).collect()
}

fn by_number_table(name: &'static str, rows: Vec<usize>, page: &Entity<Page>) -> table::Table {
    const COLUMNS: &[Column] = &[Column::first("Name", "")];
    let to = page.clone();
    table::table(
        name,
        COLUMNS,
        Sort::up(""),
        |_, _, _| {},
        rows.len(),
        move |i, _, cx| {
            let row = kit::row(rows[i], &dark()).on_click(sayer(&to, format!("{name} {}", rows[i])));
            Row {
                frame: kit::stop(row, &dark(), cx),
                cells: vec![div().child(rows[i].to_string()).into_any_element()],
            }
        },
    )
}

// The trips are the ones in `picked`.
fn two_lists(state: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let list = |name, rows: &[usize], scroll: &'static std::thread::LocalKey<ScrollHandle>| {
        keys::over(div(), name, Some(&scroll.with(Clone::clone))).children(by_number(name, rows, page, cx))
    };
    div()
        .child(Button::new("before", "Before").on_click(sayer(page, "before")))
        .child(list("trips", &kept_rows(state, 3), &TRIPS))
        .child(list("bills", &[0, 1, 2], &BILLS))
        .into_any_element()
}

fn two_tables(state: &Page, page: &Entity<Page>, _: &App) -> AnyElement {
    let list = |name, rows, scroll: &'static std::thread::LocalKey<ScrollHandle>| {
        let table = by_number_table(name, rows, page);
        keys::over(div(), name, Some(&scroll.with(Clone::clone))).child(table)
    };
    div()
        .child(Button::new("before", "Before").on_click(sayer(page, "before")))
        .child(list("trips", kept_rows(state, 3), &TRIPS))
        .child(list("bills", vec![0, 1, 2], &BILLS))
        .into_any_element()
}

#[gpui_kit::test]
fn two_lists_and_two_tables_with_the_same_ids_work_apart(cx: &mut TestAppContext) {
    for draw in [two_lists, two_tables] {
        let (page, cx) = listed(draw, cx);
        goes(
            &[
                ("tab", "before"),
                ("tab", "trips 0"),
                ("down", "trips 1"),
                ("down", "trips 2"),
                ("down", "trips 2"),
                ("tab", "bills 0"),
                ("down", "bills 1"),
                ("down", "bills 2"),
                ("down", "bills 2"),
                ("tab", "before"),
                ("shift-tab", "bills 2"),
                ("home", "bills 0"),
                ("shift-tab", "trips 2"),
                ("home", "trips 0"),
                ("up", "trips 0"),
                ("end", "trips 2"),
                ("up", "trips 1"),
                ("tab", "bills 0"),
                ("end", "bills 2"),
                ("shift-tab", "trips 1"),
                ("shift-tab", "before"),
            ],
            &page,
            cx,
        );
        close(cx);
    }
}

#[gpui_kit::test]
fn two_tables_with_the_same_ids_work_in_one_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, _| {
            let tables = ["trips", "bills"].map(|name| by_number_table(name, vec![0, 1], page));
            div()
                .child(Button::new("before", "Before").on_click(sayer(page, "before")))
                .child(keys::over(div(), "Money", None).children(tables))
                .into_any_element()
        },
        cx,
    );
    goes(
        &[
            ("tab", "before"),
            ("tab", "trips 0"),
            ("down", "trips 1"),
            ("down", "bills 0"),
            ("down", "bills 1"),
            ("down", "bills 1"),
            ("tab", "before"),
            ("shift-tab", "bills 1"),
            ("home", "trips 0"),
            ("end", "bills 1"),
            ("up", "bills 0"),
            ("up", "trips 1"),
        ],
        &page,
        cx,
    );
}

#[gpui_kit::test]
fn lists_with_the_same_ids_work_apart_in_two_windows(cx: &mut TestAppContext) {
    let draw = |_: &Page, page: &Entity<Page>, cx: &App| {
        div()
            .child(Button::new("before", "Before").on_click(sayer(page, "before")))
            .child(keys::over(div(), "Trips", None).children(by_number("trips", &[0, 1, 2], page, cx)))
            .into_any_element()
    };
    let (first, one) = listed(draw, cx);
    let one = one.clone().into_mut();
    let (second, two) = listed(draw, cx);
    goes(
        &[("tab", "before"), ("tab", "trips 0"), ("down", "trips 1")],
        &first,
        one,
    );
    let row = focus_now(one);
    goes(
        &[
            ("tab", "before"),
            ("tab", "trips 0"),
            ("end", "trips 2"),
            ("down", "trips 2"),
        ],
        &second,
        two,
    );
    assert_ne!(focus_now(two), row);
    assert_eq!(focus_now(one), row);
    goes(&[("down", "trips 2"), ("home", "trips 0")], &first, one);
    enter("trips 2", &second, two);
    goes(
        &[("tab", "before"), ("tab", "trips 2"), ("up", "trips 1")],
        &second,
        two,
    );

    // Each window finds its own row again.
    for (page, cx, at) in [(&first, &mut *one, "trips 0"), (&second, &mut *two, "trips 1")] {
        cx.update(|window, cx| keys::leave("Trips", window, cx));
        goes(&[("tab", "before")], page, cx);
        cx.update(|window, cx| keys::again("Trips", window, cx));
        cx.run_until_parked();
        enter(at, page, cx);
    }
    // One that closes leaves the other as it is.
    close(two);
    goes(&[("down", "trips 1"), ("down", "trips 2")], &first, one);
}

#[gpui_kit::test]
fn an_app_finds_the_row_in_the_right_one_of_two_lists(cx: &mut TestAppContext) {
    let go = |id: usize, scroll: &'static std::thread::LocalKey<ScrollHandle>, cx: &mut VisualTestContext| {
        let scroll = scroll.with(Clone::clone);
        cx.update(|window, cx| keys::go(id, &scroll, window, cx));
        cx.run_until_parked();
    };
    for draw in [two_lists, two_tables] {
        let (page, cx) = listed(draw, cx);
        for (id, scroll, at) in [
            (1, &BILLS, "bills 1"),
            (1, &TRIPS, "trips 1"),
            (0, &TRIPS, "trips 0"),
            (0, &BILLS, "bills 0"),
        ] {
            go(id, scroll, cx);
            enter(at, &page, cx);
        }
        // One that shows only in the next frame, although the other list has a row with this id already.
        keep([0], &page, cx);
        let trips = TRIPS.with(Clone::clone);
        cx.update(|window, cx| keys::go(2_usize, &trips, window, cx));
        keep([0, 1, 2], &page, cx);
        enter("trips 2", &page, cx);

        // Any other scroll finds a row that has its id for itself.
        keep([0, 1, 2, 7], &page, cx);
        cx.update(|window, cx| keys::go(7_usize, &ScrollHandle::new(), window, cx));
        cx.run_until_parked();
        enter("trips 7", &page, cx);

        // Each list has the row it was left at.
        go(1, &TRIPS, cx);
        cx.update(|window, cx| keys::leave("trips", window, cx));
        go(2, &BILLS, cx);
        cx.update(|window, cx| keys::leave("bills", window, cx));
        for (context, at) in [("trips", "trips 1"), ("bills", "bills 2"), ("trips", "trips 1")] {
            cx.update(|window, cx| keys::again(context, window, cx));
            cx.run_until_parked();
            enter(at, &page, cx);
        }
        close(cx);
    }
}

#[gpui_kit::test]
fn a_row_keeps_the_focus_as_it_moves_beside_a_list_with_the_same_ids(cx: &mut TestAppContext) {
    for draw in [two_lists, two_tables] {
        let (page, cx) = listed(draw, cx);
        goes(&[("tab", "before"), ("tab", "trips 0"), ("down", "trips 1")], &page, cx);
        let row = focus_now(cx);
        for order in [vec![0, 1, 2], vec![2, 1, 0], vec![1, 2, 0], vec![5, 4, 3, 1]] {
            keep(order, &page, cx);
            assert_eq!(focus_now(cx), row);
            enter("trips 1", &page, cx);
        }
        // The one in its place gets the focus when it goes, also while the other list has a row with its id.
        keep([5, 4, 3], &page, cx);
        enter("trips 3", &page, cx);
        goes(&[("tab", "bills 0"), ("down", "bills 1")], &page, cx);
        close(cx);
    }
}

#[gpui_kit::test]
fn a_row_keeps_the_focus_as_it_moves_to_another_part_of_its_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let (soon, later) = if state.open {
                (&[0][..], &[2, 1][..])
            } else {
                (&[0, 1][..], &[2][..])
            };
            let part = |id, rows| div().id(id).children(by_number("trips", rows, page, cx));
            keys::over(div(), "Trips", None)
                .child(part("soon", soon))
                .child(part("later", later))
                .into_any_element()
        },
        cx,
    );
    goes(&[("tab", "trips 0"), ("down", "trips 1")], &page, cx);
    open_page(true, &page, cx);
    enter("trips 1", &page, cx);
    goes(&[("up", "trips 2"), ("up", "trips 0"), ("end", "trips 1")], &page, cx);
}

struct Rows(Entity<Page>);

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        keys::over(div(), "Trips", None).children(by_number("trips", &[0, 1, 2], &self.0, cx))
    }
}

#[gpui_kit::test]
fn a_page_in_a_new_view_finds_its_row_again(cx: &mut TestAppContext) {
    thread_local! {
        static VIEW: std::cell::RefCell<Option<Entity<Rows>>> = const { std::cell::RefCell::new(None) };
    }
    let (page, cx) = listed(
        |state, page, _| {
            let view = VIEW.with(|view| view.borrow().clone()).filter(|_| !state.open);
            div()
                .child(Button::new("before", "Before").on_click(sayer(page, "before")))
                .children(view)
                .into_any_element()
        },
        cx,
    );
    let anew = |cx: &mut VisualTestContext| {
        let view = cx.update(|_, cx| cx.new(|_| Rows(page.clone())));
        VIEW.with(|old| old.replace(Some(view)));
    };
    anew(cx);
    open_page(false, &page, cx);
    goes(&[("tab", "before"), ("tab", "trips 0"), ("down", "trips 1")], &page, cx);
    // In the same frame.
    anew(cx);
    open_page(false, &page, cx);
    enter("trips 1", &page, cx);
    // After another page.
    cx.update(|window, cx| keys::leave("Trips", window, cx));
    open_page(true, &page, cx);
    goes(&[("tab", "before")], &page, cx);
    anew(cx);
    cx.update(|window, cx| keys::again("Trips", window, cx));
    open_page(false, &page, cx);
    enter("trips 1", &page, cx);
    // Tab finds it too.
    goes(&[("tab", "before")], &page, cx);
    open_page(true, &page, cx);
    anew(cx);
    open_page(false, &page, cx);
    goes(&[("tab", "trips 1")], &page, cx);
    VIEW.with(|view| view.replace(None));
}

#[gpui_kit::test]
fn an_app_finds_a_row_that_is_in_no_list(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |state, page, cx| {
            let rows = by_number("trips", &kept_rows(state, 3), page, cx);
            div().children(rows).into_any_element()
        },
        cx,
    );
    for id in [1, 0, 2] {
        cx.update(|window, cx| keys::go(id as usize, &ScrollHandle::new(), window, cx));
        cx.run_until_parked();
        enter(&format!("trips {id}"), &page, cx);
    }
    cx.update(|window, cx| keys::go(7_usize, &ScrollHandle::new(), window, cx));
    keep([0, 7], &page, cx);
    enter("trips 7", &page, cx);
}

// Between two buttons, one control at a time, which is `off` while the app saves.
struct Saving {
    page: FocusHandle,
    at: usize,
    off: bool,
    said: Vec<String>,
    line: Entity<InputState>,
    lines: Entity<TextareaState>,
    number: Entity<InputState>,
    code: Entity<OtpState>,
    town: Entity<SelectState<SearchableVec<SharedString>>>,
    stops: Entity<ComboboxState<SearchableVec<SharedString>>>,
    day: Entity<DatePickerState>,
    hour: Entity<TimeFieldState>,
    volume: Entity<SliderState>,
}

type Draws = fn(&Saving, bool, Say) -> AnyElement;
type Say = Rc<dyn Fn(&mut App)>;

// Each control that can be disabled: the name a screen reader gets, how often Tab is pressed to reach it, a key that does
// something in it, and how it is drawn.
const SAVING: [(&str, usize, &str, Draws); 26] = [
    ("Save", 1, "enter", |_, off, say| {
        Button::new("it", "Save")
            .disabled(off)
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("More", 2, "enter", |_, off, _| {
        Button::new("it", "Save")
            .disabled(off)
            .others(vec![Entry::new("Later", "", |_, _| {})])
            .into_any_element()
    }),
    ("Pin", 1, "space", |_, off, say| {
        IconButton::new("it", "Pin", "pinned")
            .disabled(off)
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Help", 1, "enter", |_, off, say| {
        Link::new("it", "Help")
            .disabled(off)
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Terms", 1, "space", |_, off, say| {
        Checkbox::new("it", "Terms", false)
            .disabled(off)
            .on_change(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Sync", 1, "space", |_, off, say| {
        Switch::new("it", "Sync", false)
            .disabled(off)
            .on_change(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Tickets", 1, "enter", |_, off, say| {
        FilePicker::new("it", "Tickets")
            .disabled(off)
            .on_pick(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Week", 1, "down", |_, off, say| {
        Choices::radio("it", "Range", ["Day", "Week", "Month"], 1)
            .disabled(off)
            .on_pick(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Week", 1, "right", |_, off, say| {
        Choices::segments("it", "Range", ["Day", "Week", "Month"], 1)
            .disabled(off)
            .on_pick(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Week", 1, "left", |_, off, say| {
        Choices::tabs("it", "Range", ["Day", "Week", "Month"], 1)
            .disabled(off)
            .on_pick(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Page 2", 3, "enter", |_, off, say| {
        Pagination::new("it", 1, 3)
            .disabled(off)
            .on_pick(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Baggage", 1, "enter", |_, off, _| {
        let all = Accordion::new("it");
        if off {
            all.disabled_part("Baggage")
        } else {
            all.part("Baggage", "Two bags")
        }
        .into_any_element()
    }),
    ("Remove Oslo", 1, "enter", |_, off, say| {
        Tag::new("it", "Oslo")
            .disabled(off)
            .on_remove(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("New", 1, "enter", |_, off, say| {
        let make = if off { kit::primary_off } else { kit::primary };
        make("it", "New", "add", &dark())
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Edit", 1, "space", |_, off, say| {
        let make = if off { kit::icon_button_off } else { kit::icon_button };
        make("it", "Edit", "edit", &dark())
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
    ("Line", 1, "x", |s, off, _| {
        Field::text("Line", &s.line).disabled(off).into_any_element()
    }),
    ("Lines", 1, "x", |s, off, _| {
        Field::area("Lines", &s.lines).disabled(off).into_any_element()
    }),
    ("Bags", 1, "4", |s, off, _| {
        Field::number("Bags", &s.number).disabled(off).into_any_element()
    }),
    ("Code", 1, "4", |s, off, _| {
        Field::code("Code", &s.code).disabled(off).into_any_element()
    }),
    ("Town", 1, "enter", |s, off, _| {
        Field::select("Town", &s.town).disabled(off).into_any_element()
    }),
    ("Stops", 1, "enter", |s, off, _| {
        Field::combobox("Stops", &s.stops).disabled(off).into_any_element()
    }),
    ("Day", 1, "enter", |s, off, _| {
        Field::date("Day", &s.day).disabled(off).into_any_element()
    }),
    ("Hour", 1, "up", |s, off, _| {
        Field::time("Hour", &s.hour).disabled(off).into_any_element()
    }),
    ("Volume", 1, "right", |s, off, _| {
        Field::slider("Volume", &s.volume).disabled(off).into_any_element()
    }),
    ("Terms", 1, "space", |_, off, say| {
        let one = Checkbox::new("it", "Terms", None)
            .help("Of the trip")
            .disabled(off)
            .on_change(move |_, _, cx| say(cx));
        Field::new("Before you book", one).into_any_element()
    }),
    ("Docs", 1, "enter", |_, off, say| {
        Link::new("it", "Docs")
            .url("https://example.com")
            .disabled(off)
            .on_click(move |_, _, cx| say(cx))
            .into_any_element()
    }),
];

impl Render for Saving {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let say: Say = Rc::new(move |cx| this.update(cx, |s, _| s.said.push("done".into())));
        div()
            .size_full()
            .child(div().id("page").track_focus(&self.page))
            .child(Button::new("before", "Before"))
            .child(
                div()
                    .id(("control", self.at))
                    .test_support()
                    .w(px(300.))
                    .child(SAVING[self.at].3(self, self.off, say)),
            )
            .child(Button::new("after", "After"))
    }
}

impl Saving {
    // All that a key or a click can change in a control.
    fn values(&self, cx: &App) -> String {
        format!(
            "{:?} {} {} {} {} {:?} {:?} {:?} {:?} {:?}",
            self.said,
            self.line.read(cx).value(),
            self.lines.read(cx).value(),
            self.number.read(cx).value(),
            self.code.read(cx).value(),
            self.town.read(cx).selected_value(),
            self.stops.read(cx).selected_values(),
            self.day.read(cx).date(),
            self.hour.read(cx).time(),
            self.volume.read(cx).value(),
        )
    }
}

fn saving(cx: &mut TestAppContext) -> (Entity<Saving>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let towns = || SearchableVec::new(["Oslo", "Bergen"].map(SharedString::from).to_vec());
            let saving = Saving {
                page: cx.focus_handle(),
                at: 0,
                off: false,
                said: vec![],
                line: cx.new(|cx| InputState::new(window, cx)),
                lines: cx.new(|cx| TextareaState::new(window, cx)),
                number: cx.new(|cx| InputState::new(window, cx).default_value("2")),
                code: cx.new(|cx| OtpState::new(4, window, cx)),
                town: cx.new(|cx| SelectState::new(towns(), Some(IndexPath::new(0)), window, cx)),
                stops: cx.new(|cx| ComboboxState::new(towns(), vec![], window, cx).multiple(true)),
                day: cx.new(|cx| DatePickerState::new(window, cx)),
                hour: cx.new(|cx| TimeFieldState::new(window, cx)),
                volume: cx.new(|_| SliderState::new().default_value(40.)),
            };
            cx.new(|_| saving)
        })
    });
    let (handle, view) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (view, cx)
}

fn turn(off: bool, view: &Entity<Saving>, cx: &mut VisualTestContext) {
    view.update(cx, |s, cx| {
        s.off = off;
        cx.notify();
    });
    cx.run_until_parked();
}

// Shows the control at `at` and goes to it with Tab.
fn start(at: usize, view: &Entity<Saving>, cx: &mut VisualTestContext) {
    view.update_in(cx, |s, window, cx| {
        (s.at, s.off) = (at, false);
        s.page.focus(window, cx);
        cx.notify();
    });
    cx.run_until_parked();
    for _ in 0..=SAVING[at].1 {
        press("tab", cx);
    }
}

#[gpui_kit::test]
fn a_control_that_is_disabled_keeps_the_focus_until_tab(cx: &mut TestAppContext) {
    let (view, cx) = saving(cx);
    let values = |cx: &VisualTestContext| view.read_with(cx, |s, cx| s.values(cx));
    let open = |cx: &mut VisualTestContext| nodes(cx).iter().any(|n| n["aria"]["expanded"] == true);
    for (at, (name, _, key, _)) in SAVING.into_iter().enumerate() {
        let what = format!("{name}, {at}");
        for (leave, to) in [("tab", "After"), ("shift-tab", "Before")] {
            start(at, &view, cx);
            let had = focus_of(cx);
            let focus = focus_now(cx);
            // gpui-kit gives a combobox no name, so the group around it has the focus.
            let told = if name == "Stops" {
                ("Group".into(), name.into())
            } else {
                had
            };
            let before = values(cx);
            turn(true, &view, cx);
            let kept = |cx: &mut VisualTestContext, by: &str| {
                assert_eq!(focus_now(cx), focus, "{what}: {by}");
                assert_eq!(focus_of(cx), told, "{what}: {by}");
                assert_eq!(values(cx), before, "{what}: {by}");
                assert!(!cx.did_prompt_for_paths(), "{what}: {by}");
            };
            kept(cx, "disabled");
            for key in ["enter", "space", "up", "down", "left", "right", "home", "x", "4"] {
                press(key, cx);
                kept(cx, key);
            }
            let middle = cx.update(|window, cx| {
                window.render_frame(cx);
                window.find(("control", at)).bounds().center()
            });
            // The app itself leaves `on_click` out of the ones of `kit`, and this one tests the keys with it.
            let places = [middle, point(px(12.), middle.y)];
            for place in places.into_iter().filter(|_| !["New", "Edit"].contains(&name)) {
                cx.simulate_click(place, Default::default());
                cx.run_until_parked();
                kept(cx, "click");
            }
            press(leave, cx);
            assert_eq!(focused_name(cx), to, "{what}");
            // Now it is passed.
            for (key, to) in [("tab", "After"), ("shift-tab", "Before"), ("tab", "After")] {
                if focused_name(cx) != to {
                    press(key, cx);
                }
                assert_eq!(focused_name(cx), to, "{what}: {key}");
            }
        }
        // It works again, with the focus still on it.
        start(at, &view, cx);
        let (had, focus) = (focus_of(cx), focus_now(cx));
        turn(true, &view, cx);
        turn(false, &view, cx);
        assert_eq!((focus_of(cx), focus_now(cx)), (had.clone(), focus.clone()), "{what}");
        let before = (values(cx), open(cx));
        press(key, cx);
        let asked = cx.did_prompt_for_paths();
        if asked {
            cx.simulate_path_prompt_response(|_| None);
        }
        let after = (values(cx), open(cx));
        assert!(asked || before != after || focus_now(cx) != focus, "{what}: {key}");
        press("escape", cx);
    }
}

#[gpui_kit::test]
fn a_list_that_is_open_as_its_field_is_disabled_closes(cx: &mut TestAppContext) {
    let (view, cx) = saving(cx);
    for (at, (name, ..)) in SAVING.into_iter().enumerate() {
        if !["Town", "Stops", "Day"].contains(&name) {
            continue;
        }
        start(at, &view, cx);
        let field = focus_now(cx);
        press("enter", cx);
        assert_ne!(focus_now(cx), field, "{name}");
        turn(true, &view, cx);
        assert_eq!(focus_now(cx), field, "{name}");
        let before = view.read_with(cx, |s, cx| s.values(cx));
        for key in ["down", "enter"] {
            press(key, cx);
        }
        assert_eq!(view.read_with(cx, |s, cx| s.values(cx)), before, "{name}");
        press("tab", cx);
        assert_eq!(focused_name(cx), "After", "{name}");
    }
}

// One field of a kind, after a part that can have the focus.
struct OneField {
    focus: FocusHandle,
    make: Box<dyn Fn() -> Field>,
    required: bool,
    hidden: bool,
    help: Option<&'static str>,
    error: Option<&'static str>,
}

impl Render for OneField {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let field = (self.make)().error(self.error);
        let field = if self.required { field.required() } else { field };
        let field = if self.hidden { field.label_hidden() } else { field };
        let field = match self.help {
            Some(help) => field.help(help),
            None => field,
        };
        div()
            .size_full()
            .child(div().id("before").track_focus(&self.focus))
            .child(field)
    }
}

const KINDS: [&str; 9] = [
    "text", "area", "number", "code", "select", "combobox", "date", "time", "slider",
];

fn one_field<'a>(kind: &'static str, cx: &'a mut TestAppContext) -> (Entity<OneField>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, move |window, cx| {
            let make: Box<dyn Fn() -> Field> = match kind {
                "text" => {
                    let state = cx.new(|cx| InputState::new(window, cx));
                    Box::new(move || Field::text("Size", &state).suffix("kg"))
                }
                "area" => {
                    let state = cx.new(|cx| TextareaState::new(window, cx));
                    Box::new(move || Field::area("Size", &state))
                }
                "number" => {
                    let state = cx.new(|cx| InputState::new(window, cx));
                    Box::new(move || Field::number("Size", &state).suffix("kg"))
                }
                "code" => {
                    let state = cx.new(|cx| OtpState::new(4, window, cx));
                    Box::new(move || Field::code("Size", &state))
                }
                "select" => {
                    let state = select_state(["Oslo", "Bergen"], None, window, cx);
                    Box::new(move || Field::select("Size", &state))
                }
                "combobox" => {
                    let list = SearchableVec::new(vec![SharedString::from("Oslo")]);
                    let state = cx.new(|cx| ComboboxState::new(list, vec![], window, cx));
                    Box::new(move || Field::combobox("Size", &state))
                }
                "date" => {
                    let state = cx.new(|cx| DatePickerState::new(window, cx));
                    Box::new(move || Field::date("Size", &state))
                }
                "time" => {
                    let state = cx.new(|cx| TimeFieldState::new(window, cx));
                    Box::new(move || Field::time("Size", &state))
                }
                _ => {
                    let state = cx.new(|_| SliderState::new().default_value(20.0..60.0));
                    Box::new(move || Field::slider("Size", &state))
                }
            };
            let focus = cx.focus_handle();
            focus.focus(window, cx);
            cx.new(|_| OneField {
                focus,
                make,
                required: false,
                hidden: false,
                help: None,
                error: None,
            })
        })
    });
    let (handle, view) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    (view, cx)
}

// The name of the part with the focus, or of the group it is in.
fn name_at_focus(cx: &mut VisualTestContext) -> String {
    let tree = cx.update(|window, cx| {
        window.render_frame(cx);
        window.debug_a11y_tree_json().unwrap()
    });
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    let mut at = tree["gpui_focus"].as_str().unwrap();
    loop {
        if let Some(name) = nodes[at]["aria"]["label"].as_str() {
            return name.to_owned();
        }
        let holds = |node: &serde_json::Value| {
            let children = node["children"].as_array();
            children.is_some_and(|all| all.iter().any(|child| child == at))
        };
        let around = nodes.iter().find(|(_, node)| holds(node));
        at = around.expect("no name around the focus").0;
    }
}

fn set_field(field: &Entity<OneField>, change: impl FnOnce(&mut OneField), cx: &mut VisualTestContext) {
    field.update(cx, |field, cx| {
        change(field);
        cx.notify();
    });
    cx.run_until_parked();
}

fn leave(field: &Entity<OneField>, cx: &mut VisualTestContext) {
    let before = field.read_with(cx, |field, _| field.focus.clone());
    cx.update(|window, cx| before.focus(window, cx));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_screen_reader_gets_the_help_or_the_error_with_each_kind_of_field(cx: &mut TestAppContext) {
    let texts = [
        (None, None, ""),
        (Some("Without the box"), None, ", Without the box"),
        (None, Some("Too large"), ", error: Too large"),
        (Some("Without the box"), Some("Too large"), ", error: Too large"),
    ];
    for kind in KINDS {
        let (field, cx) = one_field(kind, cx);
        for (required, hidden) in [(false, false), (true, false), (true, true)] {
            for (help, error, about) in texts {
                leave(&field, cx);
                let set = |f: &mut OneField| (f.required, f.hidden, f.help, f.error) = (required, hidden, help, error);
                set_field(&field, set, cx);
                let unit = if ["text", "number"].contains(&kind) { ", kg" } else { "" };
                let must = if required { ", required" } else { "" };
                let handles: &[&str] = if kind == "slider" {
                    &[", lower value", ", upper value"]
                } else {
                    &[""]
                };
                for handle in handles {
                    press("tab", cx);
                    assert_eq!(name_at_focus(cx), format!("Size{unit}{must}{handle}{about}"), "{kind}");
                }
            }
        }
    }
}

#[gpui_kit::test]
fn an_error_is_read_out_once_each_time_it_comes_or_changes(cx: &mut TestAppContext) {
    // What is read out by itself, with the part that says it.
    fn news(cx: &mut VisualTestContext) -> Option<(String, String)> {
        let node = nodes(cx).into_iter().find(|n| n["aria"]["role"] == "Status")?;
        let text = node["aria"]["label"].as_str().unwrap().to_owned();
        Some((node["accesskit_id"].to_string(), text))
    }
    let steps = [
        None,
        Some("Too large"),
        Some("Too large"),
        Some("Too small"),
        None,
        Some("Too small"),
        None,
    ];
    for kind in KINDS {
        for at_field in [false, true] {
            let (field, cx) = one_field(kind, cx);
            set_field(&field, |f| f.help = Some("Without the box"), cx);
            if at_field {
                press("tab", cx);
            }
            let mut last = news(cx);
            let mut heard = vec![];
            for error in steps {
                set_field(&field, |f| f.error = error, cx);
                let now = news(cx);
                heard.extend(now.clone().filter(|_| now != last).map(|(_, text)| text));
                last = now;
                if at_field {
                    // The name would be read out too if it changed.
                    let name = name_at_focus(cx);
                    assert!(name.ends_with(", Without the box"), "{kind}: {name}");
                }
            }
            assert_eq!(heard, ["Too large", "Too small", "Too small"], "{kind}");
        }
    }
}

#[gpui_kit::test]
fn the_name_of_a_field_changes_once_while_the_user_corrects_it(cx: &mut TestAppContext) {
    for kind in KINDS {
        let (field, cx) = one_field(kind, cx);
        set_field(&field, |f| f.error = Some("2 too many"), cx);
        press("tab", cx);
        assert!(name_at_focus(cx).ends_with(", error: 2 too many"), "{kind}");
        set_field(&field, |f| f.error = Some("1 too many"), cx);
        let name = name_at_focus(cx);
        assert!(!name.contains("many"), "{kind}: {name}");
        for error in [None, Some("1 too many"), Some("2 too many")] {
            set_field(&field, |f| f.error = error, cx);
            assert_eq!(name_at_focus(cx), name, "{kind}");
        }
        leave(&field, cx);
        press("tab", cx);
        assert!(name_at_focus(cx).ends_with(", error: 2 too many"), "{kind}");
    }
}

#[gpui_kit::test]
fn an_error_that_comes_with_the_focus_is_only_read_out_by_itself(cx: &mut TestAppContext) {
    let (field, cx) = one_field("text", cx);
    // As Save does.
    cx.update(|window, cx| {
        window.focus_next(cx);
        field.update(cx, |field, cx| {
            field.error = Some("Too large");
            cx.notify();
        });
    });
    cx.run_until_parked();
    assert_eq!(name_at_focus(cx), "Size, kg");
    assert_eq!(news_ids(cx).len(), 1);
    // Back from another window.
    cx.deactivate_window();
    cx.run_until_parked();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert_eq!(name_at_focus(cx), "Size, kg, error: Too large");
}

// Presses at one place with these counts, as the system tells them.
fn clicks(at: gpui_kit::Point<Pixels>, button: MouseButton, counts: &[usize], cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(at, None, Default::default());
    for &click_count in counts {
        cx.simulate_event(MouseDownEvent {
            position: at,
            modifiers: Default::default(),
            button,
            click_count,
            first_mouse: false,
        });
        cx.run_until_parked();
        cx.simulate_event(MouseUpEvent {
            position: at,
            modifiers: Default::default(),
            button,
            click_count,
        });
        cx.run_until_parked();
    }
}

const LEFT: MouseButton = MouseButton::Left;
// Beside the card of each kind.
const FAR: (f32, f32) = (6., 500.);

// A button over the whole page that opens a layer of the kind in `picked`.
fn opens(state: &Page, page: &Entity<Page>) -> AnyElement {
    let kind = state.picked.clone().unwrap_or_default();
    let does = |word: &'static str, open: bool| {
        let page = page.clone();
        move |cx: &mut App| {
            page.update(cx, |p, _| p.open = open);
            say(&page, word, cx);
        }
    };
    let (open, close, yes, inner) = (
        does("open", true),
        does("close", false),
        does("yes", false),
        does("inner", true),
    );
    if kind == "popover" {
        return popover("over", Button::new("opener", "Opener"), move |_, _| "What to show")
            .open(state.open)
            .on_open_change(move |now, _, cx| if *now { open(cx) } else { close(cx) })
            .into_any_element();
    }
    let modal = |close: Box<dyn Fn(&mut App)>| {
        let inner = inner.clone();
        Modal::new("over", "New trip", move |_, _, cx| close(cx)).child(
            div()
                .debug_selector(|| "inner".into())
                .child(Button::new("inner", "Inner").on_click(move |_, _, cx| inner(cx))),
        )
    };
    let over = state.open.then(|| match kind.as_str() {
        "modal" => modal(Box::new(close)).into_any_element(),
        "side" => modal(Box::new(close)).side().into_any_element(),
        "held" => modal(Box::new(close)).held().into_any_element(),
        "palette" => CommandPalette::new("over", move |_, cx| close(cx))
            .command(Command::new("New", "", move |_, cx| yes(cx)))
            .into_any_element(),
        _ => kit::dialog(
            "over",
            "Leave?",
            "Now.",
            "Leave",
            move |_, _, cx| yes(cx),
            move |_, _, cx| close(cx),
        )
        .into_any_element(),
    });
    div()
        .size_full()
        .child(
            div()
                .id("opener")
                .track_focus(&state.field)
                .size_full()
                .on_click(move |_, _, cx| open(cx)),
        )
        .children(over)
        .into_any_element()
}

fn opener<'a>(kind: &str, cx: &'a mut TestAppContext) -> (Entity<Page>, &'a mut VisualTestContext) {
    let (page, cx) = shown(opens, cx);
    page.update(cx, |p, cx| {
        p.picked = Some(kind.to_owned());
        cx.notify();
    });
    cx.run_until_parked();
    (page, cx)
}

#[gpui_kit::test]
fn a_double_click_opens_each_layer_and_leaves_it_open(cx: &mut TestAppContext) {
    for kind in ["modal", "side", "held", "question", "palette", "popover"] {
        for counts in [&[1][..], &[1, 2], &[1, 2, 3]] {
            let at = format!("{kind}, {counts:?}");
            let (page, cx) = opener(kind, cx);
            let far = point(px(FAR.0), px(FAR.1));
            let button = if kind == "popover" {
                point(px(20.), px(10.))
            } else {
                far
            };
            clicks(button, LEFT, counts, cx);
            assert_eq!(said(&page, cx), ["open"], "{at}");
            let (opener, own) = page.read_with(cx, |p, _| (p.field.clone(), p.focus.clone()));
            let now = focus_now(cx);
            assert!(now.is_some() && now != Some(opener) && now != Some(own), "{at}: focus");
            if kind == "popover" {
                assert_eq!(dialogs_open(cx), 1, "{at}");
            }
            // A click of its own beside the card, at once.
            clicks(far, LEFT, &[1], cx);
            let after: &[&str] = if kind == "held" { &["open"] } else { &["open", "close"] };
            assert_eq!(said(&page, cx), after, "{at}");
        }
    }
}

fn dialogs_open(cx: &mut VisualTestContext) -> usize {
    cx.simulate_accessibility_activation();
    dialogs(cx).len()
}

#[gpui_kit::test]
fn a_double_click_presses_no_button_of_the_layer_it_opens(cx: &mut TestAppContext) {
    let (page, cx) = opener("question", cx);
    clicks(point(px(FAR.0), px(FAR.1)), LEFT, &[1], cx);
    let places = ["question-act", "question-cancel"].map(|part| cx.debug_bounds(part).unwrap().center());
    press("escape", cx);
    for (place, answer) in places.into_iter().zip(["yes", "close"]) {
        page.update(cx, |p, _| p.said.clear());
        clicks(place, LEFT, &[1, 2, 3], cx);
        assert_eq!(said(&page, cx), ["open"], "{answer}");
        clicks(place, LEFT, &[1], cx);
        assert_eq!(said(&page, cx), ["open", answer]);
    }
}

#[gpui_kit::test]
fn a_double_click_in_an_open_layer_works_as_before(cx: &mut TestAppContext) {
    let (page, cx) = opener("modal", cx);
    clicks(point(px(FAR.0), px(FAR.1)), LEFT, &[1, 2], cx);
    let inner = cx.debug_bounds("inner").unwrap();
    let inner = point(inner.left() + px(12.), inner.center().y);
    clicks(inner, LEFT, &[1, 2], cx);
    assert_eq!(said(&page, cx), ["open", "inner", "inner"]);
}

#[gpui_kit::test]
fn a_double_click_beside_two_dialogs_closes_one(cx: &mut TestAppContext) {
    let draw: Draw = |state, page| {
        let does = |word: &'static str| {
            let page = page.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, word, cx)
        };
        let gone = |word: &str| state.said.iter().any(|s| s == word);
        let top = (!gone("top")).then(|| match state.picked.as_deref() {
            Some("question") => {
                kit::dialog("top", "Leave?", "Now.", "Leave", does("yes"), does("top")).into_any_element()
            }
            _ => Modal::new("top", "Top", does("top")).into_any_element(),
        });
        let under = (!gone("under")).then(|| Modal::new("under", "Under", does("under")));
        div().children(under).children(top).into_any_element()
    };
    for kind in ["modal", "question"] {
        let (page, cx) = shown(draw, cx);
        page.update(cx, |p, cx| {
            p.picked = Some(kind.to_owned());
            cx.notify();
        });
        cx.run_until_parked();
        let far = point(px(FAR.0), px(FAR.1));
        clicks(far, LEFT, &[1, 2], cx);
        assert_eq!(said(&page, cx), ["top"], "{kind}");
        clicks(far, LEFT, &[1], cx);
        assert_eq!(said(&page, cx), ["top", "under"], "{kind}");
    }
}

#[gpui_kit::test]
fn a_double_click_opens_or_closes_a_menu_once(cx: &mut TestAppContext) {
    let (page, cx) = shown(menu_buttons, cx);
    cx.simulate_accessibility_activation();
    for name in ["Newest", "Filter", "3 people", "More for Oslo"] {
        for counts in [&[1, 2][..], &[1, 2, 3]] {
            let at = cx.update(|window, cx| {
                window.render_frame(cx);
                window.find_by_label(name).bounds().center()
            });
            clicks(at, LEFT, counts, cx);
            assert_eq!(menus_open(cx), 1, "{name}: {counts:?}");
            clicks(at, LEFT, counts, cx);
            assert_eq!(menus_open(cx), 0, "{name}: {counts:?}");
        }
    }
    assert!(said(&page, cx).is_empty());
}

#[gpui_kit::test]
fn a_double_click_opens_or_closes_a_popover_once(cx: &mut TestAppContext) {
    let (page, cx) = opener("popover", cx);
    let at = point(px(20.), px(10.));
    clicks(at, LEFT, &[1, 2, 3], cx);
    clicks(at, LEFT, &[1, 2, 3], cx);
    assert_eq!(said(&page, cx), ["open", "close"]);
}

#[gpui_kit::test]
fn a_double_right_click_leaves_the_menu_of_a_row_open(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let row = kit::row("oslo", &dark()).child("Oslo");
            menu::on_right_click("oslo", row, Rc::new(trip_entries(page)))
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    let at = point(px(20.), px(10.));
    clicks(at, MouseButton::Right, &[1, 2], cx);
    assert_eq!(menus_open(cx), 1);
    clicks(point(px(700.), px(500.)), LEFT, &[1], cx);
    assert_eq!(menus_open(cx), 0);
    assert!(said(&page, cx).is_empty());
}

fn down(key: &'static str, is_held: bool, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held,
        prefer_character_input: false,
    });
    cx.run_until_parked();
}

// The key goes down and the system repeats it.
fn hold(key: &'static str, repeats: usize, cx: &mut VisualTestContext) {
    down(key, false, cx);
    for _ in 0..repeats {
        down(key, true, cx);
    }
}

fn let_go(key: &'static str, cx: &mut VisualTestContext) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    cx.run_until_parked();
}

// A command, a menu entry, a row and a button that each open a question, which deletes when `picked` is "deletes".
fn askers(state: &Page, page: &Entity<Page>, cx: &App) -> AnyElement {
    let does = |word: &'static str, open: bool| {
        let page = page.clone();
        move |cx: &mut App| {
            page.update(cx, |p, _| p.open = open);
            say(&page, word, cx);
        }
    };
    let ask = does("ask", true);
    let (by_menu, by_row, by_button) = (ask.clone(), ask.clone(), ask.clone());
    let palette = page.clone();
    let finds = state.picked.as_deref() == Some("palette");
    let commands = finds.then(|| {
        let shut = page.clone();
        CommandPalette::new("commands", move |_, cx| shut.update(cx, |p, _| p.picked = None)).command(Command::new(
            "Leave",
            "",
            move |_, cx| ask(cx),
        ))
    });
    let question = state.open.then(|| {
        let (yes, no) = (does("yes", false), does("no", false));
        let question = kit::dialog(
            "ask",
            "Leave?",
            "Now.",
            "Leave",
            move |_, _, cx| yes(cx),
            move |_, _, cx| no(cx),
        );
        if state.picked.as_deref() == Some("deletes") {
            question.deletes()
        } else {
            question
        }
    });
    let c = dark();
    let row = kit::row("oslo", &c).child("Oslo").on_click(move |_, _, cx| by_row(cx));
    let row = kit::stop(row, &c, cx);
    div()
        .child(Button::new("find", "Find").on_click(move |_, _, cx| {
            palette.update(cx, |p, cx| {
                p.picked = Some("palette".to_owned());
                cx.notify();
            });
        }))
        .child(menu::more(
            "more",
            vec![Entry::new("Leave", "", move |_, cx| by_menu(cx))],
        ))
        .child(Button::new("leave", "Leave").on_click(move |_, _, cx| by_button(cx)))
        .child(keys::over(div().id("rows").child(row), "Rows of towns", None))
        .children(commands)
        .children(question)
        .into_any_element()
}

#[gpui_kit::test]
fn a_held_enter_does_not_answer_the_question_it_opened(cx: &mut TestAppContext) {
    // The keys that lead to what opens the question. The last one is held.
    let ways: [(&str, &[&'static str]); 4] = [
        ("command", &["tab", "enter", "enter"]),
        ("entry", &["tab", "tab", "enter", "down", "enter"]),
        ("button", &["tab", "tab", "tab", "enter"]),
        ("row", &["tab", "tab", "tab", "tab", "enter"]),
    ];
    for (name, way) in ways {
        for (key, answer) in [("enter", "yes"), ("escape", "no")] {
            let (page, cx) = listed(askers, cx);
            let (last, before) = way.split_last().unwrap();
            for key in before {
                press(key, cx);
            }
            assert!(said(&page, cx).is_empty(), "{name}");
            hold(last, 5, cx);
            let_go(last, cx);
            // A row and a button open it as the key is let go, so that nothing repeats after it.
            assert_eq!(said(&page, cx), ["ask"], "{name}");
            for _ in 0..3 {
                down("enter", true, cx);
            }
            assert_eq!(said(&page, cx), ["ask"], "{name}");
            hold(key, 5, cx);
            let_go(key, cx);
            assert_eq!(said(&page, cx), ["ask", answer], "{name}");
        }
    }
}

#[gpui_kit::test]
fn a_question_that_deletes_answers_to_new_presses_on_its_buttons(cx: &mut TestAppContext) {
    for (keys, answers) in [
        (&["enter"][..], &[][..]),
        (&["escape"], &["no"]),
        (&["tab", "enter"], &["no"]),
        (&["tab", "space"], &["no"]),
        (&["tab", "tab", "enter"], &["yes"]),
        (&["tab", "tab", "space"], &["yes"]),
    ] {
        let (page, cx) = listed(askers, cx);
        for key in ["tab", "tab", "tab"] {
            press(key, cx);
        }
        page.update(cx, |p, cx| {
            (p.picked, p.open) = (Some("deletes".to_owned()), true);
            cx.notify();
        });
        cx.run_until_parked();
        for key in keys {
            // Held over from what opened it or moved the focus.
            down("enter", true, cx);
            hold(key, if *key == "tab" { 0 } else { 3 }, cx);
            let_go(key, cx);
        }
        // The button that has the focus again is not pressed by the rest of the key.
        assert_eq!(said(&page, cx), answers, "{keys:?}");
    }
}

#[gpui_kit::test]
fn a_held_enter_opens_a_row_once(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let row = |id: &'static str| {
                let c = dark();
                kit::stop(kit::row(id, &c).child(id).on_click(sayer(page, id)), &c, cx)
            };
            let item = |id: &'static str| SideItem::new(id, id).on_click(sayer(page, id));
            div()
                .child(keys::over(
                    div().id("rows").child(row("oslo")).child(row("bergen")),
                    "Towns",
                    None,
                ))
                .child(Sidebar::new("side", "Pages").group("", [item("home"), item("trips")]))
                .into_any_element()
        },
        cx,
    );
    for (key, opened) in [("enter", "bergen"), ("space", "bergen")] {
        page.update(cx, |p, _| p.said.clear());
        cx.update(|window, cx| page.read(cx).focus.clone().focus(window, cx));
        press("tab", cx);
        press("down", cx);
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(said(&page, cx), [opened], "{key}");
        press("tab", cx);
        press("down", cx);
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(said(&page, cx), [opened, "trips"], "{key}");
    }
}

#[gpui_kit::test]
fn a_held_escape_closes_only_the_upper_of_two_layers(cx: &mut TestAppContext) {
    let draw: Draw = |state, page| {
        let does = |word: &'static str| {
            let page = page.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, word, cx)
        };
        let shut = |word: &'static str| {
            let page = page.clone();
            move |_: &mut Window, cx: &mut App| say(&page, word, cx)
        };
        let gone = |word: &str| state.said.iter().any(|s| s == word);
        let Some((under, top)) = state.picked.as_deref().and_then(|kinds| kinds.split_once(' ')) else {
            return div().into_any_element();
        };
        let layer = |kind: &str, word: &'static str| match kind {
            "question" => kit::dialog(word, "Leave?", "Now.", "Leave", does("yes"), does(word)).into_any_element(),
            "palette" => CommandPalette::new(word, shut(word))
                .command(Command::new("New", "", |_, _| {}))
                .into_any_element(),
            _ => Modal::new(word, "Trip", does(word)).into_any_element(),
        };
        let top = (!gone("top")).then(|| layer(top, "top"));
        let under = (!gone("under")).then(|| layer(under, "under"));
        div().children(under).children(top).into_any_element()
    };
    for kinds in [
        "modal modal",
        "modal question",
        "modal palette",
        "question modal",
        "question question",
        "palette question",
        "palette modal",
    ] {
        let (page, cx) = shown(draw, cx);
        // The upper one opens later.
        page.update(cx, |p, cx| {
            (p.picked, p.said) = (Some(kinds.to_owned()), vec!["top".to_owned()]);
            cx.notify();
        });
        cx.run_until_parked();
        page.update(cx, |p, cx| {
            p.said.clear();
            cx.notify();
        });
        cx.run_until_parked();
        hold("escape", 5, cx);
        let_go("escape", cx);
        assert_eq!(said(&page, cx), ["top"], "{kinds}");
        hold("escape", 5, cx);
        assert_eq!(said(&page, cx), ["top", "under"], "{kinds}");
    }
}

// How many selects and comboboxes are open.
fn lists_open(cx: &mut VisualTestContext) -> usize {
    told("ComboBox", cx).iter().filter(|n| n["expanded"] == true).count()
}

#[gpui_kit::test]
fn a_held_escape_leaves_the_popover_around_a_select_open(cx: &mut TestAppContext) {
    struct Filters(Cities);
    impl Render for Filters {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let city = self.0.clone();
            div()
                .size_full()
                .child(popover("filters", Button::new("open", "Filters"), move |_, _| {
                    Field::select("City", &city)
                }))
        }
    }
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |window, cx| {
            let city = select_state(["Oslo", "Bergen"], None, window, cx);
            cx.new(|_| Filters(city))
        })
    });
    let (handle, _) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("enter", cx);
    press("tab", cx);
    press("enter", cx);
    assert_eq!((dialogs_open(cx), lists_open(cx)), (1, 1));
    hold("escape", 5, cx);
    assert_eq!((dialogs_open(cx), lists_open(cx)), (1, 0));
    // On the closed select, which leaves it to the popover.
    hold("escape", 5, cx);
    assert_eq!(dialogs_open(cx), 0);
}

#[gpui_kit::test]
fn a_held_enter_opens_a_menu_once_and_chooses_once(cx: &mut TestAppContext) {
    let (page, cx) = shown(menu_buttons, cx);
    cx.simulate_accessibility_activation();
    for (tabs, key) in [
        (2, "enter"),
        (3, "enter"),
        (4, "space"),
        (5, "enter"),
        (6, "enter"),
        (8, "enter"),
    ] {
        page.update(cx, |p, _| p.said.clear());
        cx.update(|window, cx| page.read(cx).focus.clone().focus(window, cx));
        for _ in 0..tabs {
            press("tab", cx);
        }
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(menus_open(cx), 1, "{tabs}");
        // The arrows go round: Rename, Delete, Rename.
        hold("down", 2, cx);
        let_go("down", cx);
        hold("enter", 5, cx);
        let_go("enter", cx);
        assert_eq!(said(&page, cx), ["Rename"], "{tabs}");
        assert_eq!(menus_open(cx), 0, "{tabs}");
    }
}

#[gpui_kit::test]
fn a_held_key_opens_a_popover_once(cx: &mut TestAppContext) {
    let (page, cx) = opener("popover", cx);
    press("tab", cx);
    for key in ["enter", "space"] {
        page.update(cx, |p, _| p.said.clear());
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(said(&page, cx), ["open"], "{key}");
        press("escape", cx);
        assert_eq!(said(&page, cx), ["open", "close"], "{key}");
    }
}

#[gpui_kit::test]
fn a_held_enter_runs_no_command_of_a_palette_it_opened(cx: &mut TestAppContext) {
    let (page, cx) = opener("palette", cx);
    page.update(cx, |p, cx| {
        p.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    for _ in 0..3 {
        down("enter", true, cx);
    }
    assert!(said(&page, cx).is_empty());
    press("enter", cx);
    assert_eq!(said(&page, cx), ["close", "yes"]);
}

#[gpui_kit::test]
fn the_rest_of_a_held_key_does_not_press_what_gets_the_focus(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| {
            let on = |word: &'static str| {
                let page = page.clone();
                move |_: &_, _: &mut _, cx: &mut App| say(&page, word, cx)
            };
            let set = page.clone();
            let c = dark();
            let row = kit::stop(kit::row("row", &c).child("Row").on_click(on("row")), &c, cx);
            let parts = [
                Button::new("button", "Button")
                    .on_click(on("button"))
                    .into_any_element(),
                Link::new("link", "Link").on_click(on("link")).into_any_element(),
                Checkbox::new("check", "Check", false)
                    .on_change(move |_, _, cx| say(&set, "check", cx))
                    .into_any_element(),
                kit::button("kit", "Kit", &c).on_click(on("kit")).into_any_element(),
                kit::primary("main", "Main", "", &c)
                    .on_click(on("main"))
                    .into_any_element(),
                keys::over(div().id("rows").child(row), "Rows", None).into_any_element(),
            ];
            div().children(parts).into_any_element()
        },
        cx,
    );
    let mut all = vec![];
    for word in ["button", "link", "check", "kit", "main", "row"] {
        press("tab", cx);
        for key in ["enter", "space"] {
            down(key, true, cx);
            down(key, true, cx);
            let_go(key, cx);
            assert_eq!(said(&page, cx), all, "{word}, {key}");
        }
        hold("enter", 3, cx);
        let_go("enter", cx);
        all.push(word.to_owned());
        assert_eq!(said(&page, cx), all);
    }
}

#[gpui_kit::test]
fn a_held_key_opens_a_select_and_a_combobox_once_and_chooses_once(cx: &mut TestAppContext) {
    let (page, cx) = journey(cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| window.focus_next(cx));
    for key in ["enter", "space"] {
        page.update(cx, |p, _| p.told.clear());
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(lists_open(cx), 1, "{key}");
        hold("down", 2, cx);
        hold(key, 5, cx);
        let_go(key, cx);
        assert_eq!(lists_open(cx), 0, "{key}");
        assert_eq!(page.read_with(cx, |p, _| p.told.len()), 1, "{key}");
    }
    press("tab", cx);
    press("tab", cx);
    page.update(cx, |p, _| p.told.clear());
    hold("enter", 4, cx);
    let_go("enter", cx);
    assert_eq!(lists_open(cx), 1);
    assert!(page.read_with(cx, |p, _| p.told.is_empty()));
    press("down", cx);
    // An even number of times would leave it as it was.
    hold("enter", 5, cx);
    let_go("enter", cx);
    assert_eq!(page.read_with(cx, |p, _| p.told.len()), 1);
    assert_eq!(lists_open(cx), 1);
}

#[gpui_kit::test]
fn a_held_enter_opens_the_calendar_and_chooses_no_day(cx: &mut TestAppContext) {
    let (page, cx) = trip(friday, cx);
    hold("enter", 5, cx);
    let_go("enter", cx);
    assert_eq!(day(cx), on("Friday 14 May 2027", true));
    hold("right", 2, cx);
    assert_eq!(day(cx), on("Monday 17 May 2027", false));
    hold("enter", 5, cx);
    let_go("enter", cx);
    assert_eq!(day(cx), None);
    let monday = Date::Single(Some(date(2027, 5, 17)));
    assert_eq!(page.read_with(cx, |p, _| p.changes.borrow().clone()), [monday]);
}

#[gpui_kit::test]
fn a_held_space_picks_a_row_once(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let (photos, cx) = cx.add_window_view(|_, cx| Photos {
        focus: cx.focus_handle().tab_index(0).tab_stop(true),
        picked: Selection::default(),
    });
    cx.run_until_parked();
    let picked = |cx: &VisualTestContext| photos.read_with(cx, |p, _| p.picked.iter().collect::<Vec<_>>());
    cx.update(|window, cx| window.focus_next(cx));
    for repeats in [1, 2] {
        hold("space", repeats, cx);
        assert_eq!(picked(cx), [0]);
        press("escape", cx);
        assert!(picked(cx).is_empty());
    }
    press("space", cx);
    // The rest of an Escape that closed a dialog.
    down("escape", true, cx);
    assert_eq!(picked(cx), [0]);
    hold("shift-down", 2, cx);
    assert_eq!(picked(cx), [0, 1, 2, 3]);
}

#[gpui_kit::test]
fn a_held_delete_closes_one_document(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |_, page| {
            let (pick, close) = (page.clone(), page.clone());
            DocTabs::new("docs", "Documents", ["One", "Two", "Three"].map(DocTab::new), 1)
                .on_pick(move |to, _, cx| say(&pick, format!("pick {to}"), cx))
                .on_close(move |at, _, cx| say(&close, format!("close {at}"), cx))
                .into_any_element()
        },
        cx,
    );
    press("tab", cx);
    hold("delete", 4, cx);
    assert_eq!(said(&page, cx), ["close 1"]);
    hold("right", 1, cx);
    assert_eq!(said(&page, cx), ["close 1", "pick 2", "pick 2"]);
}

#[gpui_kit::test]
fn a_held_arrow_goes_on_through_rows(cx: &mut TestAppContext) {
    let (page, cx) = listed(
        |_, page, cx| numbered("Trip", 0..6, &[], page, cx).into_any_element(),
        cx,
    );
    press("tab", cx);
    hold("down", 3, cx);
    press("enter", cx);
    assert_eq!(said(&page, cx), ["Trip 4"]);
}

#[gpui_kit::test]
fn a_held_arrow_goes_on_along_a_slider(cx: &mut TestAppContext) {
    let (sliders, cx) = sliders(cx);
    press("tab", cx);
    press("tab", cx);
    hold("right", 3, cx);
    assert_eq!(range(&sliders, cx), (40., 60.));
}

#[gpui_kit::test]
fn an_escape_that_a_closed_field_does_not_need_goes_to_the_app(cx: &mut TestAppContext) {
    actions!(test, [GoBack]);
    let (_, cx) = journey(cx);
    let back = Rc::new(RefCell::new(0));
    let told = back.clone();
    cx.update(|_, cx| {
        cx.bind_keys([KeyBinding::new("escape", GoBack, Some("Root"))]);
        cx.on_action(move |_: &GoBack, _| *told.borrow_mut() += 1);
    });
    for n in 1..=3 {
        press("tab", cx);
        press("enter", cx);
        // Closes the list, and only the next one is for the app.
        press("escape", cx);
        assert_eq!(*back.borrow(), n - 1);
        press("escape", cx);
        assert_eq!(*back.borrow(), n);
    }
}

fn staked(state: &Page, page: &Entity<Page>) -> AnyElement {
    let does = |word: &'static str| {
        let page = page.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| say(&page, word, cx)
    };
    let kind = state.picked.as_deref().unwrap_or_default();
    let act = if kind == "blocked" { "" } else { "Delete" };
    let ask = kit::dialog("question", "Delete 2 files?", "Now.", act, does("yes"), does("no"));
    match kind {
        "for good" => ask.for_good().files(["a.pdf", "b.png"]),
        "careful" => ask.careful(),
        "blocked" => ask.off("Waiting"),
        _ => ask,
    }
    .into_any_element()
}

#[gpui_kit::test]
fn enter_answers_a_dialog_by_how_much_is_at_stake(cx: &mut TestAppContext) {
    // Enter as it opens, then on the last button.
    let kinds = [
        ("plain", &["yes"][..], &["yes"][..]),
        ("careful", &[], &["yes"]),
        ("for good", &["no"], &["yes"]),
        ("blocked", &[], &["no"]),
    ];
    for (kind, first, last) in kinds {
        for (keys, answer) in [(&["enter"][..], first), (&["tab", "tab", "enter"], last)] {
            let (page, cx) = shown(staked, cx);
            page.update(cx, |p, cx| {
                p.picked = Some(kind.to_owned());
                cx.notify();
            });
            cx.run_until_parked();
            for key in keys {
                press(key, cx);
            }
            assert_eq!(said(&page, cx), answer, "{kind}: {keys:?}");
        }
    }
}

fn machines(state: &Page, page: &Entity<Page>) -> Vec<Entry> {
    ["Laptop", "Phone"]
        .map(|name| {
            let to = page.clone();
            Entry::new(name, "vm", move |_, cx| {
                to.update(cx, |p, cx| {
                    p.picked = Some(name.to_owned());
                    cx.notify();
                });
            })
            .on(state.picked.as_deref() == Some(name))
        })
        .into()
}

#[gpui_kit::test]
fn a_choice_shows_the_entry_that_is_on(cx: &mut TestAppContext) {
    let (_, cx) = shown(
        |state, page| {
            menu::choose("place", machines(state, page))
                .none("Anywhere")
                .into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    press("tab", cx);
    assert_eq!(focused_name(cx), "Anywhere");
    for key in ["enter", "down", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(focused_name(cx), "Phone");
}

#[gpui_kit::test]
fn a_status_item_opens_its_menu_which_follows_its_entries(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let opened = page.clone();
            let item = status_item("place", "Synced with", "vm", &dark())
                .icon_only()
                .menu(machines(state, page))
                .on_open(move |_, cx| say(&opened, "opened", cx));
            status_bar(&dark()).child(item).into_any_element()
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    press("tab", cx);
    assert_eq!(focused_name(cx), "Synced with");
    press("enter", cx);
    assert_eq!(menus_open(cx), 1);
    assert_eq!(said(&page, cx), ["opened"]);
    let ticked = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            window.render_frame(cx);
            ["Laptop", "Phone"].map(|name| {
                let named = window.find_all_by_label(name);
                named.iter().any(|e| e.checked() == Some(true))
            })
        })
    };
    assert_eq!(ticked(cx), [false, false]);
    page.update(cx, |p, cx| {
        p.picked = Some("Phone".to_owned());
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(menus_open(cx), 1);
    assert_eq!(ticked(cx), [false, true]);
}

struct Asks {
    question: usize,
    rest: Rest,
    yes: usize,
}

impl Render for Asks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rests = self.rest.of(&format!("question-{}", self.question), cx);
        let yes = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.yes += 1;
            this.question += 1;
            cx.notify();
        });
        div().child(Button::new("yes", "Yes").disabled(rests).on_click(yes))
    }
}

#[gpui_kit::test]
fn a_question_rests_after_it_took_the_place_of_another(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
    });
    let window = cx.update(|cx| {
        gpui_kit::open_window(Default::default(), cx, |_, cx| {
            cx.new(|_| Asks {
                question: 0,
                rest: Rest::default(),
                yes: 0,
            })
        })
    });
    let (handle, page) = cx.foreground_executor().block_test(window).unwrap();
    let cx = VisualTestContext::from_window(handle, cx).into_mut();
    cx.run_until_parked();
    let yes = |cx: &mut VisualTestContext| {
        click_at(10., cx);
        page.read_with(cx, |p, _| p.yes)
    };
    assert_eq!(yes(cx), 0);
    for answered in 1..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        cx.run_until_parked();
        assert_eq!(yes(cx), answered);
        assert_eq!(yes(cx), answered);
    }
}

fn trip_filters(state: &Page, page: &Entity<Page>) -> AnyElement {
    let turn = |word: &'static str| {
        let page = page.clone();
        Entry::new(word, "", move |_, cx| say(&page, word, cx)).on(state.said.iter().any(|s| s == word))
    };
    let filters = vec![
        turn("Mine"),
        Entry::within("State", vec![turn("Waiting"), turn("Booked")]).icon("mark-half"),
        Entry::within("Place", vec![turn("Lofoten")]).icon("hexagon"),
    ];
    let told = page.clone();
    SearchMenu::new("filters", Button::new("open", "Filter"), filters)
        .nested()
        .open(state.open)
        .on_open_change(move |open, _, cx| {
            let open = *open;
            told.update(cx, |page, cx| {
                page.open = open;
                cx.notify();
            });
        })
        .into_any_element()
}

#[gpui_kit::test]
fn the_keys_go_into_the_menu_at_the_side_and_back(cx: &mut TestAppContext) {
    let (page, cx) = shown(trip_filters, cx);
    let open = |cx: &VisualTestContext| page.read_with(cx, |p, _| p.open);
    cx.simulate_accessibility_activation();
    press("tab", cx);
    press("enter", cx);
    assert!(open(cx));
    assert_eq!(focused_name(cx), "Search");
    for key in ["down", "right"] {
        press(key, cx);
    }
    assert_eq!(focused_name(cx), "State");
    for key in ["enter", "down", "enter"] {
        press(key, cx);
    }
    assert_eq!(said(&page, cx), ["Waiting", "Booked"]);
    assert!(open(cx), "a check box keeps it open");
    // In a word, ← is for the field. Escape empties it first.
    cx.simulate_input("wa");
    press("left", cx);
    assert_eq!(focused_name(cx), "State");
    press("escape", cx);
    press("left", cx);
    assert_eq!(focused_name(cx), "Search");
    press("down", cx);
    press("enter", cx);
    assert_eq!(focused_name(cx), "Place");
    press("escape", cx);
    assert_eq!(focused_name(cx), "Search");
    // An entry without others does what it does and closes the menu.
    cx.simulate_input("mi");
    press("enter", cx);
    assert_eq!(said(&page, cx), ["Waiting", "Booked", "Mine"]);
    assert!(!open(cx));
    assert_eq!(focused_name(cx), "Filter");
    press("enter", cx);
    press("escape", cx);
    assert!(!open(cx));
}

#[gpui_kit::test]
fn the_pointer_picks_in_the_menu_at_the_side(cx: &mut TestAppContext) {
    let (page, cx) = shown(trip_filters, cx);
    let middle = |name: &'static str, cx: &mut VisualTestContext| bounds_of(name, cx).center();
    let at = middle("Filter", cx);
    cx.simulate_click(at, Default::default());
    let (state, place) = (middle("State", cx), middle("Place", cx));
    move_to(state, cx);
    let waiting = middle("Waiting", cx);
    // Over another entry on the way there.
    move_to(place, cx);
    move_to(waiting, cx);
    pass(1, cx);
    cx.simulate_click(waiting, Default::default());
    cx.run_until_parked();
    assert_eq!(said(&page, cx), ["Waiting"]);
    assert!(page.read_with(cx, |p, _| p.open));
    move_to(place, cx);
    pass(1, cx);
    let lofoten = middle("Lofoten", cx);
    cx.simulate_click(lofoten, Default::default());
    cx.run_until_parked();
    assert_eq!(said(&page, cx), ["Waiting", "Lofoten"]);
}

#[gpui_kit::test]
fn backspace_in_an_empty_palette_takes_away_what_it_acts_on(cx: &mut TestAppContext) {
    let (page, cx) = shown(
        |state, page| {
            let (told, ran) = (page.clone(), page.clone());
            let palette = CommandPalette::new("actions", |_, _| ())
                .command(Command::new("Move", "", |_, _| ()))
                .command(Command::new("Delete", "", move |_, cx| say(&ran, "delete", cx)));
            if state.said.is_empty() {
                palette
                    .about("2 trips", move |_, cx| say(&told, "none", cx))
                    .into_any_element()
            } else {
                palette.into_any_element()
            }
        },
        cx,
    );
    cx.simulate_accessibility_activation();
    cx.simulate_input("d");
    // Held until the field is empty and longer.
    cx.simulate_keystrokes("backspace backspace");
    assert!(said(&page, cx).is_empty());
    press("backspace", cx);
    assert!(said(&page, cx).is_empty());
    press("backspace", cx);
    assert_eq!(said(&page, cx), ["none"]);
    // The field keeps the keys.
    cx.simulate_input("del");
    press("enter", cx);
    assert_eq!(said(&page, cx), ["none", "delete"]);
}
