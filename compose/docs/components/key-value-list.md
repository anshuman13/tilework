---
title: Key-value list
group: Content
summary: Facts about one thing, with the name at the start and the value at the end.
names: [KeyValueList, KeyValueItem, KeyValueTone]
related: [table, list-row, stat-tile]
since: 0.1.0
---

## When to use

- For the details of one thing, such as an order or a file.

## When not to use

- For several things with the same facts, use a [table](table.md).
- For facts that open or change something, use a [settings row](list-row.md).

## Example

![Leaves, arrives, seats and price of a train ticket](images/key-value-list-example-light.png)

<!-- code: KeyValueListSample -->
```kotlin
KeyValueList(
    listOf(
        KeyValueItem("Leaves", "9:12"),
        KeyValueItem("Arrives", "12:40"),
        KeyValueItem("Seats", "41 and 42"),
        KeyValueItem("Price", "640 kr")
    )
)
```
<!-- end -->

## Variants

### Tones and long values

A gain is green, a loss is red, and "None" is muted. Set the `tone` of the item. A long value wraps and leaves a third of the row to its name, or more when a word needs it.

![Five facts, with a gain, a loss, a muted value and a long address](images/key-value-list-facts-light.png)

## Do and don't

- Do put the facts people look for first.
- Do leave out a fact that has no value, or write "None" in the muted tone.
- Don't end the names with a colon.

## Accessibility

- Each row is read as one: name, value.
- The colour of a gain or a loss is not read. Keep the sign in the value: "-120 kr".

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

### KeyValueTone

The colour of a value in a `KeyValueList`.

Values: `Gain`, `Loss`, `Muted`.
