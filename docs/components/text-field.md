---
title: Text field
group: Input
summary: A box to type one line of text in.
names: [TextField, FieldLabel, FieldSize]
related: [text-area, number-field, search-field, form-sheet]
since: 0.1.0
---

## When to use

- For short text that only the person knows: a name, an address, a password.
- In a form, with a label above it.

## When not to use

- For a whole number with a small range, use [`NumberField`](number-field.md).
- For a day or a time, use [`DateField`](date-field.md) or [`TimeField`](time-field.md).
- For one of a known list, use [`Select`](select.md), or [`Combobox`](combobox.md) when the list is long.
- To search a list, use [`SearchField`](search-field.md).
- For one line that is asked for by itself, such as a new name, use [`TextDialog`](text-dialog.md).

## Example

<!-- code: TextFieldSample -->
```kotlin
var name by remember { mutableStateOf("") }
TextField(name, { name = it }, label = "Name", placeholder = "Garden plan", singleLine = true)
```
<!-- end -->

Set `singleLine`, or Enter adds a line.

## Variants

### Something at the ends

![A password field with an icon before the text and a button after it](images/text-field-something-at-the-ends-light.png)

An icon before, a button after.

`leading` and `trailing` hold an icon or an `IconBtn`. A password is hidden when the keyboard type is `KeyboardType.Password`.

### Sizes

![Three sizes, and a field with round ends](images/text-field-sizes-and-a-round-one-light.png)

Small only for a dense row, round for a box that stands alone.

`Sm` is 40dp high, `Md` 48dp and `Lg` 56dp. `pill` gives round ends.

## States

![An empty field, a filled one with a hint, and one that is off](images/text-field-empty-filled-off-light.png)

![A field with an error below it](images/text-field-with-an-error-light.png)

The error takes the place of the hint, and the field keeps the focus when it comes or goes.

## Do and don't

- Do give every field a `label`. The placeholder is gone once someone types.
- Do use `hint` for a rule people need before they type: "At least 8 letters".
- Do pick the right keyboard: `KeyboardType.Email` for an address, `KeyboardType.Decimal` for an amount.
- Don't show an error while someone is still typing for the first time. Check when the form is saved.
- Don't say only that something is wrong. Say what to do: "Add the part after the @".

## Accessibility

- TalkBack reads the label together with the text in the field, and then the hint or the error.
- `FieldLabel` is only a text. Use it above a control that has no `label` of its own.
- Give an `IconBtn` in `trailing` a label that says what it does: "Show password".
- With `singleLine` a long text moves sideways. Without it the field grows.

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

### FieldLabel

The small label above a control that has no label of its own.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### FieldSize

How tall a text field is; keep `Md` unless the field sits in a dense row or stands alone.

Values: `Sm`, `Md`, `Lg`.
