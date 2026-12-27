---
title: Page layout
group: Layout
summary: Whole screens for a list, a board, one thing and settings.
names: [ListLayout, BoardLayout, DetailLayout, SettingsLayout]
related: [app-scaffold, page-header, tabs, property-chip]
since: 0.5.0
---

## When to use

- `ListLayout`, to find one of many and open it.
- `BoardLayout`, for work that moves from one state to the next.
- `DetailLayout`, to read and change one thing.
- `SettingsLayout`, to set how something works.

## When not to use

- For a short task over the page, use a [sheet](sheet.md).
- For a form with several fields, use a [form sheet](form-sheet.md).
- For a page that has none of these shapes, use an [app scaffold](app-scaffold.md).

## Example

The views and filters scroll away with the rows, so the list gets the screen.

![Tasks in three groups under two pills, with a floating bar at the bottom](images/page-layout-example-light.png)

<!-- code: ListLayoutSample -->
```kotlin
var view by remember { mutableStateOf("all") }
val pages = listOf("Tasks" to "checklist", "Week" to "calendar", "Trips" to "globe")
val waits = listOf("Pay for the cabin" to "Lofoten")
val started = listOf("Find a ferry" to "Lofoten", "Rent bicycles" to "Oslo", "Ask Ida about the tent" to "Oslo")
val later = listOf("Buy a map" to "Lofoten", "Pack the stove" to "Oslo")
ListLayout(
    "Tasks",
    actions = {
        IconBtn("search", label = "Search", onClick = {})
        IconBtn("add", label = "New task", onClick = {})
    },
    tools = {
        Tabs(listOf(TabItem("all", "All"), TabItem("mine", "Mine")), view, { view = it }, pills = true)
    },
    bottomBar = {
        FloatingBar(pages.map { (name, icon) -> RailItem(name, name == "Tasks", {}) { TileworkIcon(icon) } })
    }
) {
    item { SectionHeader("Waits for you", count = "1") }
    items(waits.size) { i ->
        val (name, trip) = waits[i]
        ListRow(name, trip, leading = { TileworkIcon("mark-question", tint = palette.warn) }, state = {
            RowLabel("Today")
        }, onClick = {})
    }
    item { SectionHeader("Started", count = "3") }
    items(started.size) { i ->
        val (name, trip) = started[i]
        ListRow(name, trip, leading = { TileworkIcon("mark-half") }, onClick = {})
    }
    item { SectionHeader("Later", count = "2") }
    items(later.size) { i ->
        val (name, trip) = later[i]
        ListRow(name, trip, leading = { TileworkIcon("mark-empty") }, onClick = {})
    }
}
```
<!-- end -->

## Variants

### Board

A phone has room for one state at a time. The pills count the others.

![The three tasks that are started, under pills for Planned, Started and Done](images/page-layout-board-light.png)

<!-- code: BoardLayoutSample -->
```kotlin
var state by remember { mutableStateOf("started") }
val tasks = mapOf(
    "planned" to listOf("Buy a map" to "Lofoten", "Pack the stove" to "Oslo"),
    "started" to listOf("Find a ferry" to "Lofoten", "Rent bicycles" to "Oslo", "Ask Ida about the tent" to "Oslo"),
    "done" to listOf("Book the night train" to "Oslo")
)
val names = mapOf("planned" to "Planned", "started" to "Started", "done" to "Done")
val mark = mapOf("planned" to "mark-empty", "started" to "mark-half", "done" to "mark-done").getValue(state)
val color = if (state == "done") palette.ok else palette.fgMuted
BoardLayout(
    "Summer trips",
    states = names.map { (id, name) -> TabItem(id, name, tasks.getValue(id).size) },
    selected = state,
    onSelect = { state = it },
    onBack = {},
    actions = { IconBtn("add", label = "New task", onClick = {}) }
) {
    items(tasks.getValue(state).size) { i ->
        val (name, trip) = tasks.getValue(state)[i]
        ListRow(name, trip, leading = { TileworkIcon(mark, tint = color) }, onClick = {})
    }
}
```
<!-- end -->

### Detail

What is known stands under the title, and the main button at the bottom, where the thumb reaches it.

![Find a ferry with three chips, a text, its steps and a button at the bottom](images/page-layout-detail-light.png)

<!-- code: DetailLayoutSample -->
```kotlin
var steps by remember { mutableStateOf(setOf("Compare the two ferries")) }
DetailLayout(
    "Find a ferry",
    onBack = {},
    facts = {
        PropChip("Started", icon = "mark-half", onClick = {})
        PropChip("Lofoten", icon = "hexagon", onClick = {})
        PropChip("Before 3 May", icon = "calendar", onClick = {})
    },
    actions = { IconBtn("ellipsis", label = "More", onClick = {}) },
    button = { Button("Mark as done", onClick = {}, variant = ButtonVariant.Filled) }
) {
    Text(
        "The evening ferry leaves at 21:30. The one in the morning takes longer and has room for bicycles.",
        Modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp6)
    )
    SectionHeader("Steps")
    listOf("Compare the two ferries", "Ask about bicycles", "Book the seats").forEach { step ->
        val done = step in steps
        ListRow(step, muted = done, leading = { TickMark(done) }, onClick = {
            steps = if (done) steps - step else steps + step
        })
    }
}
```
<!-- end -->

### Settings

Settings of one kind share a group.

![Two groups with switches and values](images/page-layout-settings-light.png)

<!-- code: SettingsLayoutSample -->
```kotlin
var mail by remember { mutableStateOf(true) }
var late by remember { mutableStateOf(false) }
SettingsLayout("Settings", onBack = {}) {
    SectionHeader("Messages")
    Group {
        SettingsRow("Mail before a trip", toggle = Toggle(mail) { mail = it })
        Hairline()
        SettingsRow("Tell me about delays", toggle = Toggle(late) { late = it })
    }
    SectionHeader("Units")
    Group {
        SettingsRow("Money", value = "Kroner", onClick = {})
        Hairline()
        SettingsRow("Distance", value = "Kilometres", onClick = {})
    }
}
```
<!-- end -->

## Do and don't

- Do put what waits for the user in the first group.
- Do colour only what needs attention or is done.
- Don't put more than two icons at the top.
- Don't show the columns of a board side by side.

## Accessibility

- TalkBack finds the title and every `SectionHeader` as a heading.
- Pills say which one is chosen.
- The main button stays on the screen at every text size.

## API

### ListLayout

A screen of many things of one kind, for finding one and opening it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the page. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onBack` | `(() -> Unit)?` | `null` | Goes back; null on a main page of the app. |
| `actions` | `@Composable RowScope.() -> Unit` | `{}` | At most two `IconBtn`s at the top. The rest goes in a `MoreButton`. |
| `tools` | `(@Composable () -> Unit)?` | `null` | What changes the list, such as `Tabs` with `pills` or a `SearchField`. It scrolls away with the rows. |
| `bottomBar` | `@Composable () -> Unit` | `{}` | The `NavBar` or `FloatingBar` of the app, on a main page. |
| `toast` | `SnackState` | `remember { SnackState() }` | The toasts of this screen. |
| `content` | `LazyListScope.() -> Unit` | required | The rows, each group under a `SectionHeader`. |

### BoardLayout

A screen of work that moves from one state to the next. It shows the rows of one state, and the pills over them go to the others.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the page. |
| `states` | `List<TabItem>` | required | The states in the order work goes through them, each with its `count`. |
| `selected` | `String` | required | The `id` of the state that shows. |
| `onSelect` | `(String) -> Unit` | required | Gets the `id` of the state that was tapped. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onBack` | `(() -> Unit)?` | `null` | Goes back; null on a main page of the app. |
| `actions` | `@Composable RowScope.() -> Unit` | `{}` | At most two `IconBtn`s at the top. The rest goes in a `MoreButton`. |
| `bottomBar` | `@Composable () -> Unit` | `{}` | The `NavBar` or `FloatingBar` of the app, on a main page. |
| `toast` | `SnackState` | `remember { SnackState() }` | The toasts of this screen. |
| `content` | `LazyListScope.() -> Unit` | required | The rows of the state that shows. Each state keeps its place in the list. |

### DetailLayout

A screen about one thing: its title, what is known of it, and its content to read. The title goes to the top bar when it has scrolled away.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the thing. |
| `onBack` | `() -> Unit` | required | Goes back to where it was opened. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `facts` | `(@Composable RowScope.() -> Unit)?` | `null` | `PropChip`s with its state and what else is known. A tap on one changes it. |
| `actions` | `@Composable RowScope.() -> Unit` | `{}` | At most two `IconBtn`s at the top. The rest goes in a `MoreButton`. |
| `button` | `(@Composable () -> Unit)?` | `null` | The main action, a filled `Button` that stays in reach of the thumb. |
| `toast` | `SnackState` | `remember { SnackState() }` | The toasts of this screen. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What there is to read, and its sections. |

### SettingsLayout

A screen of settings, in groups.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The name of the page. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onBack` | `(() -> Unit)?` | `null` | Goes back; null on a main page of the app. |
| `toast` | `SnackState` | `remember { SnackState() }` | The toasts of this screen. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | A `SectionHeader` and a `Group` of `SettingsRow`s for each kind of setting. |
