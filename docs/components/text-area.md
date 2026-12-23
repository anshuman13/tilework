---
title: Text area
group: Fields
summary: Takes text over several lines.
names: [Field::area]
related: [text-field, dialog]
since: 0.1.0
---

## When to use

- For notes and messages.

## When not to use

- For a name or a title, use a text field.
- For code, use gpui-kit's editor.

## Example

![A field called Notes with room for three lines and a line of help](images/text-area-example-light.png)

`auto_grow` grows with the text. `rows` is a fixed height.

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
        Field::area("Notes", &self.text).help("Only you can read them")
    }
}
```
<!-- end -->

## States

![A Message field with an error, and a faded House rules field](images/text-area-states-light.png)

The states are those of a text field.

## Do and don't

- Do make it as high as the text you expect.
- Do keep the text when saving fails.

## Accessibility

- Enter makes a new line, so give a button that saves.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::area(label, state)` | Text over more lines. The state says how many it shows, with `rows` or `auto_grow`. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
