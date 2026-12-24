---
title: Meter
group: Content
summary: A value against its limit.
names: [Meter]
related: [progress, stat-tile]
since: 0.1.0
---

## When to use

- For something that fills up: storage, a budget, a quota.

## When not to use

- For a task that moves to its end, use a [progress bar](progress.md).
- For a number without a limit, use a [stat tile](stat-tile.md).

## Example

![Storage at 82%, 8.2 of 10 GB](images/meter-example-light.png)

<!-- code: MeterSample -->
```kotlin
Meter("Storage", value = 82.0, amount = "8.2 of 10 GB")
```
<!-- end -->

## States

From top to bottom: below the limit, near it, and over it. The bar takes the warning colour at 90% of the `limit`, and `near` moves that point. At the limit it takes the error colour. The small line on the second bar is the `mark`: where the value should be by now.

![A meter at 42%, one near its limit with a mark, and one over it](images/meter-below-near-and-at-the-limit-light.png)

## Do and don't

- Do say the real amounts in `amount` or `meta`: "4.2 of 10 GB".
- Do use `mark` for where the value should be by now.
- Don't use it for something that is good when it is full. It turns red.

## Accessibility

- TalkBack reads the label, the amount and `meta` as one.
- The colour is not read, so say in `meta` what to do at the limit.
- The `mark` is not read. Say in `meta` where the value should be by now.

## API

### Meter

A value against a limit; it turns to the warning colour at `near` and to the error colour at the limit.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | What is measured. |
| `value` | `Double` | required | The value now. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `limit` | `Double` | `100.0` | The value of a full bar. |
| `amount` | `String?` | `null` | The text at the end; the percentage by default. |
| `meta` | `String?` | `null` | A muted line under the bar. |
| `mark` | `Double?` | `null` | A value to mark on the bar, such as where it should be by now. |
| `near` | `Double` | `METER_NEAR` | The share of `limit` from which it warns. |
