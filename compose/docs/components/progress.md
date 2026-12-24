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

- When the end is not known, use a [spinner](spinner.md), or a [ring for long work](status-dot.md) when it takes long.
- For a value against a limit, such as storage, use a [meter](meter.md).

## Example

!["Uploading 3 of 8 pictures" above a bar that is a third full](images/progress-example-light.png)

<!-- code: ProgressSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Text("Uploading 3 of 8 pictures")
    Progress(value = 3f, max = 8f)
}
```
<!-- end -->

## Variants

### Looks

From top to bottom: running, done in green, paused in grey, thin, and not started. Set `tone` or `small`.

![Five bars, each with a word above it](images/progress-tones-light.png)

### Ring

For a small place, such as the end of a row. You choose the colour of a `PercentRing`.

![Storage with a ring at 35](images/progress-ring-light.png)

<!-- code: PercentRingSample -->
```kotlin
val used = Modifier.semantics { contentDescription = "35 percent used" }
ListRow("Storage", "3.5 of 10 GB", state = { PercentRing(35, palette.ok, used) })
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
