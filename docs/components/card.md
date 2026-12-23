---
title: Card
group: Layout
summary: A surface for things that belong together.
names: [Card, Panel, Group, lazyGroup, groupSlice, LocalFlatGroups]
related: [list-row, section, divider]
since: 0.1.0
---

## When to use

- `Group` around a few rows that belong together, and `lazyGroup` for the same in a long list.
- `Panel` around text and controls that are not rows.
- `Card` for a thing that opens or is picked as a whole.

## When not to use

- For a list where every row is the same kind, plain rows on the page are easier to read.
- For a message, use a [`Banner`](banner.md).

## Example

<!-- code: CardSample -->
```kotlin
var chosen by remember { mutableStateOf(true) }
Card(onClick = { chosen = !chosen }, selected = chosen) {
    Heading("Weekend trip", role = HeadingRole.Headline)
    Text("Two nights by the sea", role = TextRole.Meta)
}
```
<!-- end -->

## Variants

### Rows

![Two rows in one card with a line between them](images/card-a-few-rows-light.png)

A few rows that belong together.

<!-- code: GroupSample -->
```kotlin
Column {
    SectionHeader("Garden", count = "2")
    Group {
        ListRow("Seeds to order", onClick = {})
        Hairline()
        ListRow("Bird box", onClick = {})
    }
}
```
<!-- end -->

### Text and controls

![A card with an outline around a text](images/card-panel-light.png)

For what is not a row.

<!-- code: PanelSample -->
```kotlin
Panel {
    Heading("This week", role = HeadingRole.Headline)
    Text("Three notes, all in the garden.")
}
```
<!-- end -->

### Long list

![Three weekdays as one card in a list](images/card-a-lazy-list-light.png)

Looks like one card, and only draws what shows.

<!-- code: LazyGroupSample -->
```kotlin
val notes = List(20) { "Note ${it + 1}" }
LazyColumn(Modifier.height(Tokens.scrollTall)) {
    item { SectionHeader("Notes", count = "${notes.size}") }
    lazyGroup(notes, key = { it }) { note -> ListRow(note, onClick = {}) }
}
```
<!-- end -->

### Flat

![The same rows without a card](images/card-flat-light.png)

The same rows without a card.

Provide `LocalFlatGroups` with true on a page where groups should lie flat.

## States

![A plain card, a chosen one and one that is off](images/card-card-plain-chosen-off-light.png)

## Do and don't

- Do put a `Hairline` between the rows of a `Group`.
- Don't place a card in a card.
- Don't put buttons in a `Card`. It is one button as a whole.

## Accessibility

- A `Card` is read as one button, and TalkBack says whether it is selected.
- A `Group` and a `Panel` are not read as one. Each row or text in them is.

## API

### Card

A `Panel` that opens or picks something as a whole; do not put other buttons in it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `selected` | `Boolean` | `false` | Shows it as chosen. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |

### Panel

A card with an outline and padding for content that is not a list of rows.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |

### Group

A card around a few rows that belong together; use `lazyGroup` for a long list.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | The rows, with a `Hairline` between them. |

### lazyGroup

A `Group` card for a long list, with a `Hairline` between the rows.

```kotlin
fun <T> LazyListScope.lazyGroup(rows: List<T>, key: (T) -> Any, lead: Boolean = false, row: @Composable (T) -> Unit)
```

### groupSlice

Makes one item of a lazy list a slice of a `Group` card; `lazyGroup` does this for you.

```kotlin
fun Modifier.groupSlice(first: Boolean, last: Boolean): Modifier
```

### LocalFlatGroups

Provide true on a page where every `Group` lies flat on the page, without a card.

```kotlin
val LocalFlatGroups: ProvidableCompositionLocal<Boolean>
```
