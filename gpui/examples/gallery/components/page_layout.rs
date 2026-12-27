use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("example", example),
    Sample::still("board", board),
    Sample::still("detail", detail),
    Sample::still("settings", settings),
];

fn frame(h: f32, cx: &App) -> Div {
    let c = Theme::of(cx).c;
    div()
        .h(px(h))
        .border_1()
        .border_color(c.border)
        .rounded(tokens::R_CONTROL)
        .overflow_hidden()
}

fn example(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: example
    let row = |name: &'static str, trip: &'static str, day: &'static str| {
        kit::row(name, &c)
            .min_h(tokens::H_LIST)
            .rounded(tokens::R_CONTROL)
            .child(kit::lines(name, None, &c))
            .child(Prop::new(SharedString::from(format!("{name} trip")), trip).icon("hexagon"))
            .child(kit::end(day, c.fg_muted))
            .on_click(move |_, _, _| println!("{name}"))
    };
    let trip = Filter::new("trip", "Trip")
        .values("Lofoten, Oslo", vec![Entry::new("Lofoten", "", |_, _| ()).on(true)])
        .on_remove(|_, _, _| println!("all trips"));
    let page = PageLayout::list("tasks", "Tasks")
        .action(IconButton::new("find", "Find a task", "search"))
        .action(Button::new("new", "New task").primary())
        .tool(Choices::pills("view", "View", ["All", "Mine", "Done"], 0))
        .tool(FilterBar::new("filters", "Filters").filter(trip))
        .child(
            GroupHeader::new("asks", "Waits for you")
                .mark("mark-question", c.warn)
                .count(1)
                .tinted(),
        )
        .child(row("Pay for the cabin", "Lofoten", "Today"))
        .child(
            GroupHeader::new("started", "Started")
                .mark("mark-half", c.fg_muted)
                .count(2),
        )
        .child(row("Find a ferry", "Lofoten", "3 May"))
        .child(row("Rent bicycles", "Oslo", "12 May"))
        .child(GroupHeader::new("done", "Done").mark("mark-done", c.ok).count(1))
        .child(row("Book the night train", "Oslo", "28 April"));
    // docs: end
    frame(360., cx).child(page).into_any_element()
}

fn board(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: board
    let card = |name: &'static str, trip: &'static str| {
        BoardCard::new(name, name)
            .prop(Prop::new(SharedString::from(format!("{name} trip")), trip).icon("hexagon"))
            .on_click(move |_, _, _| println!("{name}"))
    };
    let lane = |name: &'static str, mark: &'static str, color, cards: Vec<BoardCard>| {
        Lane::new(name, name).mark(mark, color).cards(cards)
    };
    let tasks = Board::new("tasks", "Tasks")
        .lane(lane(
            "Planned",
            "mark-empty",
            c.fg_muted,
            vec![card("Buy a map", "Lofoten"), card("Pack", "Oslo")],
        ))
        .lane(lane(
            "Started",
            "mark-half",
            c.fg_muted,
            vec![card("Find a ferry", "Lofoten")],
        ))
        .lane(lane("Done", "mark-done", c.ok, vec![card("Book the train", "Oslo")]));
    let page = PageLayout::board("board", "Tasks")
        .action(Button::new("new", "New task").primary())
        .tool(Choices::pills("view", "View", ["All", "Mine"], 0))
        .child(tasks);
    // docs: end
    frame(340., cx).child(page).into_any_element()
}

fn detail(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: detail
    let steps = ["Compare the two ferries", "Ask about bicycles"].map(|name| {
        kit::row(name, &c)
            .child(Checkbox::new(name, name, false))
            .into_any_element()
    });
    let page = PageLayout::detail("ferry", "Find a ferry")
        .way(Breadcrumbs::new("way").step("Tasks", |_, _| println!("back")).here("Find a ferry"))
        .action(IconButton::new("more", "More", "ellipsis"))
        .action(Button::new("done", "Mark as done").primary())
        .fact("State", Prop::new("state", "Started").mark("mark-half", c.fg_muted).on_click(|_, _, _| ()))
        .fact("Trip", Prop::new("trip", "Lofoten").icon("hexagon").on_click(|_, _, _| ()))
        .fact("Before", Prop::new("before", "3 May").icon("calendar").on_click(|_, _, _| ()))
        .child("The last ferry in the evening leaves at 21:30. The one in the morning takes longer and has room for bicycles.")
        .child(kit::group(kit::section("Steps", &c), kit::list(steps.into(), kit::ROW_PAD, &c)));
    // docs: end
    frame(360., cx).child(page).into_any_element()
}

fn settings(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: settings
    let news = kit::list(
        ["Mail before a trip", "Tell me about delays"]
            .map(|name| {
                let inset = kit::ROW_PAD - tokens::SPACE_4;
                let news = Switch::new(name, name, true);
                div().px(inset).py(tokens::SPACE_8).child(news).into_any_element()
            })
            .into(),
        kit::ROW_PAD,
        &c,
    );
    let units = kit::setting(
        "Money",
        None,
        Choices::segments("currency", "Money", ["kr", "€"], 0),
        &c,
    );
    let page = PageLayout::settings("settings", "Settings")
        .child(kit::group(kit::section("Messages", &c), news))
        .child(kit::group(
            kit::section("Units", &c),
            kit::list(vec![units.into_any_element()], kit::ROW_PAD, &c),
        ));
    // docs: end
    frame(360., cx).child(page).into_any_element()
}
