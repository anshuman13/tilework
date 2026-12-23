---
title: Key-value list
group: Marks and content
summary: Facts about one thing, with the name at the start and the value at the end.
names: [KeyValueList, KeyValueItem, KeyValueTone]
related: [table, list-row, stat-tile]
since: 0.1.0
---

## When to use

- For the details of one thing, such as an order or a file.

## When not to use

- For several things with the same facts, use a [`Table`](table.md).
- For facts that open or change something, use a [`SettingsRow`](list-row.md).

## Example

<!-- code: KeyValueListSample -->
```kotlin
KeyValueList(listOf(KeyValueItem("Leaves", "9:12"), KeyValueItem("Seats", "41 and 42")))
```
<!-- end -->

## Variants

![Five facts, with a gain, a loss, a muted value and a long address](images/key-value-list-facts-light.png)

A long value wraps and leaves a third of the row to its name.

## Do and don't

- Do put the facts people look for first.
- Do leave out a fact that has no value, or write "None" in the muted tone.
- Don't end the names with a colon.

## Accessibility

- Each row is read as one: name, value.

## API

### KeyValueList

Facts about one thing, with the label at the start and the value at the end.

| Name | Type | Default | What it does |
|---|---|---|---|
| `items` | `List<KeyValueItem>` | required | The facts, in the order they show. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### KeyValueItem

One row of a `KeyValueList`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the fact, at the start of the row. |
| `value` | `String` | required | The fact, at the end of the row. |
| `tone` | `KeyValueTone?` | `null` | The colour of the value; null for the usual one. |
| `label` | `String,` | `none` | The name of the fact, at the start of the row. |
| `value` | `String,` | `none` | The fact, at the end of the row. |
| `tone` | `KeyValueTone? = null` | `none` | The colour of the value; null for the usual one. |

### KeyValueTone

The colour of a value in a `KeyValueList`.

Values: `Gain`, `Loss`, `Muted`.
