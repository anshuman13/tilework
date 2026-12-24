---
title: Skeleton
group: Content
summary: Shows grey shapes where something is still loading.
names: [kit::loading, Skeleton]
also: [placeholder, shimmer, loading]
related: [spinner, empty-state, error-state]
since: 0.1.0
---

## Example

It shows nothing for the first 300 ms, so a fast answer does not flash.

![Three rows of grey bars in a card](images/skeleton-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
kit::loading("trips-loading", 3)
```
<!-- end -->

</details>

## Variants

![A grey circle beside a grey line](images/skeleton-own-light.png)

<details>
<summary>Code</summary>

<!-- code: own -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(Skeleton::avatar())
    .child(Skeleton::line(px(160.)))
```
<!-- end -->

</details>

## When to use

- The first time a list or card loads

## When not to use

- The old data, when there is some
- A spinner, for an action

## Do and don't

- Do make it as high as what comes.
- Don't draw every detail.

## Accessibility

A screen reader finds `kit::loading` as "Loading", and leaves out a `Skeleton`.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::loading(id, rows)` | A page or card on its way: nothing at first, then its rows as muted bars. |
| `Skeleton` | A muted shape in place of something that is still loading. For whole rows use `kit::loading`. |
| `Skeleton::line(w)` | A line of text of this width, such as `relative(0.4)`. |
| `Skeleton::block(w, h)` | A picture or card of this size. |
| `Skeleton::avatar()` | An avatar. |
<!-- end -->

</details>
