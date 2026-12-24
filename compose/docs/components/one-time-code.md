---
title: One-time code
group: Input
summary: A short code from a message, one box for each digit.
names: [CodeField]
related: [text-field, number-field]
since: 0.1.0
---

## When to use

- For a code that people get in a message or an app, usually six digits.

## When not to use

- For a password, use a [text field](text-field.md) with `KeyboardType.Password`.
- For a code with letters, use a `TextField`.
- For a count, use a [number field](number-field.md).

## Example

![A code of six digits with the first three filled in](images/one-time-code-example-light.png)

<!-- code: CodeFieldSample -->
```kotlin
var code by remember { mutableStateOf("204") }
CodeField(code, { code = it }, label = "Code from the message", onDone = { })
```
<!-- end -->

## States

From top to bottom: half typed, with an error, and a short one that is off. `onDone` runs each time the last digit is in, so also after a correction. `length` sets the number of digits.

![A code that is half typed, a full one with an error, and a short one that is off](images/one-time-code-states-light.png)

## Do and don't

- Do check the code in `onDone`, so nobody has to press a button.
- Do say where the code was sent.
- Do offer a new code when the old one has run out.
- Don't clear the boxes when a code is wrong. Show the error and let people correct it.

## Accessibility

- It is one field for TalkBack, with the `label` as its name.
- A pasted code is taken as a whole. Everything that is not a digit is left out.
- The digits run from left to right in every language.

## API

### CodeField

A one-time code of `length` digits, one box for each; `onDone` gets the code when the last digit is in.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `String` | required | The digits so far. |
| `onValueChange` | `(String) -> Unit` | required | Gets the digits after every change. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `length` | `Int` | `6` | How many digits the code has. |
| `onDone` | `((String) -> Unit)?` | `null` | Gets the code when the last digit is in. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `error` | `String?` | `null` | What is wrong, in red below it in place of the hint. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
