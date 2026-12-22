use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::kit::Tip;
use tilework_gpui::*;

use super::{Cx, case, choose, click, flip, line, press, spot, stack};
use crate::Gallery;

pub fn button(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    stack()
        .child(
            line()
                .child(Button::new("save", "Save").primary().on_click(press("Save", cx)))
                .child(Button::new("cancel", "Cancel").on_click(press("Cancel", cx)))
                .child(Button::new("delete", "Delete").danger().on_click(press("Delete", cx)))
                .child(
                    Button::new("edit", "Edit")
                        .quiet()
                        .icon("edit")
                        .on_click(press("Edit", cx)),
                )
                .child(Button::new("new", "New").icon("add").on_click(press("New", cx))),
        )
        .child(case(
            "Cannot be used",
            line()
                .child(Button::new("save-off", "Save").primary().disabled(true))
                .child(Button::new("cancel-off", "Cancel").disabled(true))
                .child(Button::new("delete-off", "Delete").danger().disabled(true))
                .child(Button::new("edit-off", "Edit").quiet().icon("edit").disabled(true)),
            cx,
        ))
        .child(case(
            "Working",
            line()
                .child(Button::new("save-busy", "Saving").primary().loading(true))
                .child(Button::new("load-busy", "Loading").loading(true)),
            cx,
        ))
        .into_any_element()
}

pub fn icon_button(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    line()
        .child(spot(
            "pin",
            IconButton::new("pin", "Pin", "pinned").on_click(press("Pin", cx)),
        ))
        .child(
            IconButton::new("pinned", "Pinned", "pinned")
                .on(g.on)
                .on_click(flip(cx)),
        )
        .child(IconButton::new("pin-off", "Pin", "pinned").disabled(true))
        .into_any_element()
}

pub fn link(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    line()
        .child(Link::new("read", "Read more").on_click(press("Read more", cx)))
        .child(Link::new("site", "The site").url("https://example.com"))
        .child(Link::new("link-off", "Not now").disabled(true))
        .into_any_element()
}

pub fn actions(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = vec![
        kit::still_row("run-row")
            .child(kit::lines("Morning summary", None, &c))
            .child(kit::button("run", "Run now", &c).on_click(press("Run now", cx)))
            .into_any_element(),
        spot(
            "hover-row",
            kit::still_row("hover-row")
                .child(kit::lines("Shows its button under the pointer", None, &c))
                .child(kit::hover_button("trash", "Delete", "trash", &c).on_click(press("Delete", cx))),
        )
        .into_any_element(),
    ];
    stack()
        .child(
            line()
                .child(kit::primary("add", "Add task", "add", &c).on_click(press("Add task", cx)))
                .child(kit::primary_off("add-off", "Add task", "add", &c))
                .child(kit::action("refresh", "Refresh", "refresh", &c).on_click(press("Refresh", cx)))
                .child(kit::icon_button("search", "Search", "search", &c).tip("Search"))
                .child(kit::icon_button_off("search-off", "Search", "search", &c)),
        )
        .child(kit::list(rows, kit::ROW_PAD, &c))
        .into_any_element()
}

fn turn(cx: &Cx) -> impl Fn(&bool, &mut Window, &mut App) + 'static + use<> {
    let flip = flip(cx);
    move |_, window, cx| flip(&ClickEvent::default(), window, cx)
}

pub fn checkbox(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    stack()
        .child(
            Checkbox::new("copy", "Send a copy", g.on)
                .help("To your own address")
                .on_change(turn(cx)),
        )
        .child(
            line()
                .child(Checkbox::new("some", "Some", None))
                .child(Checkbox::new("none", "None", false))
                .child(Checkbox::new("wrong", "Wrong", false).invalid(true)),
        )
        .child(
            line()
                .child(Checkbox::new("fixed", "Fixed", true).disabled(true))
                .child(Checkbox::new("fixed-none", "Fixed off", false).disabled(true)),
        )
        .child(case(
            "Of a task",
            line().child(kit::check(true, &c)).child(kit::check(false, &c)),
            cx,
        ))
        .into_any_element()
}

pub fn switch(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    stack()
        .child(
            Switch::new("sync", "Sync", g.on)
                .help("Works at once")
                .on_change(turn(cx)),
        )
        .child(Switch::new("beta", "Off", false))
        .child(Switch::new("sync-off", "Fixed", true).disabled(true))
        .child(case(
            "Without its text",
            line()
                .child(kit::toggle("toggle", "Sync", g.on, &c).on_click(flip(cx)))
                .child(kit::toggle("toggle-off", "Sync", !g.on, &c).on_click(flip(cx))),
            cx,
        ))
        .into_any_element()
}

pub fn choices(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let pick = choose(cx);
    let sizes = [
        Choice::new("Small").help("Fits two"),
        Choice::new("Large"),
        Choice::new("Huge"),
        Choice::new("Sold out").disabled(true),
    ];
    let parts = [
        Choice::new("All").count(12),
        Choice::new("Open").count(3),
        Choice::new("Done"),
        Choice::new("Off").disabled(true),
    ];
    let items = ["Day", "Week", "Month"].iter().enumerate().map(|(i, label)| {
        kit::seg_item(("seg", i), *label, i == g.chosen, &c).on_click(click(cx, move |g| g.chosen = i))
    });
    let segmented = kit::segmented(items.collect::<Vec<_>>(), &c);
    stack()
        .gap(tokens::SPACE_24)
        .child(Choices::radio("size", "Size", sizes, g.chosen).on_pick(pick.clone()))
        .child(Choices::tabs("parts", "Parts", parts, g.chosen).on_pick(pick.clone()))
        .child(
            line()
                .child(Choices::segments("range", "Range", ["Day", "Week", "Month"], g.chosen).on_pick(pick))
                .child(Choices::segments("range-off", "Range", ["Day", "Week"], 0).disabled(true)),
        )
        .child(case("From its parts", line().child(segmented), cx))
        .child(case(
            "Several at once",
            line()
                .child(kit::chip("mine", "Mine", g.on, &c).on_click(flip(cx)))
                .child(kit::chip("all", "Everyone", !g.on, &c).on_click(flip(cx))),
            cx,
        ))
        .into_any_element()
}

pub fn text(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let i = &g.inputs;
    let glass = kit::icon("search", tokens::ICON, c.fg_muted);
    stack()
        .gap(tokens::SPACE_16)
        .child(Field::text("Name", &i.name).required().help("Shown in the list"))
        .child(Field::text("Email", &i.email).error(Some("This is not an address")))
        .child(Field::text("Kind", &i.fixed).disabled(true))
        .child(Field::text("Find", &i.find).label_hidden().prefix(glass))
        .child(Field::number("Nights", &i.nights).suffix("nights"))
        .child(Field::area("Notes", &i.notes))
        .child(Field::code("Code", &i.code))
        .child(case("Search of a page", kit::search(&i.find, &c), cx))
        .child(case(
            "Around your own control",
            kit::field(&c).child(div().text_color(c.fg_muted).child("Anything")),
            cx,
        ))
        .into_any_element()
}

pub fn pick(g: &mut Gallery, _: &mut Window, _: &mut Cx) -> AnyElement {
    let i = &g.inputs;
    stack()
        .gap(tokens::SPACE_16)
        .child(spot("city-box", Field::select("City", &i.city)))
        .child(Field::select("City", &i.no_city).error(Some("Choose a city")))
        .child(spot("cities-box", Field::combobox("Cities", &i.cities)))
        .child(spot("from-box", Field::date("From", &i.from)))
        .child(Field::slider("Volume", &i.volume))
        .child(
            Field::select("City", &i.city)
                .disabled(true)
                .help("Fixed for this trip"),
        )
        .into_any_element()
}

pub fn badges(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    stack()
        .child(
            line()
                .child(Badge::count(3))
                .child(Badge::count(120).tone(Tone::Err))
                .child(Badge::dot("New"))
                .child(Badge::dot("Ready").tone(Tone::Ok)),
        )
        .child(
            line()
                .child(Tag::new("travel", "Travel").on_remove(press("Remove Travel", cx)))
                .child(Tag::new("done", "Done").tone(Tone::Ok))
                .child(Tag::new("late", "Late").tone(Tone::Warn))
                .child(Tag::new("tag-off", "Fixed").disabled(true).on_remove(|_, _, _| {})),
        )
        .child(
            line()
                .child(kit::pill("Daily", c.accent))
                .child(kit::pill("Done", c.ok))
                .child(kit::pill("Due today", c.warn))
                .child(kit::pill("Failed", c.err)),
        )
        .into_any_element()
}

pub fn avatar(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let people = ["Kim Berg", "Alex Moe", "Robin Dahl", "Sam Lie", "Noa Vik"].map(Avatar::new);
    line()
        .child(Avatar::new("Kim Berg"))
        .child(Avatar::new("Alex").small())
        .child(Avatar::new("Robin Dahl").picture(g.face.clone()))
        .child(avatars(people, 3, &c))
        .into_any_element()
}

pub fn progress(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    stack()
        .gap(tokens::SPACE_16)
        .child(Progress::new("copy", "Copy").done(0.4))
        .child(Progress::new("copy-failed", "Copy").done(0.7).tone(Tone::Err))
        .child(Progress::new("copy-unknown", "Copy"))
        .child(
            line()
                .child(Spinner::new())
                .child(Spinner::new().size(tokens::SPACE_24).color(c.accent)),
        )
        .child(
            line()
                .child(Skeleton::avatar())
                .child(div().flex_1().child(Skeleton::line(relative(0.5)))),
        )
        .child(Skeleton::block(relative(1.), px(64.)))
        .into_any_element()
}

pub fn small(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let long =
        "A value that goes over more than one line when it does not fit beside its name, as the way to a folder does";
    stack()
        .gap(tokens::SPACE_16)
        .child(Divider::new())
        .child(Divider::new().label("or"))
        .child(
            line()
                .h(tokens::H_CONTROL)
                .child("Oslo")
                .child(Divider::new().upright())
                .child("Bergen"),
        )
        .child(line().child(kbd("secondary-shift-k", &c)).child(kbd("g i", &c)))
        .child(facts([("Size", "2.1 MB"), ("Where", long)], &c))
        .into_any_element()
}
