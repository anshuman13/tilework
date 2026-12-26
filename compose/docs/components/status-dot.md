---
title: Status dot
group: Feedback
summary: The state of a row as a small mark.
names: [StatusDot, DotState, dotWord, StateIcon, RowState, label, WorkArc, rememberBeat, rememberNow]
related: [badge, spinner, list-row]
since: 0.1.0
---

## When to use

- `StatusDot` where a list shows many states and a word on each row would be too much.
- `StateIcon` at the start of a row for work that runs, waits for someone, is done or has failed.
- `WorkArc` for work that goes on for minutes.

## When not to use

- When the state has to be understood at first sight, use a [badge](badge.md) with a word.
- For a short load, use a [spinner](spinner.md).
- When you know how far it is, use a [progress bar](progress.md).

## Example

![Three backups: up to date, copying and failed](images/status-dot-example-light.png)

<!-- code: StatusDotSample -->
```kotlin
Column {
    ListRow("Photos", state = { StatusDot(DotState.Ok, desc = "Up to date") })
    ListRow("Notes", state = { StatusDot(DotState.Running, desc = "Copying") })
    ListRow("Music", state = { StatusDot(DotState.Bad, desc = "Not copied") })
}
```
<!-- end -->

## Variants

### States

In the order of the picture: `Faint`, `Ok`, `Bad`, `Warn`, `Busy`, `Running`, `Unread` and `Idle`. The words are the ones TalkBack reads; it says nothing for `Idle`.

![The eight dots, each with its word](images/status-dot-states-light.png)

### At the start

For work that runs, waits for someone, is done or has failed. Pass null to a `StateIcon` for a row without a mark, so the texts of all rows line up.

![Five rows: needs you, failed, running, done and one without a mark](images/status-dot-at-the-start-light.png)

<!-- code: StateIconSample -->
```kotlin
Column {
    ListRow("Pick a colour", leading = { StateIcon(RowState.Needs) })
    ListRow("Send the invitations", leading = { StateIcon(RowState.Failed) })
    ListRow("Upload the photos", leading = { StateIcon(RowState.Running) })
    ListRow("Print the tickets", leading = { StateIcon(RowState.Done) })
    ListRow("Pack the bags", leading = { StateIcon(null) })
}
```
<!-- end -->

### Long work

For work that takes minutes. A `WorkArc` turns slowly, so it can stay on screen for long. For a mark of your own, `rememberBeat` changes once a second.

![A row with an open ring at its end](images/status-dot-long-work-light.png)

<!-- code: WorkArcSample -->
```kotlin
ListRow("Making the album", "About ten minutes left", state = { WorkArc() })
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

### rememberNow

The time in milliseconds, once a second while `active`, for how long something has run. Everything that shows time changes in the same frame.

```kotlin
fun rememberNow(active: Boolean = true): State<Long>
```
