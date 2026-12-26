---
title: Swipe row
group: Content
summary: A row with an action behind each side.
names: [SwipeRow, DragSwipeRow, SwipeLabel, SwipeAction, SwipeSide]
related: [list-row, toast, menu]
since: 0.1.0
---

## When to use

- For the one or two actions people do on row after row, such as archiving mail.
- `SwipeRow` runs its action when the finger lets go after 96dp.
- `DragSwipeRow` when one side has more than one action, picked by how far the row is dragged.

## When not to use

- For an action people do now and then, use the `menu` of a [list row](list-row.md).
- In something that scrolls sideways, use a [menu](menu.md).

## Example

Draw what shows behind with a `SwipeLabel`, and give the row the fill of `rowFill`. In the pictures a finger holds the row halfway.

![A row pulled to the left, with Delete in red behind it](images/swipe-row-example-light.png)

<!-- code: SwipeRowSample -->
```kotlin
val red = palette.errContainer
val ink = palette.onErrContainer
SwipeRow(
    onStart = null,
    onEnd = SwipeAction("Delete") {},
    background = { SwipeLabel(red, icon = "trash", text = "Delete", tint = ink) }
) {
    ListRow("Shopping for the weekend", "4 items", modifier = Modifier.background(rowFill()))
}
```
<!-- end -->

## Variants

### More than one action

For two actions on one side, picked by how far the row is dragged. A `DragSwipeRow` tells you the distance when the finger lets go.

![A row pulled to the left, with Archive behind it](images/swipe-row-more-than-one-action-light.png)

<!-- code: DragSwipeRowSample -->
```kotlin
var state by remember { mutableStateOf("Not read") }
val far = with(LocalDensity.current) { -Tokens.swipeAt.toPx() * 2 }
val archive = { state = "Archived" }
val delete = { state = "Deleted" }
DragSwipeRow(
    onRelease = { offset -> if (offset < far) delete() else if (offset < 0) archive() },
    actions = listOf(SwipeAction("Archive", archive), SwipeAction("Delete", delete)),
    background = { _, offset ->
        val text = if (offset < far) "Delete" else "Archive"
        val icon = if (offset < far) "trash" else "archive"
        SwipeLabel(palette.sunken, icon = icon, text = text, tint = palette.fg)
    }
) {
    ListRow("News from the garden club", state, modifier = Modifier.background(rowFill()))
}
```
<!-- end -->

### An action on each side

Give each action an icon, and leave `background` out. Finishing is green at the start, and the other side is grey.

![A row pulled to the left, with Later and a calendar behind it](images/swipe-row-an-action-on-each-side-light.png)

<!-- code: SwipeBothSample -->
```kotlin
SwipeRow(
    onStart = SwipeAction("Done", "check") {},
    onEnd = SwipeAction("Later", "calendar") {}
) {
    ListRow("Water the lemon tree", "Today", modifier = Modifier.background(rowFill()))
}
```
<!-- end -->

## States

- The row springs back after every swipe. Take it out of the list yourself when it is gone.

## Do and don't

- Do use the same side for the same action in the whole app.
- Do offer Undo in a `Toast` after a swipe that removes something.
- Do put the same action in the menu of the row.
- Don't ask for confirmation after a swipe.

## Accessibility

- TalkBack offers the actions by the `label` of each `SwipeAction`. A `ListRow` does this by itself.
- For content of your own, add `Modifier.swipeActions()` to the element that takes the tap.
- The phone gives a short buzz when the action of a `SwipeRow` runs.

## API

### SwipeRow

A row with a swipe action on each side; letting go past 96dp runs it, and the row springs back. The icon and the name of the action show behind the row; give the content the fill of `rowFill`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onStart` | `SwipeAction?` | required | The action of a swipe to the right; null for none. |
| `onEnd` | `SwipeAction?` | required | The action of a swipe to the left; null for none. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `background` | `(@Composable (SwipeSide) -> Unit)?` | `null` | Draws something else behind the row for the side that is swiped, usually a `SwipeLabel`. Without it the action at the start is green, for finishing, and the one at the end grey. |
| `content` | `@Composable () -> Unit` | required | The row, filled with `rowFill`. |

### DragSwipeRow

A row dragged sideways that acts on release, for more than one action on a side: `onRelease` gets the offset where the finger let go, then the row springs back. `background` gets the side being dragged and that offset, live while pressed. `actions` lists all that a drag can do, for TalkBack.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onRelease` | `(Float) -> Unit` | required | Gets how far the row was dragged when the finger let go, in pixels; below 0 to the left. |
| `actions` | `List<SwipeAction>` | required | Everything a drag can do, for TalkBack. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `background` | `@Composable (SwipeSide, Float) -> Unit` | required | Draws what shows behind the row, for the side and the distance. |
| `start` | `Boolean` | `true` | Whether it can be dragged to uncover its start. |
| `end` | `Boolean` | `true` | Whether it can be dragged to uncover its end. |
| `content` | `@Composable () -> Unit` | required | The row, filled with `rowFill`. |

### SwipeLabel

What shows behind a row while it is swiped: the colour, icon and name of the action. `start` puts it on the left.

| Name | Type | Default | What it does |
|---|---|---|---|
| `background` | `Color` | required | The fill. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `icon` | `String?` | `null` | The name of the icon. |
| `text` | `String` | `""` | The name of the action. |
| `tint` | `Color` | `Color.Unspecified` | The colour of the icon and the text. |
| `start` | `Boolean` | `false` | Puts both on the left, for a swipe to the right. |

### SwipeAction

What a swipe does; `label` names it in the actions menu of TalkBack.

| Name | Type | Default | What it does |
|---|---|---|---|
| `label` | `String` | required | The name TalkBack reads, and that shows behind the row. |
| `icon` | `String?` | required | The name of the icon that shows behind the row; null shows only the fill. |
| `onSwipe` | `() -> Unit` | required | Runs after the swipe, or from the actions menu. |

### SwipeSide

The side of the row that a swipe uncovers.

Values: `Start`, `End`.
