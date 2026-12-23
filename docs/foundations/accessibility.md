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

About one man in twelve cannot tell red and green apart well. Each tag above has its word, and the row says the same to a screen reader.

## What the library does

- An icon button cannot be made without a label. The label is also its tooltip.
- Components tell the system what they are: a button, a switch that is on, a list.
- Controls can be reached with Tab and show a ring. The pages of the few that cannot say so.
- All text in our colours has a contrast of 4.5 to 1 or more, and marks and chart lines 3 to 1, in light and dark. A test checks it.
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

1. Put the mouse away and do what the page is for.
2. Turn on the screen reader, VoiceOver on a Mac with ⌘F5, and do it again with your eyes closed.
3. Take the colour out of a screenshot. Is anything lost?
4. Look at it in dark, and in the smallest window.

## Do and don't

- Do write a label for what a control does: "Remove Bergen", and not "Cross".
- Do give a click area room around a small mark.
- Don't tell people where to look by colour or place alone, such as "the red one at the right".
- Don't let a message that needs an answer go away by itself.
