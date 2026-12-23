---
title: Section
group: Layout
summary: The name over a group of rows.
names: [SectionHeader]
related: [card, list-row, accordion]
since: 0.1.0
---

## When to use

- To split a long list into groups with a name, such as Today and This week.
- With `onToggle` for a group that people may want to fold away.

## When not to use

- For the title of a page, use a [`PageHeader`](page-header.md).
- For a title in a text, use a [`Heading`](text.md).
- For one text that opens, use an [`Accordion`](accordion.md).

## Example

<!-- code: SectionHeaderSample -->
```kotlin
var open by remember { mutableStateOf(true) }
Column {
    SectionHeader("Done", count = "1", open = open, onToggle = { open = !open })
    if (open) Group { ListRow("Paint for the hall", strike = true) }
}
```
<!-- end -->

## Variants

![A plain header, one with a count and one with an icon and an add button](images/section-plain-with-a-count-with-an-action-light.png)

### Folding and capitals

![An open and a closed group, and a header in capitals](images/section-folding-capitals-light.png)

A tap folds the group away.

## Do and don't

- Do leave out a group that has no rows.
- Do keep the count when a group is folded. It says what is hidden.
- Don't put a header over the only group of a page.

## Accessibility

- The whole header folds the group, not only the arrow, and is at least 48dp high.
- People who use TalkBack can jump from one to the next, as with a `Heading`.
- TalkBack offers to expand or collapse a group that folds.
- A long name wraps.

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
| `action` | `(@Composable RowScope.() -> Unit)?` | `null` | Buttons at the end. |
