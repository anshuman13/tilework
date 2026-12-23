---
title: Motion
group: Foundations
summary: Only work in progress moves.
also: [animation, transition, reduced motion]
related: [spinner, progress, skeleton, toast]
since: 0.2.0
---

## Example

![A ring beside Saving, a bar under Copying 12 of 30 photos, and two grey lines](images/motion-example-light.png)

<details>
<summary>Code</summary>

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
        .child(div().flex_1().min_w_0().text_color(c.fg_muted).child(when))
        .child(shown.flex_1().min_w_0())
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## Less motion

`gpui_kit::init` takes this from the system as the app starts, and `set_reduce_motion_preference` changes it.

## Do and don't

- Do put words beside everything that moves.
- Do show how far long work is, and offer Cancel.
- Don't move what someone is reading. Show "3 new" and add the rows on a click.
