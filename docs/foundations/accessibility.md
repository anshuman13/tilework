---
title: Accessibility
group: Foundations
summary: Makes an app work for people who see, hear or move in another way.
related: [keyboard, colour, status, writing]
since: 0.2.0
---

## Say it twice

![Three trains with a red Cancelled, an amber 12 min late and a green On time](images/accessibility-colour-light.png)

<!-- code: colour -->
```rust
let trains = [
    ("Bergen", "Cancelled", Tone::Err),
    ("Trondheim", "12 min late", Tone::Warn),
    ("Stavanger", "On time", Tone::Ok),
];
let rows = trains.map(|(to, state, tone)| {
    kit::row(to, &c)
        .aria_label(format!("{to}, {state}"))
        .child(kit::lines(to, None, &c))
        .child(Tag::new(to, state).tone(tone))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

A colour never stands alone. Each tag has its word, and the row says the same to a screen reader.

## What the library does

- An icon button cannot be made without a label. The label is also its tooltip.
- Components tell the system what they are: a button, a switch that is on, a list.
- Tab reaches the controls and shows a ring. The pages of the few exceptions say so.
- Text has a contrast of 4.5 to 1 and marks 3 to 1, in light and dark. A test checks it.
- `Toasts` and `Banner` are read out when they appear.

## What your app has to do

| What | How |
| --- | --- |
| Name each row that opens something | `aria_label`, with its state: "Bergen, cancelled" |
| Check your own colours | `contrast::check` in a test |
| Keep the order of Tab the order of reading | add children in that order |
| Say what a picture or chart shows | a sentence or a table beside it |
| Follow the wish for less motion | `cx.set_reduce_motion(true)` |
| Tell what is wrong with a field | `Field::error`, which stands under the field |

## How to check a page

1. Use it without the mouse.
2. Use it with the screen reader. On a Mac that is ⌘F5.
3. Look at it without colour, in dark, and in the smallest window.

## Do and don't

- Do name what a control does: "Remove Bergen", not "Cross".
- Don't point by colour or place alone, such as "the red one".
- Don't let a message that needs an answer go away by itself.
