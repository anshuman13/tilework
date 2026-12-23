---
title: Page header
group: Navigation
summary: The top of a page: its name, the way back and up to two actions.
names: [PageHeader, CloseHeader]
related: [app-scaffold, icon-button, menu, side-drawer]
since: 0.1.0
---

## When to use

- At the top of every page, once.
- With `onBack` on a page that was opened, and with `onMenu` on one that has a `SideDrawer`.

## When not to use

- For the name of a group of rows, use a [`SectionHeader`](section.md).
- For a title inside a text, use a [`Heading`](text.md).
- A [`Sheet`](sheet.md) and a [`FormSheet`](form-sheet.md) bring their own title.

## Example

<!-- code: PageHeaderSample -->
```kotlin
PageHeader("Garden plan", onBack = {}) {
    IconBtn("share", label = "Share", onClick = {})
}
```
<!-- end -->

## Variants

![A header with a back arrow, a line under the title and two actions](images/page-header-opened-page-light.png)

### Main page

![A header with a menu button, the title Notes and a search button](images/page-header-top-page-light.png)

A menu button takes the place of the arrow.

### With a cross

![Two headers with a cross: one with "1 of 8" and a share button, one with a title](images/page-header-a-count-a-title-light.png)

For a page that covers everything, such as a picture.

A `CloseHeader` is closed again with its cross.

<!-- code: CloseHeaderSample -->
```kotlin
CloseHeader("1 of 8", onClose = {}) { IconBtn("share", "Share", onClick = {}) }
```
<!-- end -->

## States

![A header whose title takes two lines](images/page-header-long-title-light.png)

Two lines at most. A tap shows the rest.

## Do and don't

- Do show two icon buttons at most, and put the rest in a `MoreButton`.
- Do use the name of the thing as the title: "Garden plan", not "Note".
- Don't repeat the name of the app on every page.

## Accessibility

- The buttons are read as "Back" and "Menu". The words are fields of `Strings`.
- The title is a heading for TalkBack. In a `CloseHeader` it is one only with `title`.
- The header grows with the text size of the phone.
- TalkBack reads all of a title that is cut, and says that a tap shows it.

## API

### PageHeader

The top of a page: `onBack` on a page that was opened, `onMenu` on one that has a side list. A long title shows two lines and opens on tap; `actions` are icon buttons at the end.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the page. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onBack` | `(() -> Unit)?` | `null` | Shows a back arrow, and runs after a tap on it. |
| `subtitle` | `(@Composable () -> Unit)?` | `null` | A muted line under the title. |
| `onMenu` | `(() -> Unit)?` | `null` | Shows a menu button, and runs after a tap on it; `onBack` goes first. |
| `trailing` | `String?` | `null` | A muted word after the title. |
| `actions` | `@Composable RowScope.() -> Unit` | `{ }` | Icon buttons at the end, two at most. |

### CloseHeader

The top of a page that covers everything, such as a picture or a step: a cross, a short text in the middle and at most one action.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | A short text such as "1 of 8", or the name of the page with `title`. |
| `onClose` | `() -> Unit` | required | Runs after a tap on the cross. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `title` | `Boolean` | `false` | Shows the text as the title of the page, beside the cross. |
| `action` | `(@Composable () -> Unit)?` | `null` | One icon button. |
