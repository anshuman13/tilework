---
title: Action bar
group: Actions
summary: What can be done with the rows that are chosen.
names: [ActionBar]
related: [swipe-row, checkbox, list-row]
since: 0.4.0
---

## When to use

- In a list where people choose several rows and do one thing with all of them.

## When not to use

- For one row, use a [swipe](swipe-row.md) or the menu of the [row](list-row.md).
- For the main action of a page, use a [floating button](fab.md).

## Example

![Three photos of which two are ticked, and a bar with 2 chosen, Move and Archive](images/action-bar-example-light.png)

<!-- code: ActionBarSample -->
```kotlin
var chosen by remember { mutableStateOf(setOf("Harbour", "Opera")) }
Column {
    listOf("Harbour", "Opera", "Museum").forEach { name ->
        ListRow(name, leading = { TickMark(name in chosen) }, onClick = {
            chosen = if (name in chosen) chosen - name else chosen + name
        })
    }
    ActionBar(chosen.size, onNone = { chosen = emptySet() }) {
        IconBtn("folder", label = "Move", onClick = {})
        Button("Archive", onClick = {}, variant = ButtonVariant.Filled)
    }
}
```
<!-- end -->

## Do and don't

- Do start the choosing with a long press on a row, and show the bar from the first one.
- Do hide the bar with the main pages meanwhile.
- Do leave room under the list, so the bar covers no row.
- Don't put more than three actions in it. The rest goes in a `MoreButton`.

## Accessibility

- TalkBack says how many are chosen each time that changes.
- Back ends the choosing, as the button at the start does.

## API

### ActionBar

What can be done with the rows that are chosen, in a bar that floats over the foot of their list. It takes the place of a `NavBar` or `FloatingBar` meanwhile. Back chooses none.

| Name | Type | Default | What it does |
|---|---|---|---|
| `count` | `Int` | required | How many rows are chosen. It shows nothing for 0. |
| `onNone` | `() -> Unit` | required | Ends the choosing. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `actions` | `@Composable RowScope.() -> Unit` | required | The actions: `IconBtn`s, and a `Button` for the main one. |
