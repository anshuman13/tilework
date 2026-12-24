---
title: Text area
group: Fields
summary: Takes text over several lines.
names: [Field::area]
also: [textarea, multiline input]
related: [text-field, dialog]
since: 0.1.0
---

## Example

![A field called Notes with room for three lines](images/text-area-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Note {
    text: Entity<TextareaState>,
}

impl Note {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Three rows at first, and up to eight as the text grows.
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder("What to remember")
        });
        Self { text }
    }
}

impl Render for Note {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::area("Notes", &self.text)
    }
}
```
<!-- end -->

</details>

## States

![A Message field with an error, and a faded House rules field](images/text-area-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::area("Message", &long).error(Some("Leave out the platform, it can change")))
    .child(Field::area("House rules", &fixed).disabled(true))
```
<!-- end -->

</details>

## When to use

- For notes and messages

## When not to use

- A text field, for a name or a title
- gpui-kit's editor, for code

## Do and don't

- Do make it as high as the text you expect.
- Do keep the text when saving fails.

## Keyboard

Enter makes a new line, so give a button that saves.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::area(label, state)` | Text over more lines. The state says how many it shows, with `rows` or `auto_grow`. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. The value keeps 96px: a longer plain text is cut and shows in full in a tooltip. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. A long one is cut as in `prefix`. |
<!-- end -->

</details>
