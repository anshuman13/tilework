---
title: Confirm dialog
group: Overlays
summary: Asks before one action that cannot be undone.
names: [ConfirmDialog]
related: [dialog, toast, button]
since: 0.1.0
---

## When to use

- Before something is lost for good, such as deleting an account.
- Before something that reaches other people, with `danger` set to false.

## When not to use

- For what can be undone, do it at once and offer Undo in a [toast](toast.md).
- For a question with other answers than yes and Cancel, use a [dialog](dialog.md).

## Example

!["Delete the list?" with Cancel and a red Delete](images/confirm-dialog-example-light.png)

<!-- code: ConfirmDialogSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    ConfirmDialog(
        title = "Delete the list?",
        detail = "Its 12 notes are deleted too.",
        action = "Delete",
        onConfirm = { open = false },
        onDismiss = { open = false }
    )
}
```
<!-- end -->

## Variants

### Nothing is lost

For an action that reaches many things and deletes none. Set `danger` to false, and the button is filled.

!["Archive 12 notes?" with Cancel and a filled Archive](images/confirm-dialog-nothing-is-lost-light.png)

### For good

For what nobody can bring back. Set `forGood`, and Cancel is the filled button.

!["Delete the account?" with a filled Cancel and a red Delete](images/confirm-dialog-for-good-light.png)

<!-- code: ConfirmForGoodSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    ConfirmDialog(
        title = "Delete the account?",
        detail = "All 212 notes go with it, and nobody can bring them back.",
        action = "Delete",
        forGood = true,
        onConfirm = {},
        onDismiss = { open = false }
    )
}
```
<!-- end -->

## Do and don't

- Do name the thing in the title and what happens in the detail: "Its 12 notes are deleted too."
- Do repeat the verb of the title on the button.
- Don't ask before every small step. People stop reading.

## Accessibility

- The button says what it does, so it is clear when it is read by itself.
- Back and a tap outside are the same as Cancel.
- The detail does not scroll, so keep it short.

## API

### ConfirmDialog

Asks before one action; name `action` by its verb, and set `danger` to false when nothing is lost.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | The question, such as "Delete the list?". |
| `detail` | `String` | required | What will happen. |
| `action` | `String` | required | The text of the button, the verb of the title. |
| `onConfirm` | `() -> Unit` | required | Runs after a tap on that button; `onDismiss` runs after it. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `danger` | `Boolean` | `true` | Colours the button for something that is lost. |
| `forGood` | `Boolean` | `false` | Fills Cancel in place of the action, for what cannot be undone. |
| `extra` | `(@Composable () -> Unit)?` | `null` | More below the detail, such as a checkbox. |
| `onDismiss` | `() -> Unit` | required | Runs after either button, Back or a tap outside; take it off the page here. |
