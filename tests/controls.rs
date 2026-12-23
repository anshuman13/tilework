// What a press and a key do in the controls, and where the focus goes.
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::input::OtpState;
use gpui_kit::component::select::SearchableVec;
use gpui_kit::prelude::*;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke,
    MouseButton, Render, SharedString, TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use tilework_gpui::kit::Tip;
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::table::{self, Column, Row, Sort};
use tilework_gpui::{
    Banner, Button, Checkbox, Choice, Choices, Divider, DocTab, DocTabs, Field, FilePicker, IconButton, Modal, Moment,
    Pagination, Selection, SideItem, Sidebar, Timeline, Toast, Toasts, Tone, dark, facts, keys, kit, select_state,
    split, stat, status_bar, status_item, tokens, toolbar,
};

type Draw = fn(&Page, &Entity<Page>) -> AnyElement;

struct Page {
    focus: FocusHandle,
    field: FocusHandle,
    said: Vec<String>,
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
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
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
    let (toasts, cx) = toasts(cx);
    toasts.update(cx, |t, cx| t.push(Toast::new("Copied"), cx));
    cx.run_until_parked();
    let size = cx.update(|window, _| window.viewport_size());
    let on_it = point(size.width / 2., size.height - px(32.));
    cx.simulate_mouse_move(on_it, None, Default::default());
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    let held = toasts.read_with(cx, |t, _| format!("{t:?}"));
    assert!(held.contains("Copied"), "the pointer is not on the toast: {held}");
    toasts.update(cx, |t, cx| t.clear(cx));
    cx.run_until_parked();
    cx.simulate_mouse_move(point(px(1.), px(1.)), None, Default::default());
    toasts.update(cx, |t, cx| t.push(Toast::new("Saved"), cx));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(6));
    cx.run_until_parked();
    let left = toasts.read_with(cx, |t, _| format!("{t:?}"));
    assert!(!left.contains("Saved"), "{left}");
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
    // Past the disabled one, to Search, Book and Plain.
    for (key, tips) in [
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
fn tab_goes_from_row_to_row_after_the_other_controls(cx: &mut TestAppContext) {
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
        ("tab", "Bergen"),
        ("down", "Tromsø"),
        ("shift-tab", "Bergen"),
        ("up", "Oslo"),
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
                if photos.picked.press(&e.keystroke, 4) {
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
        ("up", "Bergen"),
        ("tab", "all"),
        // "Show all" is one stop, though it is a row and a button.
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
    let keys = if cfg!(target_os = "macos") { "⌘E" } else { "Ctrl+E" };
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
