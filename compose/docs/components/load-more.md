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
- When the first rows could not be read, use an [error state](error-state.md).

## Example

![Three notes with the button Load more under them](images/load-more-example-light.png)

<!-- code: LoadMoreSample -->
```kotlin
val notes = listOf("Garden plan", "Shopping", "Trip to the coast", "Bird box", "Bills")
var count by remember { mutableIntStateOf(3) }
Column {
    notes.take(count).forEach { ListRow(it) }
    if (count < notes.size) LoadMore(onClick = { count += 3 })
}
```
<!-- end -->

## Variants

### Show all

Opens the rest of a shortened list that is already on the phone.

![Two notes with "Show all 5" under them](images/load-more-show-all-light.png)

<!-- code: ShowAllSample -->
```kotlin
val notes = listOf("Garden plan", "Shopping", "Trip to the coast", "Bird box", "Bills")
var all by remember { mutableStateOf(false) }
Column {
    (if (all) notes else notes.take(2)).forEach { ListRow(it) }
    if (!all) ShowAll(notes.size, onClick = { all = true })
}
```
<!-- end -->

### Your own words

The same line, for when "Show all" does not fit. Use a `MoreRow`.

![Two steps with "Show 2 more steps" under them](images/load-more-your-own-words-light.png)

<!-- code: MoreRowSample -->
```kotlin
var open by remember { mutableStateOf(false) }
val steps = listOf("Dig the bed", "Plant the beans", "Water them", "Wait")
Column {
    steps.take(if (open) steps.size else 2).forEach { ListRow(it) }
    if (!open) MoreRow("Show 2 more steps", onClick = { open = true })
}
```
<!-- end -->

## States

From top to bottom: ready, loading and failed. Set `loading` or `error`.

![The button Load more, the spinner, and an error with a button to try again](images/load-more-the-end-of-a-list-light.png)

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
| `icon` | `String?` | `null` | The name of an icon before the text, such as an arrow when it leads to a page. |
