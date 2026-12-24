---
title: Banner
group: Feedback
summary: A message that stays in the page until its cause is gone.
names: [Banner]
related: [toast, error-state, tag]
since: 0.1.0
---

## When to use

- For something that affects the whole page, such as being offline.
- For news that waits for a decision, such as an update.

## When not to use

- For news that passes, use a [`Toast`](toast.md).
- When a list or page could not load, use an [`ErrorState`](error-state.md) in its place.
- For a mistake in a form, use the `error` of the field.

## Example

<!-- code: BannerSample -->
```kotlin
var shown by remember { mutableStateOf(true) }
if (shown) {
    Banner(
        "Changes are sent when you are back online.",
        title = "Offline",
        status = Status.Warn,
        action = "Try again",
        onAction = {},
        onDismiss = { shown = false }
    )
}
```
<!-- end -->

## Variants

![A warning that the phone is offline and news about an update, both with an action and a cross](images/banner-with-a-title-an-action-and-a-way-to-close-light.png)

### Statuses

![Six banners, one for each status](images/banner-statuses-light.png)

The colour and the icon say how serious it is.

## Do and don't

- Do say what still works: "Changes are kept on this phone until you are back."
- Do show one at a time, at the top of the page.
- Do give it `onDismiss` only when it may be ignored.
- Don't use it for advertising.

## Accessibility

- TalkBack reads it when it shows, without moving away from where people are.
- `Ok`, `Warn` and `Err` have an icon of their own. The others share one, so say in words what it is.
- The action and the cross can each be tapped on 48dp.
- A long text wraps, and the icon stays beside its first line.

## API

### Banner

A message that stays in the page until its cause is gone, such as being offline; for news that passes use a toast. With `onDismiss` it gets a close button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | What is going on, and what to do about it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `title` | `String?` | `null` | A short line above the text. |
| `status` | `Status` | `Status.Info` | What it reports, which sets the icon and the colours. |
| `action` | `String?` | `null` | The text of its button; null for none. |
| `onAction` | `() -> Unit` | `{}` | Runs after a tap on that button. |
| `onDismiss` | `(() -> Unit)?` | `null` | Adds a close button, and runs after a tap on it. |
