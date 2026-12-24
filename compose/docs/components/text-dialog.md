---
title: Text dialog
group: Overlays
summary: Asks for one line of text.
names: [TextDialog]
related: [dialog, text-field, form-sheet]
since: 0.1.0
---

## When to use

- To rename something, or to name something new.

## When not to use

- For more than one field, use a [form sheet](form-sheet.md).
- For text in a page, use a [text field](text-field.md).
- For a text that can be wrong, use a [form sheet](form-sheet.md). This one shows no error.

## Example

!["Rename notebook" with Garden in the box, Cancel and Rename](images/text-dialog-example-light.png)

<!-- code: TextDialogSample -->
```kotlin
var name by remember { mutableStateOf("Garden") }
var open by remember { mutableStateOf(true) }
if (open) {
    TextDialog(
        title = "Rename notebook",
        initial = name,
        action = "Rename",
        onSave = {
            name = it
            open = false
        },
        onDismiss = { open = false }
    )
}
```
<!-- end -->

## Variants

### With a detail

For one thing people should know before they type. Pass it as `detail`.

!["Rename note" with "Others see it too." above the box](images/text-dialog-rename-light.png)

## Do and don't

- Do start with the old name when something is renamed.
- Do name the button with the verb: "Rename".
- Do say in `detail` how long the text may be when you set `maxLength`. It takes no more letters after that.
- Don't count on the text being filled in. Save is on for an empty text too, so check it in `onSave`.

## Accessibility

- The box has the focus when the dialog opens, with the caret at the end of the text.
- The dialog moves up when the keyboard opens.
- TalkBack reads the title as the name of the box.

## API

### TextDialog

Asks for one line of text, such as a new name.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What the text is for. |
| `initial` | `String` | required | The text in the box at first. |
| `action` | `String` | required | The text of the button, a verb such as "Rename". |
| `onSave` | `(String) -> Unit` | required | Gets the text; `onDismiss` runs after it. |
| `onDismiss` | `() -> Unit` | required | Runs after either button, Back or a tap outside; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `maxLength` | `Int` | `Int.MAX_VALUE` | The most characters it takes. |
| `detail` | `String?` | `null` | A sentence above the box. |
