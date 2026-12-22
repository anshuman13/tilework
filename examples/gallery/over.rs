use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::kit::Tip;
use tilework_gpui::menu::Entry;
use tilework_gpui::*;

use super::{Cx, case, change, choose, click, line, press, spot, stack};
use crate::Gallery;

pub fn banner(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    stack()
        .child(
            Banner::new("warn", Tone::Warn, "The trip has no hotel")
                .text("Add one before Friday.")
                .button(Button::new("add-hotel", "Add").on_click(press("Add", cx)))
                .on_close(|_, _| {}),
        )
        .child(Banner::new("err", Tone::Err, "Could not sync"))
        .child(Banner::new("info", Tone::Info, "A new version is here"))
        .child(Banner::new("ok", Tone::Ok, "Saved"))
        .into_any_element()
}

pub fn toasts(g: &mut Gallery, _: &mut Window, _: &mut Cx) -> AnyElement {
    let toasts = &g.toasts;
    let show = |make: fn() -> Vec<Toast>| {
        let toasts = toasts.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            toasts.update(cx, |t, cx| make().into_iter().for_each(|one| t.push(one, cx)));
        }
    };
    let one = || vec![Toast::new("Link copied").tone(Tone::Ok)];
    let all = || {
        vec![
            Toast::new("Link copied").tone(Tone::Ok),
            Toast::new("Trip deleted").action("Undo", |_, _| {}),
            Toast::new("Could not save the trip: Not connected")
                .tone(Tone::Err)
                .stays(),
        ]
    };
    line()
        .child(Button::new("toast-one", "Copy the link").on_click(show(one)))
        .child(spot(
            "toast-all",
            Button::new("toast-all", "Show three").on_click(show(all)),
        ))
        .into_any_element()
}

pub fn breadcrumbs(_: &mut Gallery, _: &mut Window, _: &mut Cx) -> AnyElement {
    let long = "Oslo in the winter with everyone we know and their children";
    stack()
        .child(Breadcrumbs::new("short").step("Trips", |_, _| {}).here("Oslo"))
        .child(
            Breadcrumbs::new("long")
                .step("Trips", |_, _| {})
                .step(long, |_, _| {})
                .step(long, |_, _| {})
                .here("Hotel"),
        )
        .into_any_element()
}

pub fn pagination(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    stack()
        .gap(tokens::SPACE_16)
        .child(Pagination::new("many", g.chosen, 20).on_pick(choose(cx)))
        .child(Pagination::new("middle", 9, 20))
        .child(Pagination::new("few", 2, 3))
        .child(Pagination::new("pages-off", 0, 3).disabled(true))
        .child(nav::load_more("load", "Load more", false, press("Load more", cx)))
        .child(nav::load_more("load-busy", "Load more", true, |_, _, _| {}))
        .into_any_element()
}

pub fn accordion(_: &mut Gallery, _: &mut Window, _: &mut Cx) -> AnyElement {
    Accordion::new("accordion")
        .open_part("What it costs", "Nothing for the first month.")
        .part("When it starts", "On the day you choose.")
        .disabled_part("Later")
        .into_any_element()
}

pub fn tree(g: &mut Gallery, _: &mut Window, _: &mut Cx) -> AnyElement {
    let icon = |item: &gpui_kit::component::tree::TreeItem, open: bool| match (item.is_folder(), open) {
        (true, true) => "folder-opened",
        (true, false) => "folder",
        _ => "file",
    };
    div()
        .h(px(160.))
        .w(px(300.))
        .child(nav::tree(&g.tree, icon))
        .into_any_element()
}

// A button that opens the dialog `name`.
fn ask(id: &'static str, label: &'static str, name: &'static str, cx: &Cx) -> Button {
    Button::new(id, label).on_click(click(cx, move |g| g.asked = Some(name)))
}

fn done(cx: &Cx) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<> {
    click(cx, |g| g.asked = None)
}

fn close(cx: &Cx) -> impl Fn(&mut Window, &mut App) + 'static + use<> {
    let close = change(cx, |g| g.asked = None);
    move |_, cx| close(cx)
}

pub fn modal(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let buttons = line()
        .child(spot("ask-modal", ask("ask-modal", "New trip", "modal", cx)))
        .child(spot("ask-side", ask("ask-side", "Filters", "side", cx)));
    let modal = match g.asked {
        Some("modal") => Some(
            Modal::new("modal", "New trip", close(cx))
                .text("You can change all of it later.")
                .child(Field::text("Name", &g.inputs.name))
                .child(Field::select("City", &g.inputs.city))
                .button(Button::new("no", "Cancel").on_click(done(cx)))
                .button(Button::new("yes", "Make it").primary().on_click(done(cx))),
        ),
        Some("side") => Some(
            Modal::new("side", "Filters", close(cx))
                .side()
                .child(Switch::new("only-mine", "Only mine", true))
                .child(Field::select("City", &g.inputs.city))
                .button(Button::new("apply", "Apply").primary().on_click(done(cx))),
        ),
        _ => None,
    };
    div().child(buttons).children(modal).into_any_element()
}

pub fn question(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let buttons = line()
        .child(spot("ask-move", ask("ask-move", "Move", "move", cx)))
        .child(spot("ask-delete", ask("ask-delete", "Delete", "delete", cx).danger()));
    let dialog = match g.asked {
        Some("move") => Some(kit::dialog(
            "move",
            "Move the trip to Bergen?",
            "Its days stay as they are.",
            "Move",
            done(cx),
            done(cx),
        )),
        Some("delete") => {
            let text = "Its 12 days and 3 bookings go with it.";
            Some(kit::dialog("delete", "Delete the trip?", text, "Delete", done(cx), done(cx)).deletes())
        }
        _ => None,
    };
    div().child(buttons).children(dialog).into_any_element()
}

fn entries() -> Vec<Entry> {
    vec![
        Entry::new("Rename", "edit", |_, _| {}),
        Entry::new("Copy the link", "copy", |_, _| {}),
        Entry::new("Delete", "trash", |_, _| {}).danger(),
    ]
}

pub fn menus(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let cities = ["Oslo", "Bergen"].map(|city| Entry::new(city, "", |_, _| {})).to_vec();
    let mine = change(cx, |g| g.on = !g.on);
    let filters = vec![
        Entry::toggle("Only mine", g.on, move |_, cx| mine(cx)),
        Entry::toggle("With a hotel", false, |_, _| {}),
    ];
    let people = ["Kim", "Alex", "Robin"]
        .map(|name| Entry::new(name, "", |_, _| {}))
        .to_vec();
    let entries_of = Rc::new(entries());
    let row = kit::row("oslo-row", &c)
        .child(kit::lines("Oslo", Some("Its menu shows under the pointer".into()), &c))
        .child(menu::button("oslo", entries_of.clone()));
    let on = kit::row("bergen-row", &c)
        .bg(c.list_selected)
        .child(kit::lines("Bergen", Some("The row the keys act on".into()), &c))
        .child(menu::button_on("bergen", true, entries_of.clone()));
    let rows = vec![
        spot(
            "oslo",
            menu::on_right_click("row", kit::round_ends(row, true, false), entries_of.clone()),
        )
        .into_any_element(),
        menu::on_right_click("row-on", kit::round_ends(on, false, true), entries_of),
    ];
    let own = {
        use gpui_kit::component::button::Button as Plain;
        use gpui_kit::component::menu::DropdownMenu;
        Plain::new("menu-keys").label("With keys").dropdown_menu(|m, _, _| {
            m.item(kit::menu_item("Open", "↩", false))
                .item(kit::menu_item("Delete", "⌫", true))
        })
    };
    stack()
        .gap(tokens::SPACE_24)
        .child(
            line()
                .child(spot("menu-more", menu::more("menu-more", entries())))
                .child(spot("menu-filter", menu::filter("menu-filter", filters)))
                .child(menu::select("menu-city", "Oslo", Rc::new(cities)))
                .child(menu::count(
                    "menu-people",
                    "3 people".into(),
                    "Who comes along".into(),
                    people,
                    c.fg_muted,
                ))
                .child(spot("menu-keys", own)),
        )
        .child(case(
            "Of a row, also at a right click",
            kit::list(rows, kit::ROW_PAD, &c),
            cx,
        ))
        .into_any_element()
}

pub fn popovers(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let more = |_: &mut Window, _: &mut App| {
        div()
            .max_w(px(220.))
            .child("Prices are for two people and three nights.")
    };
    let who = move |_: &mut Window, _: &mut App| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(Avatar::new("Kim Berg"))
            .child(kit::lines("Kim Berg", Some("Comes along to Oslo".into()), &c))
    };
    line()
        .child(spot(
            "popover",
            popover("popover", Button::new("prices", "Prices"), more),
        ))
        .child(spot("hover-card", hover_card("who", kit::pill("Kim", c.accent), who)))
        .child(spot("tip", kit::button("tip", "Rest here", &c).tip("A few words more")))
        .into_any_element()
}
