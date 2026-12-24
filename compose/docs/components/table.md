---
title: Table
group: Content
summary: Short values in rows and columns.
names: [Table, TableColumn, ColumnAlign]
related: [key-value-list, list-row, charts]
since: 0.1.0
---

## When to use

- To compare a few things by two to four short values.

## When not to use

- For rows that open something, use a [list row](list-row.md).
- For the facts of one thing, use a [key-value list](key-value-list.md).
- For more columns than fit on a phone, show the most important ones and the rest on a page of its own.

## Example

`weight` shares the width between the columns.

![Three kinds of seed with their bed and the number of packs](images/table-example-light.png)

<!-- code: TableSample -->
```kotlin
Table(
    columns = listOf(
        TableColumn("Seed", weight = 2f),
        TableColumn("Bed"),
        TableColumn("Packs", align = ColumnAlign.End)
    ),
    rows = listOf(
        listOf("Beans", "A", "3"),
        listOf("Sweet pea", "B", "12"),
        listOf("Kale", "A", "1")
    )
)
```
<!-- end -->

## States

### Empty

The headers stay, with one line under them. Write it in `empty`.

![The headers with "Nothing planted" under them](images/table-empty-light.png)

## Do and don't

- Do align numbers at the end, with `ColumnAlign.End`.
- Do write the unit in the header.
- Don't leave a cell empty when the value is not known. Write "Unknown".

## Accessibility

- TalkBack reads cell by cell, from left to right. Keep the text clear without its header.
- Cells wrap when the text of the phone grows, and a column is never less wide than its longest word while all fit.

## API

### Table

Short text in rows and columns; `empty` shows when there are no rows.

| Name | Type | Default | What it does |
|---|---|---|---|
| `columns` | `List<TableColumn>` | required | The header, width and alignment of each column. |
| `rows` | `List<List<String>>` | required | The cells of each row, in the order of `columns`. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `empty` | `String?` | `null` | The text that shows when there are no rows. |

### TableColumn

The header, share of the width and alignment of one `Table` column.

| Name | Type | Default | What it does |
|---|---|---|---|
| `header` | `String` | required | The name above the column. |
| `weight` | `Float` | `1f` | The share of the width, compared with the other columns. |
| `align` | `ColumnAlign` | `ColumnAlign.Start` | Where the text sits in the column. |

### ColumnAlign

Where the text of a `Table` column sits; `End` for numbers.

Values: `Start`, `End`, `Center`.
