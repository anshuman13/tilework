---
title: Help
group: Patterns
summary: How to explain something on the page where people need it.
also: [onboarding, hint, tour, documentation]
related: [tooltip, popover, sheet, text-field]
since: 0.2.0
---

## How it works

![The field Booking code, and under it where to find the code](images/help-field-light.png)

<details>
<summary>Code</summary>

<!-- code: field -->
```rust
Field::text("Booking code", &code)
    .help("In the email from the hotel, on the first line")
```
<!-- end -->

</details>

- **Write a better label first.** Many fields then need no help.
- **Say it in one sentence** under the field.
- **Put what everyone must know** on the page itself.

### An idea

The button asks the question, and the link opens the longer text.

![The button What is a shared trip? with a popover open under it: a sentence and a link](images/help-concept-light.png)

<details>
<summary>Code</summary>

<!-- code: concept -->
```rust
let what = Button::new("what", "What is a shared trip?").quiet().icon("question");
let help = popover("help", what, |_, cx| {
    let c = Theme::of(cx).c;
    div()
        .w(px(280.))
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child("Everyone you invite can change the plan. Only you can delete it.")
        .child(
            div()
                .flex()
                .text_color(c.accent)
                .child(Link::new("more", "Read about sharing").url("https://example.com/sharing")),
        )
});
```
<!-- end -->

</details>

## When to use

- `Field::help`, for what to type
- A `popover`, for an idea in two or three sentences
- `Modal::side`, for a list to look things up in

## Do and don't

- Do give the answer first, then why.
- Don't put a rule, a link or a button in a tooltip.
- Don't put a question mark beside every field.

## Accessibility

- Only what Tab reaches shows its tooltip to the keyboard, so say what matters elsewhere too.
- A screen reader says help with its field, except in `Field::new`.
- Escape closes a popover or panel, and the focus goes back.
