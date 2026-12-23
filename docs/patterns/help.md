---
title: Help
group: Patterns
summary: Explains a word, a field or an idea where the question comes up.
related: [tooltip, popover, sheet, text-field]
since: 0.2.0
---

## When to use

- When people stop at the same place, and a clearer label does not solve it.

## When not to use

- When the label can say it. Change the label first.
- For what everyone must know before they go on. Write it on the page.

## How it works

Take the smallest one that holds the answer.

| What is explained | Where | Length |
| --- | --- | --- |
| What an icon does, or a short word | `tip` | a few words |
| What to type | `Field::help` | one sentence |
| An idea, such as what sharing means | `popover` at a quiet button | two or three sentences and a link |
| A list to look things up in, such as search words | `Modal::side` | as long as needed |
| What the lines of a chart are | its own legend | the names |
| What a whole new page is for | `kit::empty_state` | one sentence and a button |

### At a field

![The field Booking code, with an example in it and under it where to find the code](images/help-field-light.png)

<!-- code: field -->
```rust
Field::text("Booking code", &code)
    .help("In the email from the hotel, on the first line")
```
<!-- end -->

### An idea

![The button What is a shared trip? with a popover open under it: two sentences and a link](images/help-concept-light.png)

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
        .child("Everyone you invite sees the plan and can add to it. Only you can delete it.")
        .child(
            div()
                .flex()
                .text_color(c.accent)
                .child(Link::new("more", "Read about sharing").url("https://example.com/sharing")),
        )
});
```
<!-- end -->

The button says the question, so people know what they will get before they press it. The link opens the longer text.

### Something to look up

Open it as a panel at the side, so the field it is about stays in sight. Start with examples that can be copied, then the rest in
groups.

## Do and don't

- Do write for someone in the middle of a task: the answer first, then why.
- Do put the help beside the thing it is about.
- Don't hide a rule in a tooltip. It is gone when the user types.
- Don't put a link or a button in a tooltip. The pointer cannot reach it.
- Don't put a question mark beside every field. If all need help, the form needs other words.
- Don't lay a tour over the page. It is closed before it is read.

## Accessibility

- A tooltip opens for the pointer. Anything a person has to know must stand somewhere else too.
- Escape closes a popover or a panel, and the focus goes back to its button.
