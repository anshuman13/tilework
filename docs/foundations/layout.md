---
title: Layout and spacing
group: Foundations
summary: Gives a window its parts and puts more space between things that belong less together.
related: [page, sidebar, split, window-bar, status-bar, surfaces]
since: 0.2.0
---

## The parts of a window

![A window with a bar at the top, a list of pages at the left, the page Trips with its button and two rows, and a status bar at the bottom](images/layout-window-light.png)

<!-- code: window -->
```rust
let side = Sidebar::new("pages", "Pages").group(
    "",
    [
        SideItem::new("trips", "Trips").icon("calendar").on(true),
        SideItem::new("bills", "Bills").icon("credit-card").count(3),
    ],
);
let rows = ["Bergen", "Oslo"].map(|name| {
    kit::row(name, &c)
        .child(kit::lines(name, Some("3 nights".into()), &c))
        .into_any_element()
});
let head = kit::title_bar("Trips", None, &c).child(Button::new("new", "New trip").primary());
let body = kit::body().child(kit::group(
    kit::section("May", &c),
    kit::list(rows.into(), kit::ROW_PAD, &c),
));
let page = kit::held(head, kit::page("page", body));
let window = div()
    .flex()
    .flex_col()
    .size_full()
    .child(window_bar("Trips", &c).child(IconButton::new("find", "Search", "search")))
    .child(
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(side)
            .child(div().flex_1().min_w_0().child(page)),
    )
    .child(status_bar(&c).child(status_item("saved", "Saved 14:02", "check", &c)));
```
<!-- end -->

| Part | What it holds | Component |
| --- | --- | --- |
| Bar of the window | the window buttons, search, and what is for the whole app | `window_bar` |
| Side list | the pages, at most two levels | `Sidebar` |
| Tools | what works on the open document | `toolbar` |
| Page | the work, with its title and one main action | `kit::held`, `kit::page` |
| Panel beside it | details of the chosen row | `split` |
| Status bar | small facts that are always true, such as "Saved 14:02" | `status_bar` |

Leave out the parts your app does not need. Many apps are a side list and a page.

## Spaces

![Ten spaces from 2 to 48 px, each with its name and where it is used](images/layout-spaces-light.png)


Things that belong together stand close. Give the next group clearly more space, at least twice as much, and it needs no line
between them.

![Two sections, There and Back. Each label is close to its value, and the sections stand far apart](images/layout-together-light.png)

<!-- code: together -->
```rust
let part = |label, field: &'static str| {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_4) // a label belongs to its value
        .child(div().text_color(c.fg_muted).child(label))
        .child(field)
};
let section = |title, parts: [Div; 2]| {
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_12) // the values of one section
        .child(kit::section(title, &c))
        .children(parts)
};
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_32) // another section
    .child(section(
        "There",
        [part("Train", "08:25 from Oslo"), part("Seat", "42, at the window")],
    ))
    .child(section(
        "Back",
        [part("Train", "15:59 from Bergen"), part("Seat", "17, at the aisle")],
    ))
```
<!-- end -->


## Heights

![Six heights from 20 to 44 px: a tag, a tree row, a control, a side row, a header and a list row](images/layout-heights-light.png)


Controls are 28 px high, so a button, a field and a select in one row line up. These heights are for a mouse or a trackpad, and
are too small for a finger.

## Small windows

| The window is | What changes |
| --- | --- |
| wide | the side list, the page and a panel stand beside each other |
| about half a screen | the panel becomes `Modal::side`, over the page |
| a third of a screen | `Sidebar::narrow` leaves only the icons, and controls go under their labels |

Set a least size for the window, for example 480 by 400 px, and look at each page in it. Give the row that holds the text
`min_w_0()`, or a long name pushes the buttons out.

## Do and don't

- Do take every space from `tokens::SPACE_*`.
- Do line things up at the left. A page with one left edge is quick to scan.
- Do let one area scroll, and keep the title and the main action in view with `kit::held`.
- Do remember the size of the window and the panes for the next start.
- Don't put a scroll area inside another one.
- Don't stretch a form over a wide window. A field is as wide as what goes in it.
