---
title: Spinner
group: Feedback
summary: Says that something is on its way.
names: [Spinner, Loading]
related: [skeleton, progress, status-dot, load-more]
since: 0.1.0
---

## When to use

- `Loading` in the place of a page or list that is read for the first time.
- `Spinner` for a short load in a small place.

## When not to use

- When you know what the page will look like, use [`SkeletonRows`](skeleton.md).
- When you know how far it is, use [`Progress`](progress.md).
- For work that takes minutes, use a [`WorkArc`](status-dot.md).
- For rows that are read again, keep the old ones and use [`PullToRefresh`](pull-to-refresh.md).

## Example

<!-- code: LoadingSample -->
```kotlin
Loading("Loading notes")
```
<!-- end -->

## Variants

![A spinner with "Loading notes" under it](images/spinner-with-its-text-light.png)

### Alone

![A spinner alone](images/spinner-short-load-light.png)

For a short load in a small place.

<!-- code: SpinnerSample -->
```kotlin
Spinner()
```
<!-- end -->

## Do and don't

- Do say what is loading.
- Do wait a moment before you show it. A flash is worse than nothing.
- Don't cover data that is already on screen.

## Accessibility

- A `Spinner` alone says nothing useful. Put a word beside it, or give it a content description.
- `Loading` is read by its text. Name what loads: "Loading notes".

## API

### Spinner

A grey spinner for a short load. It draws every frame, so do not use it for long work.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Loading

A spinner with a line of text, in the place of a page or list that is still loading.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | What is loading, such as "Loading notes". |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
