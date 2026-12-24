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

- For a whole number with a small range, use a [number field](number-field.md).
- For a day or a time, use a [date field](date-field.md) or a [time field](time-field.md).
- For one of a known list, use a [select](select.md), or a [combobox](combobox.md) when the list is long.
- To search a list, use a [search field](search-field.md).
- For one line that is asked for by itself, such as a new name, use a [text dialog](text-dialog.md).

## Example

Set `singleLine`, or Enter adds a line.

![A field called Name with "Garden plan" in it and a hint below](images/text-field-example-light.png)

<!-- code: TextFieldSample -->
```kotlin
var name by remember { mutableStateOf("Garden plan") }
TextField(
    name,
    { name = it },
    label = "Name",
    hint = "Shown in the list",
    singleLine = true
)
```
<!-- end -->

## Variants

### Icon and button

An icon before the text says what belongs in the box, and a button after it acts on the text. Pass them as `leading` and `trailing`. A password is hidden when the keyboard type is `KeyboardType.Password`.

![A password with a lock before it and an eye after it](images/text-field-icon-and-button-light.png)

<!-- code: TextFieldEndsSample -->
```kotlin
var password by remember { mutableStateOf("sesame") }
TextField(
    password,
    { password = it },
    label = "Password",
    singleLine = true,
    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
    leading = { TileworkIcon("lock") },
    trailing = { IconBtn("eye", label = "Show password", onClick = {}) }
)
```
<!-- end -->

### Sizes

Take the small one only for a dense row, and the large one for a question that stands alone. `Sm` is 40dp high, `Md` 48dp and `Lg` 56dp.

![A small, a medium and a large field](images/text-field-sizes-light.png)

<!-- code: TextFieldSizesSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    TextField("Two packs", {}, singleLine = true, size = FieldSize.Sm)
    TextField("Garden plan", {}, singleLine = true)
    TextField("What do you want to plant?", {}, singleLine = true, size = FieldSize.Lg)
}
```
<!-- end -->

### Round

For a box that stands alone, such as the one under a chat. Set `pill`.

![An empty field with round ends that says "Write to Noor"](images/text-field-round-light.png)

<!-- code: TextFieldPillSample -->
```kotlin
var message by remember { mutableStateOf("") }
TextField(message, { message = it }, placeholder = "Write to Noor", pill = true)
```
<!-- end -->

## States

### Empty, filled, off

The placeholder shows while the field is empty, and a hint stays below it. One that is off is faded and cannot be changed.

![An empty field, a filled one with a hint, and one that is off](images/text-field-empty-filled-off-light.png)

### Error

The error takes the place of the hint, and the field keeps the focus when it comes or goes.

![An email address with an error below it](images/text-field-with-an-error-light.png)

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
