---
title: Form sheet
group: Overlays
summary: A form over the full height, with one button at the bottom.
names: [FormSheet]
related: [sheet, text-field, text-dialog]
since: 0.1.0
---

## When to use

- To make or change something with a few fields.

## When not to use

- For one line of text, use a [text dialog](text-dialog.md).
- For picks that apply at once, use a [sheet](sheet.md).
- For a form of many parts, use pages.

## Example

Closing asks first when `changed` is true: "Discard changes?"

![A form with a title, a text and the button Save](images/form-sheet-example-light.png)

<!-- code: FormSheetSample -->
```kotlin
var open by remember { mutableStateOf(true) }
var title by remember { mutableStateOf("Garden plan") }
var text by remember { mutableStateOf("Beans by the south wall.") }
var tried by remember { mutableStateOf(false) }
if (open) {
    FormSheet(
        title = "New note",
        action = "Save",
        ready = true,
        changed = title.isNotEmpty() || text.isNotEmpty(),
        onAction = { if (title.isBlank()) tried = true else open = false },
        onDismiss = { open = false },
        padded = true
    ) {
        val gap = "Give the note a title".takeIf { tried && title.isBlank() }
        TextField(title, { title = it }, singleLine = true, label = "Title", error = gap)
        TextField(text, { text = it }, minLines = 3, label = "Text")
    }
}
```
<!-- end -->

## States

### Not ready

The error stands at its field, and the button is a faded outline while `ready` is false.

![A form with an error at its field and a button that is off](images/form-sheet-not-ready-yet-light.png)

## Do and don't

- Do set `padded` for fields. Rows bring their own space.
- Do keep `ready` true and show errors at the fields when the button is pressed.
- Do turn `ready` off while it saves. The button is then a faded outline.
- Don't close it before saving has worked.

## Accessibility

- The button stays above the keyboard.
- A drag does not close it, so nobody loses a form by scrolling.
- The title is a heading for TalkBack.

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
