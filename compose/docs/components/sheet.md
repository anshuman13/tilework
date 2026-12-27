---
title: Sheet
group: Overlays
summary: A sheet that rises over the page, for picks and details.
names: [Sheet, keepScrollInside]
related: [form-sheet, dialog, menu]
since: 0.1.0
---

## When to use

- For a list of picks that is too long for a `Menu`.
- For the details of something, when people come back to the page after it.

## When not to use

- For a form with a button that saves, use a [form sheet](form-sheet.md).
- For a short question, use a [dialog](dialog.md).
- For up to about eight actions, use a [menu](menu.md).
- For the page of one thing with its own buttons, use a [page sheet](page-sheet.md).
- For something people stay in for a while, open a page.

## Example

Set `padded` to false for rows, since they bring their own space at the sides.

![A sheet over a page, with three notebooks to move a note to](images/sheet-example-light.png)

<!-- code: SheetSample -->
```kotlin
val books = listOf("Home", "Garden", "Trips")
var open by remember { mutableStateOf(true) }
if (open) {
    Sheet(onDismiss = { open = false }, title = "Move to", padded = false, full = false) {
        books.forEach { ListRow(it, onClick = { open = false }) }
    }
}
```
<!-- end -->

## Variants

### Second step

Shows the next step in the same sheet, with an arrow back to the first one. Pass `onBack`, and a button at the end of the title as `action`.

![A sheet with a back arrow, the title Colour and the button Done](images/sheet-sheet-with-a-back-arrow-and-an-action-light.png)

### With a fixed foot

For a long sheet with one action that has to stay in sight. Pass it as `foot`. A `title` of null leaves the title line out.

![A packing list with the button Add a thing at the bottom](images/sheet-with-a-fixed-foot-light.png)

<!-- code: SheetFootSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    Sheet(onDismiss = { open = false }, title = "Packing list", padded = false, foot = {
        ButtonRow(Modifier.padding(vertical = Tokens.sp6)) {
            Button("Add a thing", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
        }
    }) {
        ListRow("Tent")
        ListRow("Two warm sweaters")
    }
}
```
<!-- end -->

## Do and don't

- Do give it a title that says what to pick.
- Do set `full` to false when the page behind should stay in view.
- Do give a `LazyColumn` in it a height, such as `Tokens.scrollMax`, and `keepScrollInside`. The sheet scrolls by itself.
- Don't open a sheet from a sheet. Show the next step in the same one, with `onBack`.

## Accessibility

- Back, a tap outside and a drag down close it. With `onBack`, Back goes one step back.
- The handle has a name for TalkBack, `dragHandle` in `Strings`.
- The title is a heading for TalkBack, and wraps when it is long.

## API

### Sheet

A sheet that rises over the screen, for picks and details that keep the screen behind them. With `onBack` it shows a back arrow, and Back calls it in place of closing. `motion` opens and closes it at the speed of the tokens.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `title` | `String?` | required | What the sheet is about; null leaves the title line out, for a short list of actions. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `padded` | `Boolean` | `true` | Puts space at the sides of the content; false for rows, which bring their own. |
| `full` | `Boolean` | `true` | Opens at the full height it needs; false stops halfway first. |
| `count` | `String?` | `null` | A number after the title. |
| `action` | `(@Composable () -> Unit)?` | `null` | An icon button or a plain button at the end of the title line. |
| `onBack` | `(() -> Unit)?` | `null` | Shows a back arrow, and runs for it and for Back. |
| `scroll` | `ScrollState` | `rememberScrollState()` | The scroll position of the content. |
| `motion` | `Boolean` | `false` | Opens and closes it at the speed of the tokens. |
| `foot` | `(@Composable () -> Unit)?` | `null` | Stays at the bottom while the rest scrolls, such as a field or a button; the sheet then fills most of the screen. |
| `round` | `Boolean` | `false` | Larger corners and no title line, for a sheet of `RoundCard`s. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |

### keepScrollInside

For a scrolling list inside a sheet: a drag in it never moves the sheet, the handle and title still do.

```kotlin
fun Modifier.keepScrollInside(): Modifier
```
