---
title: Design principles
group: Foundations
summary: Show what matters and leave out the rest.
also: [guidelines, philosophy, values]
related: [colour, layout, writing, accessibility]
since: 0.2.0
---

## Example

![Three trips. Bergen is first, with an amber tag Not paid, and New trip is the only filled button](images/principles-calm-light.png)

<details>
<summary>Code</summary>

<!-- code: calm -->
```rust
// One filled button, one coloured mark, and the row that needs someone first.
let trips = [
    ("Bergen", "Fri 8 May, 3 nights", Some("Not paid")),
    ("Oslo", "Mon 18 May, 4 nights", None),
    ("Tromsø", "Sat 6 June, 2 nights", None),
];
let rows = trips.map(|(name, when, late)| {
    kit::row(name, &c)
        .child(kit::lines(name, Some(when.into()), &c))
        .children(late.map(|text| Tag::new(name, text).tone(Tone::Warn)))
        .into_any_element()
});
let new = Button::new("new", "New trip").primary();
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    .child(kit::title_bar("Trips", None, &c).child(new))
    .child(kit::list(rows.into(), kit::ROW_PAD, &c))
```
<!-- end -->

</details>

## Rules

- Give a page one filled button.
- Put what needs attention first, and colour only that.
- Do things at once and offer Undo, instead of asking first.

## Too much at once

![Two of the same trips, each in its own card with an icon, two tags and two filled buttons](images/principles-busy-light.png)
