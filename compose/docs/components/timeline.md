---
title: Timeline
group: Content
summary: What happened, in the order of time.
names: [TimelineRow, RailRow, railRowH]
related: [list-row, status-dot]
since: 0.1.0
---

## When to use

- `TimelineRow` for events with a time, such as a day or a delivery.
- `RailRow` for the steps of something that runs, close under each other.

## When not to use

- When the order does not matter, use a [list row](list-row.md).
- For how far one task is, use a [progress bar](progress.md).
- For the numbered steps of a task, use [steps](steps.md).

## Example

![A train, a lunch and a walk, each with its time](images/timeline-example-light.png)

<!-- code: TimelineRowSample -->
```kotlin
Column {
    TimelineRow("9:12", "Train leaves", icon = "rocket")
    TimelineRow("12:40", "Lunch by the sea", meta = "Table for four")
    TimelineRow("15:00", "Walk to the lighthouse", last = true)
}
```
<!-- end -->

## Variants

### Chosen event

For a day where each event opens. Pass `onClick`, and `selected` for the one that is open.

![Three events on a line, with the second one chosen](images/timeline-a-day-light.png)

### Steps

For something that runs, close under each other. A `RailRow` takes any content.

![Three steps: done, running with a ring around its dot, and not started](images/timeline-steps-light.png)

<!-- code: RailRowSample -->
```kotlin
val line = Modifier.height(railRowH).wrapContentHeight()
Column {
    RailRow(palette.ok, ring = null, label = "Done") { Text("Photos copied", line) }
    RailRow(palette.hueSky, ring = palette.hueSky, label = "Running") {
        Text("Making the album", line)
    }
    RailRow(palette.borderStrong, ring = null, label = "Not started") {
        Text("Send it to Noor", line)
    }
}
```
<!-- end -->

## Do and don't

- Do set `last` on the last event, so the line ends.
- Do write times the same way in all rows.
- Do keep the time as short as "09:30". A longer one is cut.
- Don't mix old to new and new to old in one app.

## Accessibility

- An event is read as one: time, title, detail.
- The dot of a `RailRow` is read by its `label`, such as "Running".
- The first line of a `RailRow` is 40dp high, below the 48dp of other rows. Do not make the row itself a button.

## API

### TimelineRow

One event in a list ordered by time; set `last` on the last row to end the line.

| Name | Type | Default | What it does |
|---|---|---|---|
| `time` | `String` | required | When it happened, such as "09:30". |
| `title` | `String` | required | What happened. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `meta` | `String?` | `null` | A muted line under the title. |
| `icon` | `String?` | `null` | The name of an icon on the line; a dot without one. |
| `last` | `Boolean` | `false` | Ends the line, for the last row. |
| `selected` | `Boolean` | `false` | Shows the row as chosen. |
| `onClick` | `(() -> Unit)?` | `null` | Runs after a tap; null when it opens nothing. |

### RailRow

One step of a compact timeline: a dot on a line, with a still `ring` around it while the step runs, then your content.

| Name | Type | Default | What it does |
|---|---|---|---|
| `dot` | `Color` | required | The colour of the dot. |
| `ring` | `Color?` | required | The colour around the dot while the step runs; null for none. |
| `label` | `String` | required | What TalkBack reads for the dot. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What the step did. |

### railRowH

The height of the first line of a `RailRow`. It is below the 48dp touch size because a timeline has many small steps.

```kotlin
val railRowH: Dp
```
