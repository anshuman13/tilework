---
title: Chip
group: Input
summary: A small choice or fact in a row of its kind.
names: [Chip, ChipRow, ChipTone, dashedBorder]
related: [tag, segmented-control, combobox]
since: 0.1.0
---

## When to use

- To filter a list, with one chip for each filter in a `ChipRow`.
- To show a fact that a tap changes, such as a date on a task.
- To show picks that can be taken away again.

## When not to use

- For a word that only informs, use a [tag](tag.md).
- To switch between two to four views of the same thing, use a [segmented control](segmented-control.md).
- For an action, use a [button](button.md).

## Example

![Home, Garden and Trips, with Garden chosen](images/chip-example-light.png)

<!-- code: ChipRowSample -->
```kotlin
var chosen by remember { mutableStateOf("Garden") }
ChipRow {
    listOf("Home", "Garden", "Trips").forEach { name ->
        Chip(name, onClick = { chosen = name }, on = name == chosen)
    }
}
```
<!-- end -->

## Variants

### Many

A row that does not fit scrolls sideways and fades at the edge. A `ChipRow` does this by itself.

![Five filters that run over the edge of the screen](images/chip-filters-light.png)

### Facts

For a date or another value that a tap changes. `late` and `warn` colour the text, and `quiet` gives a value that is not set a dashed outline. With `onClick` set to null the chip only shows something.

![Yesterday in red, Today in the warning colour and No date with a dashed outline](images/chip-facts-light.png)

<!-- code: ChipFactsSample -->
```kotlin
ChipRow {
    Chip("Yesterday", onClick = {}, icon = "calendar", late = true)
    Chip("Today", onClick = {}, icon = "calendar", warn = true)
    Chip("No date", onClick = {}, icon = "calendar", quiet = true)
}
```
<!-- end -->

### Kinds

A dot tells two kinds apart, such as two notebooks. Set its colour with `tone`.

![Home with a blue dot and Garden with a violet one](images/chip-kinds-light.png)

<!-- code: ChipToneSample -->
```kotlin
ChipRow {
    Chip("Home", onClick = {}, tone = ChipTone.Blue)
    Chip("Garden", onClick = {}, tone = ChipTone.Violet)
}
```
<!-- end -->

### To take away

For picks that can be removed again. `trailingIcon` stands after the text, and a tap on it is a tap on the chip.

![Noor and Sam, each with a cross](images/chip-to-take-away-light.png)

<!-- code: ChipRemoveSample -->
```kotlin
var people by remember { mutableStateOf(listOf("Noor", "Sam")) }
ChipRow {
    people.forEach { name ->
        Chip(
            name,
            onClick = { people = people - name },
            on = true,
            trailingIcon = "close",
            trailingLabel = "Remove $name"
        )
    }
}
```
<!-- end -->

## States

- A chosen one has the accent colour in its text, fill and outline.
- It cannot be turned off. Leave out a filter that finds nothing.

## Do and don't

- Do let the chips scroll away with the list.
- Do keep the text to one or two words.
- Don't mix filters and actions in one row.

## Accessibility

- The colour of `late` and `warn` is not read. The text has to say it: "Yesterday".
- TalkBack says that a chip with a tap is a button, and that one that is `on` is chosen.
- Give `trailingIcon` a `trailingLabel`, such as "Remove Alex".
- A chip is drawn 32dp high, more with a larger text, and can be tapped on 48dp.
- The text stays on one line, and is cut when it is wider than the place it stands in.

## API

### Chip

A small choice or fact, such as a filter; put several in a `ChipRow`. `on` is the chosen one, `late` and `warn` colour the text, and `quiet` gives the dashed outline of a value that is not set.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `onClick` | `(() -> Unit)?` | required | Runs after a tap; null for a fact that cannot be tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `on` | `Boolean` | `false` | Shows it as chosen. |
| `late` | `Boolean` | `false` | Colours the text as something that is too late. |
| `warn` | `Boolean` | `false` | Colours the text as something that needs a look. |
| `tone` | `ChipTone` | `ChipTone.Default` | A dot before the text, to tell two kinds apart. |
| `quiet` | `Boolean` | `false` | A dashed outline, for a value that is not set. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
| `trailingIcon` | `String?` | `null` | The name of an icon after the text. |
| `trailingLabel` | `String?` | `null` | What TalkBack reads for that icon. |

### ChipRow

A line of chips that scrolls sideways when they do not fit.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable RowScope.() -> Unit` | required | The chips. |

### ChipTone

The dot at the start of a `Chip`, to tell two kinds apart; `Default` has none.

Values: `Default`, `Blue`, `Violet`.

### dashedBorder

A dashed outline, for a place that is still empty.

```kotlin
fun Modifier.dashedBorder(width: Dp, color: Color, radius: Dp): Modifier
```
