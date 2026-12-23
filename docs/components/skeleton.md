---
title: Skeleton
group: Feedback
summary: Grey shapes in the place of what loads.
names: [Skeleton, SkeletonRows]
related: [spinner, empty-state]
since: 0.1.0
---

## When to use

- `SkeletonRows` for a list that loads, when you know what its rows look like.
- `Skeleton` for a card or a picture of a known size.

## When not to use

- When you do not know what comes, use [`Loading`](spinner.md).
- For a button that works, change its text.

## Example

<!-- code: SkeletonRowsSample -->
```kotlin
SkeletonRows(count = 3, leading = true)
```
<!-- end -->

## Variants

![Grey rows, with and without a round shape before them](images/skeleton-rows-light.png)

### One block

![One grey block](images/skeleton-one-block-light.png)

For a card or a picture.

<!-- code: SkeletonSample -->
```kotlin
Skeleton(Modifier.fillMaxWidth().height(Tokens.sp24))
```
<!-- end -->

## Do and don't

- Do give it the size of what comes, so the page does not jump.
- Do show an `ErrorState` when loading fails.
- Don't show more rows than fit on the screen.

## Accessibility

- `SkeletonRows` is read as "Loading". A `Skeleton` alone is skipped, so say it elsewhere.
- The shapes do not move or blink.

## API

### Skeleton

A grey block in the place of something that loads; give it the size of what comes. TalkBack skips it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### SkeletonRows

Grey rows in the place of a list that loads; `leading` adds the round shape of an icon or an `Avatar`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `count` | `Int` | required | How many rows to show. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `leading` | `Boolean` | `false` | Adds a round shape before each row. |
