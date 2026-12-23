---
title: Accessibility
group: Foundations
summary: Make an app work without a mouse, without colour and with a screen reader.
also: [a11y, screen reader, wcag, aria]
related: [keyboard, colour, status, writing]
since: 0.2.0
---

## Example

![Three trains with a red Cancelled, an amber 12 min late and a green On time](images/accessibility-colour-light.png)

<details>
<summary>Code</summary>

<!-- code: colour -->
```rust
let trains = [
    ("Bergen", "Cancelled", Tone::Err),
    ("Trondheim", "12 min late", Tone::Warn),
    ("Stavanger", "On time", Tone::Ok),
];
let rows = trains.map(|(to, state, tone)| {
    kit::row(to, &c)
        .aria_label(format!("{to}, {state}"))
        .child(kit::lines(to, None, &c))
        .child(Tag::new(to, state).tone(tone))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## What your app has to do

- Name a row and its state in its `aria_label`. Without one it has the title of its `kit::lines`.
- Put a sentence or a table beside a chart or picture.
- Test your own colours with `contrast::check`.

## Do and don't

- Do try each page with only the keys, and with a screen reader.
- Don't point by colour or place alone, such as "the red one".
- Don't let a message that needs an answer go away by itself.
- Don't put a plain string in your own `div`. `text!` can be read out.
