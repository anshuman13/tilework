---
title: Form sheet
group: Dialogs and menus
summary: A form over the full height, with one button at the bottom.
names: [FormSheet]
related: [sheet, text-field, text-dialog]
since: 0.1.0
---

## When to use

- To make or change something with a few fields.

## When not to use

- For one line of text, use a [`TextDialog`](text-dialog.md).
- For picks that apply at once, use a [`Sheet`](sheet.md).
- For a form of many parts, use pages.

## Example

<!-- code: FormSheetSample -->
```kotlin
var open by remember { mutableStateOf(true) }
var title by remember { mutableStateOf("") }
Button("New note", onClick = { open = true })
if (open) {
    FormSheet(
        title = "New note",
        action = "Save",
        ready = title.isNotBlank(),
        changed = title.isNotEmpty(),
        onAction = { open = false },
        onDismiss = { open = false },
        padded = true
    ) {
        TextField(title, { title = it }, label = "Title", singleLine = true)
    }
}
```
<!-- end -->

## States

![A form with two fields and the button Save](images/form-sheet-form-sheet-light.png)

![A form with an error at its field and a button that is off](images/form-sheet-not-ready-yet-light.png)

Closing asks first when `changed` is true: "Discard changes?".

## Do and don't

- Do set `padded` for fields. Rows bring their own space.
- Do keep `ready` true and show errors at the fields when the button is pressed.
- Do turn `ready` off while it saves. The button is then only an outline.
- Don't close it before saving has worked.

## Accessibility

- The button stays above the keyboard.
- A drag does not close it, so nobody loses a form by scrolling.

## API

### FormSheet

A full-height form with one button at the bottom; closing it asks first when `changed` is true. `content` goes from side to side, as rows do; set `padded` for fields, which then get space around them.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What the form is for. |
| `action` | `String` | required | The text of the button, a verb such as "Save". |
| `ready` | `Boolean` | required | Turns the button on. |
| `changed` | `Boolean` | required | Whether something was filled in; closing then asks first. |
| `onAction` | `() -> Unit` | required | Runs after a tap on the button; close the sheet here. |
| `onDismiss` | `() -> Unit` | required | Runs when it is closed without saving; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `padded` | `Boolean` | `false` | Puts space around the content, for fields. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What stands inside it. |
