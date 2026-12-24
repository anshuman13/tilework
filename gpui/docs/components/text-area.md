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

### Wrong and disabled

Say what is wrong with `error`, and turn the field off with `disabled`.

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

- For a name or a title, use a [text field](text-field.md).
- For code that people change, use the `Editor` of gpui-kit.

## Do and don't

- Do make it as high as the text you expect.
- Do keep the text when saving fails.
- Don't save when the user presses Enter.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the field. |
| <kbd>Enter</kbd> | Starts a new line, so give a button that saves. |

## Accessibility

A screen reader says the help or the error after the label.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::area(label, state)` | Text over more lines. The state says how many it shows, with `rows` or `auto_grow`. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
<!-- end -->

</details>
