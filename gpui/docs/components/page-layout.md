---
title: Page layout
group: Layout
summary: Lays out a whole page for a list, a board, one thing or settings.
names: [PageLayout]
also: [template, page template, screen layout, master detail, view]
related: [page, board, group-header, filter-bar, property-chip, split]
since: 0.5.0
---

## Example

A list fills the page from edge to edge, without cards. Its views and filters stand in one line under the bar.

![Tasks with three views and a filter, over rows in the groups Waits for you, Started and Done](images/page-layout-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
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
```
<!-- end -->

</details>

## Variants

### Board

For work that moves from one state to the next.

![Tasks in the columns Planned, Started and Done](images/page-layout-board-light.png)

<details>
<summary>Code</summary>

<!-- code: board -->
```rust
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
```
<!-- end -->

</details>

### Detail

For one thing. The facts people change stand beside what they read, or under the title when there is little room, as here.

![Find a ferry with its state, trip and date under the title, then a text and steps](images/page-layout-detail-light.png)

<details>
<summary>Code</summary>

<!-- code: detail -->
```rust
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
```
<!-- end -->

</details>

### Settings

For groups of settings, in a column in the middle.

![Settings with the groups Messages and Units, each in a card](images/page-layout-settings-light.png)

<details>
<summary>Code</summary>

<!-- code: settings -->
```rust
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
```
<!-- end -->

</details>

## When to use

- Once for each page of an app, beside its [sidebar](sidebar.md)
- To know which one, see [Choosing a layout](../foundations/choosing-a-layout.md).

## When not to use

- For a short task over a page, use a [dialog](dialog.md).
- For numbers and charts, see [Dashboards](../patterns/dashboards.md).

## Do and don't

- Do put the one filled button last among the actions.
- Do give a long list `GroupHeader`s, so it needs no cards.
- Don't put a card around a list that fills the page.

## Accessibility

A screen reader finds the title as a heading of level 1. On a list or board with a way back, the last step names the page.

## API

<details>
<summary>API</summary>

<!-- api -->
### PageLayout

A whole page with its title, actions and content in their places. Pick the shape by what people do there: `list` to find and open one of many, `board` to move work along, `detail` to read and change one thing, `settings` to set how something works.

| Name | What it does |
| --- | --- |
| `PageLayout::list(id, title)` | Many things of one kind. The rows fill the page from edge to edge and scroll under the title. Put a `GroupHeader` over those with the same state. |
| `PageLayout::board(id, title)` | Work that moves from one state to the next. Its child is a `Board`, which fills the page and scrolls by itself. |
| `PageLayout::detail(id, title)` | One thing: its title and content to read, and its `fact`s beside them, or under the title in a narrow page. |
| `PageLayout::settings(id, title)` | Groups of settings in a column in the middle. Each child is a `kit::group`. |
| `.about(text)` | One muted line under the title of a detail or settings page. |
| `.way(way)` | The way back, in the bar over the page. A list or board shows it in place of its title. |
| `.action(el)` | Adds a button at the right of the bar. The main one comes last. |
| `.tool(el)` | Adds something to the line under the bar that changes what a list or board shows: its views as `Choices::pills`, or a `FilterBar`. |
| `.fact(name, value)` | Adds a fact about the one thing of a detail page, such as its state, with a `Prop` that changes it. |
<!-- end -->

</details>
