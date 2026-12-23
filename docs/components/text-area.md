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

- For a name, an address or another short text, use a [`TextField`](text-field.md) with `singleLine`.
- For a note that is changed on the page that shows it, use an [`InlineField`](inline-field.md).
- For text that is only read, use [`Text`](text.md) or [`Markdown`](markdown.md).

## Example

It is a `TextField` with `minLines`. This one also holds its caret, to insert text where someone is typing.

<!-- code: TextFieldCaretSample -->
```kotlin
var text by remember { mutableStateOf(TextFieldValue("Buy seeds")) }
Column {
    TextField(text, { text = it }, minLines = 2)
    Button("Add the day", onClick = {
        val at = text.selection.end
        text = TextFieldValue(text.text.replaceRange(at, at, " Monday "), TextRange(at + " Monday ".length))
    })
}
```
<!-- end -->

## Variants

![A box with two lines of text and room for a third, under the label Notes](images/text-area-several-lines-with-a-label-of-its-own-light.png)

`minLines` sets the height at first. The box grows with the text until `maxLines`, and scrolls after that.

## States

- The hint, the error and off look as in a [`TextField`](text-field.md).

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
