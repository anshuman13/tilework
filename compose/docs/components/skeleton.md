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

- When you do not know what comes, use a [spinner with its text](spinner.md).
- For a button that works, change its text.

## Example

![Three grey rows, each with a round shape before it](images/skeleton-example-light.png)

<!-- code: SkeletonRowsSample -->
```kotlin
SkeletonRows(count = 3, leading = true)
```
<!-- end -->

## Variants

### Blocks

For a card or a picture. Give each `Skeleton` the size of what comes.

![A large grey block with a short line under it](images/skeleton-blocks-light.png)

<!-- code: SkeletonSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Skeleton(Modifier.fillMaxWidth().height(Tokens.scrollShort))
    Skeleton(Modifier.fillMaxWidth(0.6f).height(Tokens.sp8))
}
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
