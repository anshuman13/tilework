---
title: Design principles
group: Foundations
summary: Six rules that every component and page follows.
related: [colour, layout, writing, accessibility]
since: 0.2.0
---

## Six rules

1. **Show the user's things first.** Leave out what nobody would miss.
2. **Have one main action.** A page has one filled button.
3. **Put urgent things at the top.**
4. **Be consistent.** Use the same word, icon and colour for the same thing.
5. **Respond at once.** Do it and offer Undo instead of asking first.
6. **Make it work for everyone.** Test it without a mouse and without colour.

When two rules conflict, readability comes first, then safety, then calm.

## The same page twice

![A list of three trips. Bergen is first, with an amber tag Not paid, and New trip is the only filled button](images/principles-calm-light.png)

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

The same trips without them:

![The same trips, each in a card of its own with an icon, two tags and two filled buttons, under two more filled buttons](images/principles-busy-light.png)

## Before a page is done

Try it empty, loading and failed. Then without the mouse, in dark, and in a narrow window.
