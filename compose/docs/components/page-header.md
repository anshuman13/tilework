---
title: Page header
group: Navigation
summary: The top of a page: its name, the way back and up to two actions.
names: [PageHeader, CloseHeader, PageTitle, LocalMenuDot]
related: [app-scaffold, icon-button, menu, side-drawer]
since: 0.1.0
---

## When to use

- At the top of every page, once.
- With `onBack` on a page that was opened, and with `onMenu` on one that has a `SideDrawer`.

## When not to use

- For the name of a group of rows, use a [section header](section.md).
- For a title inside a text, use a [heading](text.md).
- A [sheet](sheet.md) and a [form sheet](form-sheet.md) bring their own title.

## Example

![An arrow back, the title "Garden plan" and a share button](images/page-header-example-light.png)

<!-- code: PageHeaderSample -->
```kotlin
PageHeader("Garden plan", onBack = {}) {
    IconBtn("share", label = "Share", onClick = {})
}
```
<!-- end -->

## Variants

### Main page

A menu button takes the place of the arrow. Pass `onMenu`.

![A menu button, the title Notes and a search button](images/page-header-main-page-light.png)

<!-- code: PageHeaderMenuSample -->
```kotlin
PageHeader("Notes", onMenu = {}) {
    IconBtn("search", label = "Search", onClick = {})
}
```
<!-- end -->

### Second line

For one fact about the page, such as when it changed. Pass it as `subtitle`.

!["Changed today" under the title "Garden plan"](images/page-header-second-line-light.png)

<!-- code: PageHeaderSubtitleSample -->
```kotlin
PageHeader("Garden plan", onBack = {}, subtitle = { SlotText("Changed today") }) {
    IconBtn("edit", label = "Edit", onClick = {})
}
```
<!-- end -->

### With a cross

For a page that covers everything, such as a picture. A `CloseHeader` shows a count, or a title with `title` set to true.

![A cross, "1 of 8" and a share button](images/page-header-with-a-cross-light.png)

<!-- code: CloseHeaderSample -->
```kotlin
CloseHeader("1 of 8", onClose = {}) { IconBtn("share", "Share", onClick = {}) }
```
<!-- end -->

### Title under the bar

For a page that reads as a text. The title scrolls away with it. Give `PageHeader` an empty title and start the page with a `PageTitle`.

!["Garden plan" in a large size](images/page-header-title-under-the-bar-light.png)

<!-- code: PageTitleSample -->
```kotlin
PageTitle("Garden plan")
```
<!-- end -->

## States

A long title takes two lines at most, and a tap shows the rest.

![A header whose title takes two lines](images/page-header-long-title-light.png)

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

### PageTitle

The title of a page whose bar has none: it stands under the bar and scrolls away with the rest.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The title. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### LocalMenuDot

What waits behind the menu of every `PageHeader`, such as "3 need an answer": a dot on the menu button, and TalkBack reads this. Provide it once near the top of the app; null shows no dot.

```kotlin
val LocalMenuDot: ProvidableCompositionLocal<String?>
```
