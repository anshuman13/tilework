---
title: Design principles
group: Foundations
summary: Says what the components have in common, and how to decide when a page has to choose.
related: [colour, layout, writing, accessibility]
since: 0.2.0
---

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

The page above follows the principles below. This one shows the same trips without them:

![The same trips, each in a card of its own with an icon, two tags and two filled buttons, under two more filled buttons](images/principles-busy-light.png)

Both hold the same facts. In the second one, eight filled buttons and nine coloured marks ask for attention at once, and the trip
that is not paid stands last.

## 1. The user's things come first

People open an app for their trips, files or numbers. The page around them stays quiet: neutral surfaces, thin lines, and colour
only where it says something. If a line, icon or sentence can go and nothing is lost, leave it out.

## 2. One action leads

A page has one filled button, for what people came to do. Other actions are plain buttons, or stand in a menu.

## 3. What matters stands first

Sort by what needs someone, not by what is easy to sort. Show five to seven rows and a way to see all. A thing that is as it
should be needs no mark.

## 4. The same thing looks the same everywhere

One word, one icon and one colour for one meaning, on every page. Use a component as it is before you change it, and change it in
one place when it has to change.

## 5. The app answers at once

A click shows its result right away, without a slide or a fade. Work that takes time says so where it was started. Most things can
be undone, so the app asks first only when something cannot.

## 6. Everything works with the keyboard

People who use an app all day learn its keys. Every action can be reached with Tab, the arrow keys or a shortcut, and the ring
shows where the keyboard is. A right click or a pointer that rests on a row is only a faster way to something that is also elsewhere.

## 7. Everyone can read it

Text has enough contrast in light and dark, and a word or a shape always stands beside a colour. Labels are plain words. A screen
reader gets a name for every control.

## 8. Made for a big window and a small one

A desktop window shows many rows and lets people compare them, so rows are low and text is 14 px. The same window can be dragged
to a third of the screen, so side panels fold, text wraps and controls go under their labels.

## When two of them disagree

Take the one that stands first here:

1. People can read and reach it.
2. Nothing is lost by accident.
3. The page is calm.
4. More fits on the page.

For example, a status shown by colour alone would be calmer, but some people cannot read it, so it keeps its word. A question before
each change would be safer, but Undo is just as safe and calmer.

## Before a page is done

- Can you say in a few words what the page is for, and is that its title?
- Is there at most one filled button?
- What does a new user see, with nothing in it yet?
- What does it show while it loads, and when that fails?
- Can you do everything on it without the mouse?
- Does it hold in dark, in a narrow window, and with a name that is three times as long?
