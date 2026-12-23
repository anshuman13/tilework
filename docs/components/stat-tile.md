---
title: Stat tile
group: Content
summary: One number with its name and its change.
names: [StatTile, StatChange, StatTone, statChange]
related: [meter, key-value-list, charts]
since: 0.1.0
---

## When to use

- For the one to four numbers people open a page for.

## When not to use

- For a value against a limit, use a [`Meter`](meter.md).
- For a list of facts, use a [`KeyValueList`](key-value-list.md).
- For values over time, use a [`LineChart`](charts.md).

## Example

<!-- code: StatTileSample -->
```kotlin
StatTile("Steps", "8,420", change = statChange(value = 8420.0, base = 7600.0), note = "since last week")
```
<!-- end -->

## Variants

![Four tiles: a gain, a loss, a note and a coloured number](images/stat-tile-changes-light.png)

`statChange` works out the change in percent and its tone. `tone` colours the number itself, for a balance that is a gain or a loss.

## States

- Without an earlier number `statChange` is empty, and the tile shows no change.

## Do and don't

- Do say what the change is compared with, in `note` or near the tiles.
- Do write the unit with the number: "6 h 10 min".
- Do make the `StatChange` yourself when less is better, such as a bill.
- Don't colour a change that is neither good nor bad.

## Accessibility

- A tile is read as one: name, number, change.
- A change has its sign, so it does not depend on the colour.
- A long number, change or note wraps.

## API

### StatTile

One number with its label and the change that explains it; `tone` colours the number itself when it is a gain or loss.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | What the number counts. |
| `value` | `String` | required | The number, as text with its unit. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `change` | `StatChange?` | `null` | The change below it, from `statChange`. |
| `note` | `String?` | `null` | A muted text beside the change. |
| `tone` | `StatTone?` | `null` | Colours the number itself. |

### StatChange

A change as text with its sign, made by `statChange`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The change with its sign, such as "+3.2%". |
| `tone` | `StatTone` | required | How the change reads, which sets its colour. |

### StatTone

How a change reads: a gain, a loss, none, or unknown.

Values: `Gain`, `Loss`, `Flat`, `None`.

### statChange

The change from `base` to `value` in percent, for a `StatTile`; empty when there is no base.

```kotlin
fun statChange(value: Double, base: Double?): StatChange
```
