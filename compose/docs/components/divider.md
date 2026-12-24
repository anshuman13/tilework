---
title: Divider
group: Layout
summary: A thin line between two things.
names: [Divider, Hairline, VerticalDivider]
related: [section, card]
since: 0.1.0
---

## When to use

- `Hairline` between the rows of a list.
- `Divider` between two parts of a page.
- `VerticalDivider` between two facts on one line.

## When not to use

- When space alone keeps two things apart, leave the line out.
- For a group of rows with a name, use a [`SectionHeader`](section.md).

## Example

<!-- code: DividerSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Text("Above")
    Divider()
    Text("Below")
}
```
<!-- end -->

## Variants

!["12 notes" and "3 shared" with a line between them](images/divider-between-two-things-light.png)

The row around a `VerticalDivider` needs a height, such as `IntrinsicSize.Min`.

<!-- code: VerticalDividerSample -->
```kotlin
Row(Modifier.height(IntrinsicSize.Min), horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Text("Left")
    VerticalDivider()
    Text("Right")
}
```
<!-- end -->

### Across

With `lead` a `Hairline` starts after the leading icon of the rows, in line with their text.

![A line over the full width](images/divider-across-light.png)

## Do and don't

- Do use the same kind of line for the same kind of list.
- Don't put a line above the first row or under the last.

## Accessibility

- TalkBack skips lines. Use a `Heading` or a `SectionHeader` for parts that people should find.

## API

### Divider

A line across the full width; use `Hairline` between the rows of a list.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `color` | `Color` | `palette.border` | The colour of the line. |
| `thickness` | `Dp` | `Tokens.hairline` | How thick the line is. |

### Hairline

The line between two rows; `lead` starts it after the leading icon.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `lead` | `Boolean` | `false` | Starts the line after the leading icon of the rows. |

### VerticalDivider

A line between two things side by side; the row around it needs a height, such as `IntrinsicSize.Min`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `color` | `Color` | `palette.border` | The colour of the line. |
