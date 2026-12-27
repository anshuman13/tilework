---
title: Menu
group: Overlays
summary: A short list of actions or choices at the element it opens from.
names: [Menu, MenuItem, MenuLabel, MenuSeparator, MenuEntries, MenuEntry, MoreButton]
related: [sheet, select, popover]
since: 0.1.0
---

## When to use

- For the actions of a row or a page that do not fit beside it. `MoreButton` brings the three dots.
- For a small choice about the page, such as how a list is sorted.

## When not to use

- For a choice in a form, use a [select](select.md).
- For more than about eight items, use a [sheet](sheet.md).
- For text or controls, use a [popover](popover.md).

## Example

![A sort button with its open menu: Name with a check, Date and a red Delete all](images/menu-example-light.png)

<!-- code: MenuSample -->
```kotlin
var open by remember { mutableStateOf(true) }
Box {
    IconBtn("sort-precedence", label = "Sort", onClick = { open = true })
    Menu(open, onDismiss = { open = false }) {
        MenuLabel("Sort by")
        MenuItem("Name", "text-size", onClick = { open = false }, checked = true)
        MenuItem("Date", "calendar", onClick = { open = false })
        MenuSeparator()
        MenuItem("Delete all", "trash", onClick = { open = false }, danger = true)
    }
}
```
<!-- end -->

## Variants

### In a row

For the actions of one row. `MoreButton` brings the three dots and opens the menu. A `ListRow` also takes its actions in `menu`, and then opens it on a long press as well.

![The open menu of a note: Rename, Share and a red Delete](images/menu-in-a-row-light.png)

<!-- code: MoreButtonSample -->
```kotlin
ListRow("Garden plan", "Changed today", trailing = {
    MoreButton(label = "More for Garden plan") { dismiss ->
        MenuItem("Rename", "edit", onClick = dismiss)
        MenuItem("Share", "share", onClick = dismiss)
        MenuItem("Delete", "trash", onClick = dismiss, danger = true)
    }
})
```
<!-- end -->

### Behind More

For a list of actions that can get long. `MenuEntries` shows six lines at most, so the menu stays on the screen, and puts the rest behind More.

![Four actions and More above a line, and Delete below it](images/menu-behind-more-light.png)

<!-- code: MenuEntriesSample -->
```kotlin
val names = listOf("Rename", "Share", "Copy", "Move", "Print", "Archive", "Export")
ListRow("Garden plan", "Changed today", trailing = {
    MoreButton { dismiss ->
        val delete = MenuEntry("Delete", danger = true, onClick = {})
        MenuEntries(names.map { MenuEntry(it, onClick = {}) } + delete, dismiss)
    }
})
```
<!-- end -->

## Do and don't

- Do put the most used action first and the ones that delete last, after a `MenuSeparator`.
- Do close the menu in every `MenuItem`. `MenuEntries` does it for you.
- Do give every item an icon, or none of them.
- Don't show an item that never works here. Turn off only what works at another time.

## Accessibility

- The dots are read as "More". Pass a `label` when a page has several: "More for Garden plan".
- Items are at least 48dp high.
- Red alone does not say that something is deleted. The word does.
- An item that is `checked` is read as chosen.
- A long item wraps.

## API

### Menu

A menu at the element it opens from; fill it with `MenuItem`, `MenuLabel` and `MenuSeparator`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `expanded` | `Boolean` | required | Whether it is open. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `keepKeyboard` | `Boolean` | `false` | Leaves the keyboard open, for a menu that belongs to a text field. |
| `round` | `Boolean` | `false` | Rounder corners and lower lines, for the menu of a round button. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |

### MenuItem

One action or pick in a `Menu`; `danger` is for an action that deletes.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The action or the choice. |
| `icon` | `String` | required | The name of an icon before the text; empty for none. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `danger` | `Boolean` | `false` | The colour of an action that deletes. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `checked` | `Boolean` | `false` | Shows a check mark in place of the icon. |
| `value` | `String` | `""` | A muted word at the end, such as the current setting. |
| `opens` | `Boolean` | `false` | Shows an arrow at the end in a round menu: it opens more choices. |

### MenuLabel

The heading of a group in a `Menu`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### MenuSeparator

The line between two groups in a `Menu`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### MenuEntries

The items of a `Menu` from a list, the most used first. At most six show: the rest is behind More, and what deletes is last after a line.

| Name | Type | Default | What it does |
|---|---|---|---|
| `entries` | `List<MenuEntry>` | required | The items. |
| `dismiss` | `() -> Unit` | required | Closes the menu. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### MenuEntry

One line of `MenuEntries`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The action or the choice. |
| `icon` | `String` | `""` | The name of an icon before the text; empty for none. |
| `danger` | `Boolean` | `false` | An action that deletes: red, and last after a line. |
| `enabled` | `Boolean` | `true` | Off when false. |
| `value` | `String` | `""` | A muted word at the end, such as the current setting. |
| `stays` | `Boolean` | `false` | Leaves the menu open, for an entry that shows others in its place. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |

### MoreButton

The three dots that open a `Menu` with the actions of a row or a page.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `label` | `String` | `LocalStrings.current.more` | What TalkBack reads for the button. |
| `expanded` | `MutableState<Boolean>` | `remember { mutableStateOf(false) }` | Whether the menu is open, for opening it from somewhere else too. |
| `icon` | `String` | `"kebab-vertical"` | The name of the icon, when three dots do not fit. |
| `content` | `@Composable ColumnScope.(dismiss: () -> Unit) -> Unit` | required | The items of the menu; call `dismiss` in each. |
