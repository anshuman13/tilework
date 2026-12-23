---
title: Skeleton
group: Marks and content
summary: Holds the place of something that is still loading.
names: [kit::loading, Skeleton]
related: [spinner, empty-state, error-state]
since: 0.1.0
---

## When to use

- `kit::loading` for a list or a card, the first time it loads.
- `Skeleton` for a shape of your own.

## When not to use

- When the old data is still there, keep showing it while the new comes.
- For an action the user started, use a spinner.

## Example

![Three rows of grey bars in a card](images/skeleton-example-light.png)

`kit::loading` shows nothing for the first 300 ms, so a fast answer does not flash.

<!-- code: example -->
```rust
kit::loading("trips-loading", 3)
```
<!-- end -->

## Variants

![A grey block, and under it a circle beside a line](images/skeleton-own-light.png)

<!-- code: own -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_12)
    .child(Skeleton::block(relative(1.), px(80.)))
    .child(
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(Skeleton::avatar())
            .child(div().flex_1().child(Skeleton::line(relative(0.4)))),
    )
```
<!-- end -->

## Do and don't

- Do make it about as high as what comes, so that the page does not jump.
- Don't draw every detail. A few bars are enough.

## Accessibility

- A screen reader does not read the bars. Name the page, so the user knows where they are while it loads.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::loading(id, rows)` | A page or card on its way: nothing at first, then its rows as muted bars. |
| `Skeleton` | A muted shape that stands where something is still loading. For whole rows use `kit::loading`. |
| `Skeleton::line(w)` | A line of text of this width, such as `relative(0.4)`. |
| `Skeleton::block(w, h)` | A picture or card of this size. |
| `Skeleton::avatar()` | An avatar. |
<!-- end -->
