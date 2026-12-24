---
title: Pull to refresh
group: Content
summary: Reads a list again when it is pulled down.
names: [PullToRefresh]
related: [list-row, spinner, load-more]
since: 0.1.0
---

## When to use

- Around a list whose rows can change while people look at it, such as messages.

## When not to use

- For the first time a list is read, use [`Loading`](spinner.md) or [`SkeletonRows`](skeleton.md).
- For a list that is only on the phone. There is nothing to fetch.

## Example

<!-- code: PullToRefreshSample -->
```kotlin
var refreshing by remember { mutableStateOf(false) }
LaunchedEffect(refreshing) {
    delay(1_000) // Read the notes again here.
    refreshing = false
}
PullToRefresh(refreshing, onRefresh = { refreshing = true }) {
    LazyColumn(Modifier.height(Tokens.scrollShort)) {
        items(20) { ListRow("Note ${it + 1}") }
    }
}
```
<!-- end -->

## States

![A list with the spinner over its first row](images/pull-to-refresh-refreshing-light.png)

- The spinner stays until you set `refreshing` to false. Do that when reading fails too.

## Do and don't

- Do keep the rows on screen while it reads.
- Do refresh by itself too, when the page opens.
- Do say it when it fails, in a `Toast` or a `Banner`.
- Don't put it around something that does not scroll. The pull then does nothing.

## Accessibility

- Pulling is hard with TalkBack. Put "Refresh" in the menu of the page as well.

## API

### PullToRefresh

Pull down to refresh the scrolling list inside.

| Name | Type | Default | What it does |
|---|---|---|---|
| `refreshing` | `Boolean` | required | Whether it is reading again; shows the spinner. |
| `onRefresh` | `() -> Unit` | required | Runs after a pull. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable BoxScope.() -> Unit` | required | The scrolling list. |
