---
title: Progress
group: Marks and content
summary: Shows how much of a long task is done.
names: [Progress]
related: [spinner, skeleton]
since: 0.1.0
---

## When to use

- For work of a few seconds or more whose length is known.
- For a share of a whole, such as a budget.

## When not to use

- For short work, use a spinner.
- For a page that loads, use a skeleton.

## Example

![Copying photos, 14 of 35, over a bar that is less than half full](images/progress-example-light.png)

<!-- code: example -->
```rust
let (done, all) = (14, 35);
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_8)
    .child(
        div()
            .flex()
            .justify_between()
            .child("Copying photos")
            .child(kit::meta(format!("{done} of {all}"), c.fg_muted)),
    )
    .child(Progress::new("photos", "Copying photos").done(done as f32 / all as f32))
```
<!-- end -->

## States

![A bar without an end, a full green one and a red one that stopped](images/progress-states-light.png)

Without `done` a short bar moves.

## Do and don't

- Do say what is going on and how much is left.
- Do keep the bar where it stopped when it fails, in red.

## Accessibility

- It doesn't move after `cx.set_reduce_motion(true)`.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Progress` | How far something is, as a thin bar over the width it gets. |
| `Progress::new(id, label)` | A bar that moves without an end. `label` is what a screen reader says, such as "Copying photos". |
| `.done(part)` | The part that is done, from 0 to 1. Without a number the bar moves without an end. |
| `.tone(tone)` | The colour of the bar, such as `Tone::Err` when it stopped. |
<!-- end -->
