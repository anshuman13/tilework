---
title: Progress
group: Feedback
summary: How far a task is, when the end is known.
names: [Progress, ProgressTone, PercentRing]
related: [spinner, meter, status-dot]
since: 0.1.0
---

## When to use

- For a task you can measure, such as an upload.
- Use `PercentRing` for one share in a small place, such as the end of a row.

## When not to use

- When the end is not known, use a [`Spinner`](spinner.md), or a [`WorkArc`](status-dot.md) when it takes long.
- For a value against a limit, such as storage, use a [`Meter`](meter.md).

## Example

<!-- code: ProgressSample -->
```kotlin
Progress(value = 3f, max = 8f)
```
<!-- end -->

## Variants

![Bars at 35%, full in green, grey, thin, and empty](images/progress-tones-light.png)

### Ring

![Rings at 0, 35, 80 and 100](images/progress-empty-to-full-light.png)

For a small place, such as the end of a row.

<!-- code: PercentRingSample -->
```kotlin
PercentRing(35, palette.ok, Modifier.semantics { contentDescription = "Storage: 35 percent used" })
```
<!-- end -->

## Do and don't

- Do say in words what goes on: "Uploading 3 of 8 pictures".
- Don't let the bar go back.
- Don't show it for something that takes less than a second.

## Accessibility

- TalkBack reads the bar as a percentage, without a name. Put a text beside it that says what it is.
- A `PercentRing` is not read by itself. Give it a content description that says what it measures.

## API

### Progress

How far a task is, when the end is known; use `Spinner` when it is not.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `Float` | required | How far it is, from 0 to `max`. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `max` | `Float` | `1f` | The value of a full bar. |
| `small` | `Boolean` | `false` | Draws a thinner bar. |
| `tone` | `ProgressTone` | `ProgressTone.Accent` | The colour of the bar. |

### ProgressTone

The colour of a `Progress` bar; `Ok` for finished work.

Values: `Accent`, `Ok`, `Neutral`.

### PercentRing

One share, 0 to 100, as a small ring with the number inside; say what it measures with a content description.

| Name | Type | Default | What it does |
|---|---|---|---|
| `pct` | `Int` | required | The share, 0 to 100. |
| `color` | `Color` | required | The colour of the filled part. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
