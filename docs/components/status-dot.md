---
title: Status dot
group: Feedback
summary: The state of a row as a small mark.
names: [StatusDot, DotState, dotWord, StateIcon, RowState, label, WorkArc, rememberBeat]
related: [badge, spinner, list-row]
since: 0.1.0
---

## When to use

- `StatusDot` where a list shows many states and a word on each row would be too much.
- `StateIcon` at the start of a row for work that runs, waits for someone, is done or has failed.
- `WorkArc` for work that goes on for minutes.

## When not to use

- When the state has to be understood at first sight, use a [`Badge`](badge.md) with a word.
- For a short load, use a [`Spinner`](spinner.md).
- When you know how far it is, use [`Progress`](progress.md).

## Example

<!-- code: StatusDotSample -->
```kotlin
ListRow("Backup", state = { StatusDot(DotState.Ok, desc = "Up to date") })
```
<!-- end -->

## Variants

![The eight states of a dot, each with its name](images/status-dot-states-light.png)

### At the start of a row

![Rows with a mark for each state, and one without](images/status-dot-states-and-none-light.png)

A row without a mark keeps its place.

Pass null to a `StateIcon` for that, so the texts of all rows line up.

<!-- code: StateIconSample -->
```kotlin
Column {
    ListRow("Upload photos", leading = { StateIcon(RowState.Running) })
    ListRow("Print tickets", leading = { StateIcon(RowState.Done) })
}
```
<!-- end -->

### Long work

![An open ring that turns](images/status-dot-long-work-light.png)

Turns slowly, for work that takes minutes.

A `WorkArc` can stay on screen for long. For a mark of your own, `rememberBeat` changes once a second.

<!-- code: WorkArcSample -->
```kotlin
ListRow("Upload photos", state = { WorkArc() })
```
<!-- end -->

## Do and don't

- Do explain the state in words where the row opens.
- Don't mark the usual state. A dot on every row says nothing.

## Accessibility

- A `StatusDot` and a `StateIcon` have a word for TalkBack, such as "Running". The words are fields of `Strings`.
- `DotState.Idle` and a `WorkArc` have none. Say it in the row.
- The dots differ only in colour. Use a `Badge` where people have to know the state.
- Set `desc` to null when the row says the same in text.
- Nothing moves when animations are off on the phone.

## API

### StatusDot

A dot for the state of a row where a word would be too much; running and busy dim every other second.

| Name | Type | Default | What it does |
|---|---|---|---|
| `state` | `DotState` | required | What it shows, which sets the colour. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `desc` | `String?` | `dotWord(state)` | What TalkBack reads; null when text beside it says the same. |

### DotState

What a `StatusDot` shows; `Idle` is an empty ring.

Values: `Faint`, `Ok`, `Bad`, `Warn`, `Busy`, `Running`, `Unread`, `Idle`.

### dotWord

The word TalkBack reads for a dot, from `Strings`; null when the dot says nothing.

```kotlin
fun dotWord(state: DotState): String?
```

### StateIcon

The mark of a `RowState` at the start or end of a row; null keeps its place empty, so the rows stay in line.

| Name | Type | Default | What it does |
|---|---|---|---|
| `state` | `RowState?` | required | Where the work stands; null keeps the place empty. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### RowState

Where the work behind a row stands, for `StateIcon`; `Needs` waits for the user.

Values: `Needs`, `Failed`, `Running`, `Done`.

### label

The word for a state, from `Strings`.

```kotlin
fun RowState.label(): String
```

### WorkArc

Work that goes on for an unknown time: an open ring that turns. Only its layer moves, at a low frame rate where the screen has one.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `color` | `Color` | `palette.hueSky` | The colour of the ring. |

### rememberBeat

A number that grows by one each second, for a mark of your own that shows work going on; 0 when motion is off. Read it while drawing (`drawBehind`, `graphicsLayer`), so only the mark is drawn again.

```kotlin
fun rememberBeat(active: Boolean = true): () -> Int
```
