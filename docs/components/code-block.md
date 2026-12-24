---
title: Code block
group: Content
summary: Shows code to read and copy, with syntax colours.
names: [code_block]
also: [snippet, syntax highlighting, pre]
related: [text, keyboard-hint]
since: 0.2.0
---

## Example

![Three lines of Rust in colour with a copy button at the top right](images/code-block-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let code = [
    "// Four days, starting on a Friday.",
    r#"let trip = Trip::new("Oslo").days(4);"#,
    r#"println!("{}", trip.price());"#,
];
let block = code_block("trip", code.join("\n"), "rust", &c);
```
<!-- end -->

</details>

## Variants

A long line scrolls sideways.

![A long line of JSON that is cut at the edge](images/code-block-wide-light.png)

<details>
<summary>Code</summary>

<!-- code: wide -->
```rust
let line =
    r#"{ "trip": "Oslo", "days": 4, "hotel": "Harbour Hotel", "train": "08:25 from Bergen", "museum": "10:00" }"#;
let block = code_block("json", line, "json", &c);
```
<!-- end -->

</details>

## When to use

- For code, a command or a file that people read or copy

## When not to use

- The `Editor` of gpui-kit, for code people change
- `tokens::FONT_CODE`, for a name in a sentence

## Do and don't

- Do name the language, or the code has one colour.
- Don't put a `$` before a command. It is copied too.

## Accessibility

Tab reaches the copy button. A press shows a check, and a screen reader says "Copied".

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `code_block(id, code, language, c)` | Code to read and copy, with the colours of its language, such as "rust". Long lines scroll sideways. The colours need gpui-kit's feature for the language, such as `tree-sitter-rust`. |
<!-- end -->

</details>
