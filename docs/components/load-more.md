---
title: Load more
group: Content
summary: The end of a list that has more rows.
names: [LoadMore, ShowAll, MoreRow]
related: [list-row, spinner, error-state]
since: 0.1.0
---

## When to use

- `LoadMore` at the end of a list whose next rows have to be fetched.
- `ShowAll` under a group that shows only its first rows.

## When not to use

- For a list that is on the phone as a whole, show all of it in a `LazyColumn`.
- When the first rows could not be read, use an [`ErrorState`](error-state.md).

## Example

<!-- code: LoadMoreSample -->
```kotlin
var count by remember { mutableIntStateOf(2) }
Column {
    repeat(count) { ListRow("Note ${it + 1}") }
    LoadMore(onClick = { count += 2 })
}
```
<!-- end -->

## Variants

### Show all

![The lines "Show all 24" and "Show 5 more"](images/load-more-a-shortened-list-light.png)

Opens the rest of a shortened list.

<!-- code: ShowAllSample -->
```kotlin
val notes = List(12) { "Note ${it + 1}" }
var all by remember { mutableStateOf(false) }
Column {
    (if (all) notes else notes.take(2)).forEach { ListRow(it) }
    if (!all) ShowAll(notes.size, onClick = { all = true })
}
```
<!-- end -->

`MoreRow` is the same line with words of your own.

<!-- code: MoreRowSample -->
```kotlin
var open by remember { mutableStateOf(false) }
val steps = listOf("Dig", "Plant", "Water", "Wait")
Column {
    steps.take(if (open) steps.size else 2).forEach { ListRow(it) }
    if (!open) MoreRow("Show 2 more", onClick = { open = true })
}
```
<!-- end -->

## States

![The button Load more, the spinner while it loads, and an error with a button to try again](images/load-more-the-end-of-a-list-light.png)

## Do and don't

- Do keep the rows that are there when the next ones fail.
- Do take `LoadMore` away when there is nothing left.
- Don't move people back to the top after loading.

## Accessibility

- The spinner is read as "Loading".
- `LoadMore` waits for a tap. People who use TalkBack can reach what comes after the list.
- A long error wraps above the button.

## API

### LoadMore

The end of a list that has more rows: a button, a spinner while `loading`, or the `error` with a way to retry.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onClick` | `() -> Unit` | required | Runs after a tap on the button, also to try again. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `loading` | `Boolean` | `false` | Shows a spinner in place of the button. |
| `error` | `String?` | `null` | What went wrong, above a button to try again. |

### ShowAll

The line under a shortened list that shows all `n` rows.

| Name | Type | Default | What it does |
|---|---|---|---|
| `n` | `Int` | required | How many rows there are. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `start` | `Dp` | `Tokens.listPad` | Where its text begins, to stay in line with the rows. |

### MoreRow

A muted line that shows more of what is above it, in words of your own; `ShowAll` has its words ready.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | What a tap shows, such as "Show 5 more". |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `start` | `Dp` | `Tokens.listPad` | Where its text begins, to stay in line with the rows. |
| `wide` | `Boolean` | `true` | Takes the full width; false is only as wide as the text. |
