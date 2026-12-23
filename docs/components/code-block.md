---
title: Code block
group: Marks and content
summary: Code to read and copy, with the colours of its language.
names: [code_block]
related: [text, keyboard-hint]
since: 0.2.0
---

## When to use

- For code, a command or a file that people read or copy.

## When not to use

- For code people change. That is gpui-kit's `Editor`.
- For a name inside a sentence. Use `tokens::FONT_CODE` on that word.

## Example

![Three lines of Rust in colour with a copy button at the top right](images/code-block-example-light.png)

<!-- code: example -->
```rust
    let code = r#"// Four days, starting on a Friday.
let trip = Trip::new("Oslo").days(4);
println!("{}", trip.price());"#;
    let block = code_block("trip", code, "rust", &c);
```
<!-- end -->

## Variants

A long line keeps its length, and the block scrolls sideways.

![A long line of JSON that is cut at the edge](images/code-block-wide-light.png)

<!-- code: wide -->
```rust
let line =
    r#"{ "trip": "Oslo", "days": 4, "hotel": "Harbour Hotel", "train": "08:25 from Bergen", "museum": "10:00" }"#;
let block = code_block("json", line, "json", &c);
```
<!-- end -->

## Do and don't

- Do name the language. Without it the code has one colour.
- Do keep an example short enough to see at once.
- Don't put a prompt such as `$` before a command. It would be copied too.

## Accessibility

- The text can be selected. The copy button is reached with Tab and has a name.
- All colours of code pass 4.5 to 1 on the block.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `code_block(id, code, language, c)` | Code to read and copy, with the colours of its language, such as "rust". Long lines scroll sideways. The colours need gpui-kit's feature for the language, such as `tree-sitter-rust`. |
<!-- end -->
