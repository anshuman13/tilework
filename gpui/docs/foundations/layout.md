---
title: Layout and spacing
group: Foundations
summary: The parts of a window, and the space between them.
also: [grid, padding, gap, margin]
related: [page, sidebar, split, window-bar, status-bar, surfaces]
since: 0.2.0
---

## Example

![A window with a bar at the top, the icons of two pages at the left, the page Trips with its button and two rows, and a status bar at the bottom](images/layout-window-light.png)

<details>
<summary>Code</summary>

<!-- code: window -->
```rust
let side = Sidebar::new("pages", "Pages").narrow(true).group(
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

</details>

## Space

Leave at least twice as much space between groups as inside them.

![Two sections, There and Back. Each label is close to its value, and the sections are far apart](images/layout-together-light.png)

<details>
<summary>Code</summary>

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
    .gap(tokens::SPACE_32) // between the sections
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

</details>

## Do and don't

- Do let one area scroll, and keep the title in view with `kit::held`.
- Do give the row that holds the text `min_w_0()`, or a long name pushes the buttons out.
- Don't stretch a form over a wide window.

## All sizes

### By step

`SPACE_XXS` to `SPACE_XXXL`, and `HEIGHT_*`, `RADIUS_*` and `ICON_*` in small, medium and large.

### Spaces

![Ten spaces from 2 to 48 px, each with its name and where it is used](images/layout-spaces-light.png)

### Heights

These heights are too small for touch.

![Ten heights from 20 to 52 px, each with its name and where it is used](images/layout-heights-light.png)

### Widths

`W_COLUMN` for a page, `W_READING` for text and forms, `W_LIST` for a list beside a page.
