---
title: Section
group: Layout
summary: The name over a group of rows.
names: [SectionHeader, HintLine, WithinPadding, edgePad]
related: [card, list-row, accordion]
since: 0.1.0
---

## When to use

- To split a long list into groups with a name, such as Today and This week.
- With `onToggle` for a group that people may want to fold away.

## When not to use

- For the title of a page, use a [page header](page-header.md).
- For a title in a text, use a [heading](text.md).
- For one text that opens, use an [accordion](accordion.md).

## Example

![This week with a 2, above two tasks](images/section-example-light.png)

<!-- code: SectionHeaderSample -->
```kotlin
Column {
    SectionHeader("This week", count = "2")
    ListRow("Order the seeds", "Before Friday", onClick = {})
    ListRow("Paint the fence", "Two boards left", onClick = {})
}
```
<!-- end -->

## Variants

### With an action

For a group that people add to. Pass an `icon`, and a button as `action`.

![Shared with, a plus at its end, above two people](images/section-with-an-action-light.png)

<!-- code: SectionActionSample -->
```kotlin
Column {
    SectionHeader(
        "Shared with",
        icon = "person",
        action = { IconBtn("add", label = "Add a person", onClick = {}) }
    )
    ListRow("Noor Lind", "Can edit")
    ListRow("Sam Berg", "Can read")
}
```
<!-- end -->

### Folding

For a group that is not always needed. A tap folds it away. Pass `open` and `onToggle`.

![Finished is open with two rows, Archived is closed](images/section-folding-light.png)

<!-- code: SectionFoldSample -->
```kotlin
var open by remember { mutableStateOf(true) }
Column {
    SectionHeader("Finished", count = "2", open = open, onToggle = { open = !open })
    if (open) {
        ListRow("Dig the bed", strike = true)
        ListRow("Paint for the hall", strike = true)
    }
    SectionHeader("Archived", count = "8", open = false, onToggle = {})
}
```
<!-- end -->

### Capitals

For a page where the headers have to stand out from short rows. Set `caps`.

![LATER in small capitals above two rows](images/section-capitals-light.png)

<!-- code: SectionCapsSample -->
```kotlin
Column {
    SectionHeader("Later", caps = true)
    ListRow("Build a bird box", onClick = {})
    ListRow("Plant a pear tree", onClick = {})
}
```
<!-- end -->

### A line of help

For what people should know about the group, or what went wrong there. Put a `HintLine` under it, with `error` for a failure.

![A muted line, and a red one that says the name was not saved](images/section-a-line-of-help-light.png)

<!-- code: HintLineSample -->
```kotlin
Column {
    HintLine("Changes show on your other phone in a minute.")
    HintLine("Could not save the name", error = true)
}
```
<!-- end -->

### In a box

A header has space at its sides. Put `WithinPadding` around it in a box that has its own. `edgePad` is that space, for what you lay out yourself.

![This week above a line of text, both in one box](images/section-in-a-box-light.png)

<!-- code: WithinPaddingSample -->
```kotlin
Panel(Modifier.fillMaxWidth().padding(horizontal = Tokens.listPad)) {
    WithinPadding { SectionHeader("This week") }
    Text("Water the tomatoes")
}
```
<!-- end -->

## Do and don't

- Do leave out a group that has no rows.
- Do keep the count when a group is folded. It says what is hidden.
- Do pass a `menu` for what can be done to the whole group. A long press opens it.
- Don't put a header over the only group of a page.

## Accessibility

- The whole header folds the group, not only the arrow, and is at least 48dp high.
- People who use TalkBack can jump from one to the next, as with a `Heading`.
- TalkBack offers to expand or collapse a group that folds.
- A long name wraps.
- TalkBack reads a `HintLine` with `error` when it comes.

## API

### SectionHeader

The label over a group of rows, with a count and actions; with `onToggle` it folds the group.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the group. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `count` | `String?` | `null` | A number after the name. |
| `open` | `Boolean?` | `null` | Whether the group is open, when it folds. |
| `onToggle` | `(() -> Unit)?` | `null` | Makes the header fold the group, and runs after a tap. |
| `color` | `Color` | `palette.fgMuted` | The colour of the name. |
| `caps` | `Boolean` | `false` | Sets the name in capitals. |
| `icon` | `String?` | `null` | The name of an icon before the name. |
| `menu` | `(@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)?` | `null` | What a long press offers for the whole group; call `dismiss` in each item. |
| `action` | `(@Composable RowScope.() -> Unit)?` | `null` | Buttons at the end. |

### HintLine

A line of help under what it is about, or what went wrong there.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The line; nothing shows while it is empty. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `error` | `Boolean` | `false` | Shows it in the colour of a failure and lets TalkBack read it when it comes. |

### WithinPadding

Put this around parts in a box of your own that already has space at its sides, so a `SectionHeader` in it does not add its own.

| Name | Type | Default | What it does |
|---|---|---|---|
| `content` | `@Composable () -> Unit` | required | What is in the box. |

### edgePad

The space from the side of the page to what stands here: none inside something that has its own, such as a `Sheet`, else `Tokens.listPad`. For what your app lays out itself beside a `SectionHeader`.

```kotlin
val edgePad: Dp @Composable get()
```
