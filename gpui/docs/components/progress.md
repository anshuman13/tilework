---
title: Progress
group: Content
summary: Shows how much of a long task is done.
names: [Progress]
also: [loading bar, linear progress, meter]
related: [spinner, skeleton]
since: 0.1.0
---

## Example

![Copying photos, 14 of 35, over the bar](images/progress-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let text = div()
    .flex()
    .justify_between()
    .child("Copying photos")
    .child(kit::meta("14 of 35", c.fg_muted));
let bar = Progress::new("photos", "Copying photos").done(14. / 35.);
```
<!-- end -->

</details>

## Variants

### In a row

A row says already what the bar is about, so the bar stands alone at its end.

![A row called Photos of Oslo with a bar that is less than half full](images/progress-bare-light.png)

<details>
<summary>Code</summary>

<!-- code: bare -->
```rust
let row = kit::still_row("photos")
    .child(kit::lines("Photos of Oslo", None, &c))
    .child(
        div()
            .w(px(160.))
            .child(Progress::new("photos", "Copying photos of Oslo").done(0.4)),
    );
```
<!-- end -->

</details>

## States

### Unknown, done and failed

Leave out `done` while the length is not known, and a short bar moves. Use `Tone::Ok` when it is done and `Tone::Err` when it stopped.

![Looking for photos with a short bar, 35 photos copied with a full green one, and a red one that stopped at 24 of 35](images/progress-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let bars = [
    ("Looking for photos", Progress::new("unknown", "Looking for photos")),
    (
        "35 photos copied",
        Progress::new("ok", "Copying photos").done(1.).tone(Tone::Ok),
    ),
    (
        "Stopped at 24 of 35: Not connected",
        Progress::new("err", "Copying photos").done(24. / 35.).tone(Tone::Err),
    ),
];
let bars = bars.map(|(text, bar)| div().flex().flex_col().gap(tokens::SPACE_8).child(text).child(bar));
```
<!-- end -->

</details>

## When to use

- For work of a few seconds or more whose length is known
- For a share of a whole, such as a budget

## When not to use

- For short work, use a [spinner](spinner.md).
- For a page that loads, use a [skeleton](skeleton.md).

## Do and don't

- Do say what is going on and how much is left.
- Do keep the bar where it stopped when it fails, in red.
- Don't let the bar go back.

## Accessibility

- The label is read out with the share, so say in it what is going on.
- The short bar doesn't move when the system asks for less motion.

## API

<details>
<summary>API</summary>

<!-- api -->
### Progress

How far something is, as a thin bar over the width it gets.

| Name | What it does |
| --- | --- |
| `Progress::new(id, label)` | A bar that moves without an end. `label` is what a screen reader says, such as "Copying photos". |
| `.done(part)` | The part that is done, from 0 to 1. Without a number the bar moves without an end. |
| `.tone(tone)` | The colour of the bar, such as `Tone::Err` when it stopped. |
<!-- end -->

</details>
