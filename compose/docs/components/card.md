---
title: Card
group: Layout
summary: A surface for things that belong together.
names: [Card, Panel, Group, lazyGroup, groupSlice, LocalFlatGroups, CoverCard, CardGrid]
related: [list-row, section, divider]
since: 0.1.0
---

## When to use

- `Group` around a few rows that belong together, and `lazyGroup` for the same in a long list.
- `Panel` around text and controls that are not rows.
- `Card` for a thing that opens or is picked as a whole.

## When not to use

- For a list where every row is the same kind, plain rows on the page are easier to read.
- For a message, use a [banner](banner.md).

## Example

![Two prices, with Yearly chosen](images/card-example-light.png)

<!-- code: CardSample -->
```kotlin
val prices = listOf("Monthly" to "49 kr each month", "Yearly" to "490 kr each year")
var chosen by remember { mutableStateOf("Yearly") }
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    prices.forEach { (name, price) ->
        Card({ chosen = name }, Modifier.fillMaxWidth(), selected = name == chosen) {
            Heading(name, role = HeadingRole.Headline)
            Text(price, role = TextRole.Meta)
        }
    }
}
```
<!-- end -->

## Variants

### Rows

For a few rows that belong together. Put them in a `Group` with a `Hairline` between them.

![Two rows in one card under the name Garden](images/card-rows-light.png)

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

For what is not a row. A `Panel` cannot be tapped as a whole, so it can hold a button.

![A headline, a line of text and the button Read them](images/card-text-and-controls-light.png)

<!-- code: PanelSample -->
```kotlin
Panel(Modifier.fillMaxWidth()) {
    Heading("This week", role = HeadingRole.Headline)
    Text("Three notes, all in the garden.")
    Button("Read them", onClick = {}, size = ButtonSize.Sm)
}
```
<!-- end -->

### Long list

Looks like one card, and only draws what shows. Use `lazyGroup` in a `LazyColumn`.

![The days of the week as one card that goes on below](images/card-long-list-light.png)

<!-- code: LazyGroupSample -->
```kotlin
val days = listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday")
LazyColumn(Modifier.height(Tokens.scrollMid)) {
    item { SectionHeader("Open hours") }
    lazyGroup(days, key = { it }) { day -> ListRow(day, onClick = {}) }
}
```
<!-- end -->

### Flat

The same rows without a card, for a page that is one list. Provide `LocalFlatGroups` with true around it.

![Two rows on the page with a line between them](images/card-flat-light.png)

### With a picture

For things people know by how they look. A `CoverCard` draws the picture 16 to 10 above the name. `onLongClick` runs on a long press.

![A map above "Trip to the coast" with three dots](images/card-with-a-picture-light.png)

<!-- code: CoverCardSample -->
```kotlin
CoverCard("Trip to the coast", onClick = {}, meta = "4 to 6 July", menu = { dismiss ->
    MenuItem("Rename", "edit", onClick = dismiss)
}) {
    TileworkIcon("map", modifier = Modifier.align(Alignment.Center), size = Tokens.iconXl)
}
```
<!-- end -->

### Grid

One column on a phone, more on a wide screen. Put the cards in a `CardGrid`.

![Bird box and Greenhouse under each other](images/card-grid-light.png)

<!-- code: CardGridSample -->
```kotlin
CardGrid(listOf("Bird box" to "hexagon-half", "Greenhouse" to "hexagon-done")) { (name, icon) ->
    CoverCard(name, onClick = {}) {
        TileworkIcon(icon, modifier = Modifier.align(Alignment.Center), size = Tokens.iconXl)
    }
}
```
<!-- end -->

### Shortened list

Shows the first rows and a line for the rest. Pass a `limit` to `lazyGroup`.

![Monday, Tuesday and "Show 4 more"](images/card-shortened-list-light.png)

<!-- code: LazyGroupLimitSample -->
```kotlin
val days = listOf("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday")
var limit by remember { mutableIntStateOf(2) }
LazyColumn(Modifier.height(Tokens.scrollShort)) {
    lazyGroup(days, key = { it }, limit = limit, onMore = { limit = days.size }) { ListRow(it) }
}
```
<!-- end -->

## States

From top to bottom: plain, chosen and off.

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

A `Group` card for a long list, with a `Hairline` between the rows. With a `limit` the first rows show, and a line under them shows the rest.

```kotlin
fun <T> LazyListScope.lazyGroup(rows: List<T>, key: (T) -> Any, lead: Boolean = false, limit: Int = Int.MAX_VALUE, onMore: () -> Unit = {}, row: @Composable (T) -> Unit)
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

### CoverCard

A card with a picture on top and a name under it, for things people know by how they look, such as trips or drawings. Put several in a `CardGrid`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name. It wraps. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `meta` | `String?` | `null` | A muted line under it. |
| `selected` | `Boolean` | `false` | Shows it as chosen. |
| `menu` | `(@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)?` | `null` | The items behind a `MoreButton` beside the name. |
| `onLongClick` | `(() -> Unit)?` | `null` | Runs on a long press, such as to open a menu of your own. |
| `cover` | `@Composable BoxScope.() -> Unit` | required | The picture, drawn 16 to 10 over the full width. |

### CardGrid

Cards in even columns: one on a phone, and as many as fit on a wider screen.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<T>` | required | What the cards are about. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `card` | `@Composable (T) -> Unit` | required | Draws one card, such as a `CoverCard`. |
