---
title: Inline field
group: Input
summary: Text that is changed where it stands, without a box.
names: [InlineField]
related: [text-field, text-area, text-dialog]
since: 0.2.0
---

## When to use

- For the title or the note of something, on the page that shows it.
- For a new line at the end of a list, such as the next step.

## When not to use

- In a form with several fields, use a [text field](text-field.md). Its box shows where to tap.
- To rename something from a list, use a [text dialog](text-dialog.md).

## Example

![The title "Garden plan" and an empty note that says "Write a note"](images/inline-field-example-light.png)

<!-- code: InlineFieldSample -->
```kotlin
var title by remember { mutableStateOf("Garden plan") }
var note by remember { mutableStateOf("") }
Column {
    InlineField(title, { title = it }, "Title", style = Type.title, singleLine = true)
    InlineField(note, { note = it }, "Note", placeholder = "Write a note")
}
```
<!-- end -->

## States

- An empty one shows its placeholder.
- It has no error of its own. Text that can be wrong belongs in a `TextField`.
- It cannot be turned off. Show a `Text` when it may not be changed.

## Do and don't

- Do save by itself, a moment after the last key or when the field is left.
- Do give an empty one a placeholder, or nobody sees that it is there.
- Don't use it for text that most people only read.

## Accessibility

- `label` does not show. TalkBack reads it with the text.
- It is at least 48dp high, whatever the text size.
- While someone types, the line with the caret stays in view above the keyboard.

## API

### InlineField

Text that is changed where it stands on a page, without a box around it: a title or a note.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `String` | required | The text. |
| `onValueChange` | `(String) -> Unit` | required | Gets the text after every change. |
| `label` | `String` | required | What the text is. TalkBack reads it; it does not show. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `""` | Shows while the field is empty. |
| `style` | `TextStyle` | `Type.body` | The size and weight of the text. |
| `singleLine` | `Boolean` | `false` | Keeps the text on one line. |
| `keyboardOptions` | `KeyboardOptions` | `KeyboardOptions.Default` | Which keyboard opens, and its action key. |
| `keyboardActions` | `KeyboardActions` | `KeyboardActions.Default` | What the action key does. |
| `maxLines` | `Int` | `if (singleLine) 1 else Int.MAX_VALUE` | The greatest height; longer text scrolls. |
| `onCaret` | `(Int) -> Unit` | `{}` | Gets the place of the caret after every change, for a menu that follows what is typed. |
| `inset` | `Dp` | `Tokens.sp6` | The room above and below the text. |
| `color` | `Color?` | `null` | The colour of the text; null for the usual one. |
