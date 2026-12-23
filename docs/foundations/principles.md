---
title: Design principles
group: Foundations
summary: Six rules that every component and page follows.
related: [colour, layout, writing, accessibility]
since: 0.2.0
---

## Six rules

1. **The user's things come first.** Leave out what nobody would miss.
2. **One action leads.** A page has one filled button.
3. **What matters stands first.** What needs someone is at the top.
4. **One look for one meaning.** The same word, icon and colour everywhere.
5. **The app answers at once.** It offers Undo before it asks.
6. **Everyone can use it.** Without a mouse, without colour, in any window.

When two disagree, put reading first, then safety, then calm.

## The same page twice

![A list of three trips. Bergen stands first with an amber tag Not paid, and New trip is the only filled button](images/principles-calm-light.png)

<!-- code: calm -->
```rust
// One filled button, one coloured mark, and the row that needs someone stands first.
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
