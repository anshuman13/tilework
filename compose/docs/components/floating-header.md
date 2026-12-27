---
title: Floating header
group: Navigation
summary: Round buttons over a page whose large title scrolls under them.
names: [FloatingHeader, RoundAction, RoundBtn, HeaderFade]
related: [page-header, tabs, menu]
since: 0.6.0
---

## When to use

- On a page with a large title of its own, such as a list with views.

## When not to use

- For a page with a plain title, use a [page header](page-header.md).

## Example

![An arrow back, the title "Garden plan" and a pill with two buttons](images/floating-header-example-light.png)

<!-- code: FloatingHeaderSample -->
```kotlin
FloatingHeader(onBack = {}, shown = { 1f }, title = { Text("Garden plan", style = Type.headline) }) {
    RoundAction("add", "New bed", {})
    RoundAction("dots", "More", {})
}
```
<!-- end -->

## Variants

### Over a list

Lay a `HeaderFade` over the top of the list. It gets stronger as the page scrolls.

![A list that fades at the top](images/floating-header-over-a-list-light.png)

### Buttons

A `RoundBtn` stands alone. It is `filled` in a card or sheet.

![Back with an edge, Close with a fill, and Send turned off](images/floating-header-buttons-light.png)

## Do and don't

- Do show the small title only once the large one is gone.
- Don't put more than two buttons in the pill.

## Accessibility

- Every button has a label that is read out.

## API

### FloatingHeader

The buttons over a page that scrolls under them: Back in a round button, the actions together in a pill, and between them a small title once the large one of the page is out of sight. Give the page a title of its own, and lay a `HeaderFade` over its top. For a page with a plain title use `PageHeader`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onBack` | `(() -> Unit)?` | `null` | Shows Back. |
| `onMenu` | `(() -> Unit)?` | `null` | Shows the button of the side list in place of Back. |
| `shown` | `() -> Float` | `{ 0f }` | How far the small title shows, 0 to 1. It is read while drawing, so a scroll composes nothing again. |
| `title` | `(@Composable RowScope.() -> Unit)?` | `null` | The small title: an icon and a `Text`, one line. |
| `actions` | `(@Composable RowScope.() -> Unit)?` | `null` | The `RoundAction`s, at most two. |

### RoundAction

One action in the pill of a `FloatingHeader`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `icon` | `String` | required | The name of the icon. |
| `label` | `String` | required | What it does. TalkBack reads it. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### RoundBtn

An icon in a round button that lies on the page, such as Back in a `FloatingHeader`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `icon` | `String` | required | The name of the icon. |
| `label` | `String` | required | What it does. TalkBack reads it. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `enabled` | `Boolean` | `true` | Off when false. |
| `filled` | `Boolean` | `false` | A stronger ground without a line, for a button in a dialog or sheet. |

### HeaderFade

The top of a page that fades under its `FloatingHeader`. Put it over the list, in the same `Box`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `shown` | `() -> Float` | required | How strong it is, 0 to 1; the same as that of the header. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
