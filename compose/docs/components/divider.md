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
- For a group of rows with a name, use a [section header](section.md).

## Example

![A line between two parts of a trip](images/divider-example-light.png)

<!-- code: DividerSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp6)) {
    Text("Leaves Oslo at 9:12 and is at the coast at 12:40.")
    Divider()
    Text("Seats 41 and 42, by the window.")
}
```
<!-- end -->

## Variants

### Between rows

For the rows of a list. With `lead` a `Hairline` starts after the icons, in line with the text.

![Two rows with icons and a line that starts at their text](images/divider-between-rows-light.png)

<!-- code: HairlineSample -->
```kotlin
Column {
    ListRow("Garden plan", leading = { TileworkIcon("note") }, onClick = {})
    Hairline(lead = true)
    ListRow("Shopping", leading = { TileworkIcon("checklist") }, onClick = {})
}
```
<!-- end -->

### Upright

For two facts on one line. The row around a `VerticalDivider` needs a height, such as `IntrinsicSize.Min`.

!["12 notes" and "3 shared" with a line between them](images/divider-upright-light.png)

<!-- code: VerticalDividerSample -->
```kotlin
Row(
    Modifier.height(IntrinsicSize.Min),
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp6)
) {
    Text("12 notes")
    VerticalDivider()
    Text("3 shared")
}
```
<!-- end -->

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
