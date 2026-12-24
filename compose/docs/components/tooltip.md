---
title: Tooltip
group: Overlays
summary: A few words that show on a long press.
names: [Tooltip]
related: [popover, icon-button]
since: 0.1.0
---

## When to use

- For the name of an `IconBtn` whose icon is not known to everyone.

## When not to use

- For something people have to know, write it on the page.
- For more than a few words, use a [`Popover`](popover.md).

## Example

<!-- code: TooltipSample -->
```kotlin
Tooltip("Pin to the top") {
    IconBtn("pin", label = "Pin to the top", onClick = {})
}
```
<!-- end -->

## Variants

!["Add to favourites" above a star that is held](images/tooltip-hold-the-button-light.png)

## Do and don't

- Do use the same words as the `label` of the button.
- Don't rely on it. Most people never hold a button to see what it does.
- Don't put one on an element that already does something on a long press.

## Accessibility

- TalkBack reads the `label` of the button, so nothing is lost when the tooltip is never seen.
- It goes away by itself, so keep it to words people read at a glance.

## API

### Tooltip

A few words that a long press on `content` shows, such as the name of an `IconBtn`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable () -> Unit` | required | The element that is held, such as an `IconBtn`. |
