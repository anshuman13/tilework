---
title: Motion
group: Foundations
summary: Moves only what is still working.
related: [spinner, progress, skeleton, toast]
since: 0.2.0
---

## What moves

![A ring beside Saving, a bar under Copying 12 of 30 photos, and two grey lines](images/motion-example-light.png)

<!-- code: example -->
```rust
let ring = div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(Spinner::new())
    .child("Saving…");
let bar = div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child("Copying 12 of 30 photos")
    .child(Progress::new("copy", "Copying photos").done(0.4));
let lines = div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(Skeleton::line(relative(0.5)))
    .child(Skeleton::line(relative(0.3)));
let rows = [
    ("Short", ring),
    ("Its length is known", bar),
    ("A page that loads", lines),
];
let rows = rows.map(|(when, shown)| {
    kit::still_row(when)
        .py(tokens::SPACE_12)
        .child(div().flex_none().w(px(180.)).text_color(c.fg_muted).child(when))
        .child(shown.flex_1())
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

These three move because something is still working. Hover, selection, tabs, lists and pages change at once. People who do the same
thing a hundred times a day would wait for each slide.

## Times

| After | What the page does |
| --- | --- |
| at once | the button or row shows that it was pressed |
| 300 ms | `kit::loading` shows grey rows. A load that is faster shows nothing in between |
| a few seconds | words say what is going on: "Copying 12 of 30 photos" |
| 5 s | a toast without an error goes away. While the pointer is on it, it stays |

For work of more than a few seconds, show how far it is and offer Cancel. Let people do other things meanwhile.

## Less motion

Some people get dizzy from movement. After `cx.set_reduce_motion(true)` the ring, the bar and the grey lines stand still. gpui does
not read the setting of the system, so read it in your app when it starts, or offer it as a setting.

## Do and don't

- Do put words beside everything that moves.
- Do keep the size of a button while it works, so that nothing beside it jumps.
- Don't let new rows push away what someone is reading. Say "3 new" and let them ask for it.
- Don't let something blink.
