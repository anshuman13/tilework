---
title: Dialog
group: Overlays
summary: A question or a short form that has to be answered before going on.
names: [Dialog, DialogTone, FullPage]
related: [confirm-dialog, text-dialog, sheet, popover]
since: 0.1.0
---

## When to use

- For a question with two or three answers that cannot wait.
- For something people have to know before they go on.

## When not to use

- To ask before one action that cannot be undone, use a [confirm dialog](confirm-dialog.md). It brings its own buttons.
- To ask for one line of text, use a [text dialog](text-dialog.md).
- For a list of choices, details or a longer form, use a [sheet](sheet.md) or a [form sheet](form-sheet.md).
- To say that something is done, use a [toast](toast.md). It does not stop anyone.

## Example

![A question about sharing a list, with Not now and Share](images/dialog-example-light.png)

<!-- code: DialogSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    Dialog(
        title = "Share the list?",
        onDismiss = { open = false },
        detail = "Everyone with the link can read it.",
        icon = "share",
        actions = {
            Button("Not now", onClick = { open = false })
            Button("Share", onClick = { open = false }, variant = ButtonVariant.Filled)
        }
    )
}
```
<!-- end -->

## Variants

### With a warning

When an answer can lose something. `DialogTone.Warn` colours the icon, and `content` holds what goes below the detail.

!["Leave the list?" with a warning icon, Stay and Leave](images/dialog-with-a-warning-and-content-light.png)

### Over the whole screen

For a question that needs a page, also while a sheet is open. Use a `FullPage`, with a `CloseHeader` on top.

![A page called Use another phone with the button Move them](images/dialog-over-the-whole-screen-light.png)

<!-- code: FullPageSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    FullPage(onDismiss = { open = false }) {
        CloseHeader("Use another phone", onClose = { open = false }, title = true)
        Text("Your notes move to the new phone.", Modifier.weight(1f).padding(Tokens.listPad))
        ButtonRow(Modifier.padding(vertical = Tokens.sp6)) {
            Button("Move them", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
        }
    }
}
```
<!-- end -->

## Do and don't

- Do write the title as a question that the buttons answer: "Share this note?" with "Not now" and "Share".
- Do put the main action last.
- Do close the dialog in every button. It does not close by itself.
- Don't open a dialog from a dialog.
- Don't use "Yes", "No" or "OK" when a verb fits.

## Accessibility

- Back and a tap outside call `onDismiss`. Treat both as the answer that changes nothing.
- TalkBack stays inside the dialog until it closes.
- The icon is not read, so the title has to say it all.
- With a large text size buttons that do not fit go under each other.
- The text does not scroll. Keep it to a sentence or two.

## API

### Dialog

A question or a short form that has to be answered first; put the main action last in `actions`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The question, or what the form is for. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed with Back or a tap outside; take it off the page here. |
| `actions` | `@Composable RowScope.() -> Unit` | required | The buttons; the main one stands last. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `detail` | `String?` | `null` | What the answer leads to, in a sentence. |
| `icon` | `String?` | `null` | The name of an icon above the title. |
| `tone` | `DialogTone` | `DialogTone.Neutral` | The colour of the icon. |
| `content` | `(@Composable ColumnScope.() -> Unit)?` | `null` | More below the detail, such as a field. |

### DialogTone

The colour of a dialog's icon; `Warn` when the answer can lose something.

Values: `Neutral`, `Warn`.

### FullPage

A page over everything, also over a sheet that is open, for a question that takes the whole screen or for a picture.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onDismiss` | `() -> Unit` | required | Runs for Back; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | The page. Start it with a `CloseHeader`. |
