---
title: List row
group: Content
summary: One entry of a list.
names: [ListRow, SettingsRow, RowLabel, Chevron, ROW_TITLE_LINES, swipeActions, rowFill]
related: [card, swipe-row, section, switch]
since: 0.1.0
---

## When to use

- `ListRow` for things people look through and open: notes, people, files.
- `SettingsRow` for a setting with its value or control.

## When not to use

- For facts that do nothing, use a [`KeyValueList`](key-value-list.md).
- For values in columns, use a [`Table`](table.md).
- For one pick out of a list, use a [`ChoiceRow`](radio-group.md).

## Example

<!-- code: ListRowSample -->
```kotlin
ListRow(
    title = "Water the lemon tree",
    meta = "Every third day",
    leading = { TileworkIcon("calendar") },
    state = { RowLabel("Today") },
    menu = { dismiss -> MenuItem("Delete", "trash", onClick = dismiss, danger = true) },
    onClick = {}
)
```
<!-- end -->

## Variants

![Rows with a title alone, with an icon and an arrow, with a state, and with a picture and three dots](images/list-row-text-and-slots-light.png)

### Settings

![Settings with a value and an arrow, with switches, and with a button](images/list-row-value-switch-control-light.png)

A value, a switch or a button at the end.

<!-- code: SettingsRowSample -->
```kotlin
var quiet by remember { mutableStateOf(true) }
Group {
    SettingsRow("Language", value = "English", onClick = {})
    Hairline()
    SettingsRow("Quiet hours", hint = "From 22:00 to 7:00", toggle = Toggle(quiet) { quiet = it })
}
```
<!-- end -->

### Looks

![A chosen row, a finished one, a dense one and a compact one](images/list-row-looks-light.png)

Chosen, finished, dense and compact.

### Switches and chips

![A row that is a switch, and one with a chip under its title](images/list-row-as-a-switch-and-with-chips-below-light.png)

The whole row is the switch.

### With an arrow

<!-- code: ChevronSample -->
```kotlin
ListRow("Shopping", trailing = { Chevron(count = "4") }, onClick = {})
```
<!-- end -->

## States

![A title that wraps, one cut after two lines and a file name on one line](images/list-row-long-texts-light.png)

Texts wrap unless you cut them.

Set `clamp` only where a tap shows the whole title, and `oneLine` only for names such as file paths.

## Do and don't

- Do keep `meta` to the one fact that helps to tell rows apart.
- Do show one state at most, with a `Badge`, a `RowLabel` or a `StatusDot`.
- Do put more than two actions in `menu`, with the ones that delete last.
- Don't make a long press or a swipe the only way to an action.

## Accessibility

- A row is at least 56dp high, or 48dp with `compact`.
- With a `toggle` and no `onClick` the row is read as one switch.
- `menu` shows three dots that TalkBack can reach. The long press is a shortcut.
- In a swipe row the swipes are offered as actions, through `swipeActions`.
- `selected` is read. `strike` and `muted` are not, so say it in `meta` too: "Done".

## API

### ListRow

A row of a list; `title` and `meta` wrap. A long press opens `menu` unless `onLongClick` is set, and `toggle` makes the row a switch. `oneLine` keeps both texts to one line each, for names such as file paths. Use `clamp` to cut the title only where a tap shows all of it, `dense` or `compact` for lower rows, and `fitState` for a `state` narrower than usual.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `CharSequence` | required | The main text. It wraps. |
| `meta` | `CharSequence?` | `null` | A muted line under it. It wraps too. |
| `leading` | `(@Composable () -> Unit)?` | `null` | Stands before the text, such as an icon or an `Avatar`. |
| `leadMin` | `Dp` | `Tokens.leadWidth` | The least width of `leading`, so the texts of all rows line up. |
| `state` | `(@Composable RowScope.() -> Unit)?` | `null` | One badge or word for the state, near the end. |
| `stateSlot` | `Boolean` | `state != null` | Whether `state` is drawn. |
| `fitState` | `Boolean` | `false` | Lets `state` be narrower than usual. |
| `trailing` | `(@Composable RowScope.() -> Unit)?` | `null` | Stands at the end: a `Chevron`, or two icon buttons at most. |
| `menu` | `(@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)?` | `null` | The items behind a `MoreButton` at the end; a long press opens them too. |
| `oneLine` | `Boolean` | `false` | Keeps both texts to one line each, for names such as file paths. |
| `clamp` | `Int` | `Int.MAX_VALUE` | The most lines of the title; only where a tap shows all of it. |
| `below` | `(@Composable RowScope.() -> Unit)?` | `null` | A line of chips or badges under the texts. |
| `strike` | `Boolean` | `false` | Strikes the title through, for something finished. |
| `muted` | `Boolean` | `false` | Greys the title. |
| `selected` | `Boolean` | `false` | Shows the row as chosen. |
| `compact` | `Boolean` | `false` | The lowest row, 48dp. |
| `dense` | `Boolean` | `false` | A row of 56dp, also with a second line. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `onClick` | `(() -> Unit)?` | `null` | Runs after a tap. |
| `onLongClick` | `(() -> Unit)?` | `null` | Runs after a long press, in place of opening `menu`. |
| `toggle` | `Toggle?` | `null` | Makes the row a switch. |

### SettingsRow

One setting with a hint and one control at its end. With `onClick` the row opens a page and ends in `value` and an arrow; with `toggle` the whole row is the switch.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name of the setting. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `hint` | `String?` | `null` | What it does, in one muted line. |
| `value` | `String?` | `null` | What it is set to. |
| `onClick` | `(() -> Unit)?` | `null` | Opens the page of the setting, and shows an arrow. |
| `toggle` | `Toggle?` | `null` | Makes the row a switch. |
| `control` | `(@Composable RowScope.() -> Unit)?` | `null` | A control of your own at the end. |

### RowLabel

A short word in the state or trailing slot of a `ListRow`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `color` | `Color` | `palette.fgMuted` | The colour of the text. |

### Chevron

The arrow at the end of a row that opens a page, with an optional `count` or value before it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `count` | `String?` | `null` | A number or value before the arrow. |

### ROW_TITLE_LINES

The usual `ListRow` `clamp` for long titles, where a tap opens a page with the full title.

```kotlin
const val ROW_TITLE_LINES: Int
```

### swipeActions

Offers the actions of the swipe row around this element to TalkBack. `ListRow` has it; add it to the element that takes the tap when the swiped content is your own.

```kotlin
fun Modifier.swipeActions(): Modifier
```

### rowFill

The fill for the content of a row that can be swiped, so the action behind it stays hidden.

```kotlin
fun rowFill(): Color
```
