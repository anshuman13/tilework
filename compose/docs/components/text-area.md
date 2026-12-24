---
title: Text area
group: Input
summary: A box to type several lines of text in.
names: [TextField]
related: [text-field, form-sheet]
since: 0.1.0
---

## When to use

- For text of more than one line, such as a note or a message.

## When not to use

- For a name, an address or another short text, use a [text field](text-field.md) with `singleLine`.
- For a note that is changed on the page that shows it, use an [inline field](inline-field.md).
- For text that is only read, use [text](text.md) or [Markdown](markdown.md).

## Example

It is a `TextField` with `minLines`, which sets the height at first. The box grows with the text until `maxLines`, and scrolls after that.

![A box called Notes with two lines of text and room for a third](images/text-area-example-light.png)

<!-- code: TextAreaSample -->
```kotlin
var note by remember { mutableStateOf("Water the tomatoes.\nAsk Noor about the fence.") }
TextField(note, { note = it }, label = "Notes", minLines = 3)
```
<!-- end -->

## Variants

### Text at the caret

To put text where someone is typing, keep a `TextFieldValue`, which knows the place of the caret. This version has no `label`, so a `FieldLabel` stands above it.

![A box called Task with "Buy seeds on" and the button Add the day](images/text-area-text-at-the-caret-light.png)

<!-- code: TextFieldCaretSample -->
```kotlin
var text by remember { mutableStateOf(TextFieldValue("Buy seeds on")) }
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    FieldLabel("Task")
    TextField(text, { text = it }, minLines = 2)
    Button("Add the day", onClick = {
        val at = text.selection.end
        val words = text.text.replaceRange(at, at, " Monday ")
        text = TextFieldValue(words, TextRange(at + " Monday ".length))
    })
}
```
<!-- end -->

## States

The same as in a [text field](text-field.md). In the picture: with a hint, with an error and off.

![Three boxes: one with a hint, one with an error and one that is off](images/text-area-states-light.png)

## Do and don't

- Do make it as high as the text you expect.
- Do let it grow, instead of making people scroll in a small box.
- Don't clear what was typed when saving fails.

## Accessibility

- While someone types, the line with the caret stays in view above the keyboard.
- Give it a `label`, as every field. The version that takes a `TextFieldValue` has none, so put a `FieldLabel` above it.

## API

### TextField

A box to type in; give it a label, and an error when the value is wrong.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `String` | required | The text in the box. |
| `onValueChange` | `(String) -> Unit` | required | Gets the text after every change. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `""` | Muted text while it is empty. |
| `singleLine` | `Boolean` | `false` | Keeps the text on one line, and Enter does not add one. |
| `minLines` | `Int` | `1` | The least height, in lines of text. |
| `maxLines` | `Int` | `if (singleLine) 1 else Int.MAX_VALUE` | The greatest height; longer text scrolls. |
| `keyboardOptions` | `KeyboardOptions` | `KeyboardOptions.Default` | The kind of keyboard; `KeyboardType.Password` also hides the text. |
| `keyboardActions` | `KeyboardActions` | `KeyboardActions.Default` | What the action key of the keyboard does. |
| `leading` | `(@Composable () -> Unit)?` | `null` | Stands before the text, such as an icon. |
| `trailing` | `(@Composable () -> Unit)?` | `null` | Stands after the text, such as an `IconBtn`. |
| `pill` | `Boolean` | `false` | Fully round ends, for a box that stands alone. |
| `style` | `TextStyle` | `Type.body` | The style of the text. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `label` | `String?` | `null` | The name above or beside it, which TalkBack reads. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `size` | `FieldSize` | `FieldSize.Md` | How tall the box is. |

A text field whose caret and selection the caller holds, for inserting text at the caret.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `TextFieldValue` | required | The text with its caret and selection. |
| `onValueChange` | `(TextFieldValue) -> Unit` | required | Gets the text and caret after every change. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `placeholder` | `String` | `""` | Muted text while it is empty. |
| `minLines` | `Int` | `1` | The least height, in lines of text. |
| `singleLine` | `Boolean` | `false` | Keeps the text on one line. |
