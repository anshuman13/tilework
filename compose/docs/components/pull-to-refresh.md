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

- For the first time a list is read, use a [spinner with its text](spinner.md) or a [skeleton](skeleton.md).
- For a list that is only on the phone. There is nothing to fetch.

## Example

![Two messages with the spinner over them](images/pull-to-refresh-example-light.png)

<!-- code: PullToRefreshSample -->
```kotlin
val messages = listOf("Noor" to "The train is on time", "Sam" to "Bring the tent")
var refreshing by remember { mutableStateOf(true) }
LaunchedEffect(refreshing) {
    delay(2_000) // Read the messages again here.
    refreshing = false
}
PullToRefresh(refreshing, onRefresh = { refreshing = true }) {
    LazyColumn(Modifier.height(Tokens.scrollShort)) {
        items(messages) { (name, text) -> ListRow(name, text) }
    }
}
```
<!-- end -->

## States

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
