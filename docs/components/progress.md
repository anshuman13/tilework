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

![A bar that is less than half full](images/progress-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Progress::new("photos", "Copying photos")
    .done(0.4)
```
<!-- end -->

</details>

## Variants

![Copying photos, 14 of 35, over the bar](images/progress-label-light.png)

<details>
<summary>Code</summary>

<!-- code: label -->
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

## States

Without `done` a short bar moves.

![A bar without an end, a full green one and a red one that stopped](images/progress-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let bars = [
    Progress::new("unknown", "Copying photos"),
    Progress::new("ok", "Copying photos").done(1.).tone(Tone::Ok),
    Progress::new("err", "Copying photos").done(0.7).tone(Tone::Err),
];
```
<!-- end -->

</details>

## When to use

- For work of a few seconds or more whose length is known
- For a share of a whole, such as a budget

## When not to use

- A spinner, for short work
- A skeleton, for a page that loads

## Do and don't

- Do say what is going on and how much is left.
- Do keep the bar where it stopped when it fails, in red.

## Accessibility

It doesn't move when the system asks for less motion.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Progress` | How far something is, as a thin bar over the width it gets. |
| `Progress::new(id, label)` | A bar that moves without an end. `label` is what a screen reader says, such as "Copying photos". |
| `.done(part)` | The part that is done, from 0 to 1. Without a number the bar moves without an end. |
| `.tone(tone)` | The colour of the bar, such as `Tone::Err` when it stopped. |
<!-- end -->

</details>
