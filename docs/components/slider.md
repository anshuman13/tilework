---
title: Slider
group: Fields
summary: Sets an amount between two ends by dragging.
names: [Field::slider]
also: [range]
related: [number-field, progress]
since: 0.1.0
---

## Example

![A slider called Volume with 40 at its right](images/slider-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Player {
    volume: Entity<SliderState>,
}

impl Player {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            volume: cx.new(|_| SliderState::new().min(0.).max(100.).step(5.).default_value(40.)),
        }
    }
}

impl Render for Player {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Field::slider("Volume", &self.volume)
    }
}
```
<!-- end -->

</details>

## Variants

A state with two values has two handles.

![Price of a night from 500 to 1,800, with two handles](images/slider-range-light.png)

<details>
<summary>Code</summary>

<!-- code: range -->
```rust
let price = window.use_keyed_state("price", cx, |_, _| {
    SliderState::new()
        .min(0.)
        .max(3000.)
        .step(100.)
        .default_value(500.0..1800.0)
});
Field::slider("Price of a night", &price)
```
<!-- end -->

</details>

## States

![A faded slider](images/slider-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
Field::slider("Volume", &volume)
    .disabled(true)
```
<!-- end -->

</details>

## When to use

- For an amount that need not be exact, such as volume

## When not to use

- A number field, for an exact number
- A segmented control, for under five steps

## Do and don't

- Do let the change show at once.
- Do choose a step that makes sense.

## Keyboard

The arrow keys move the handle by one step.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field::slider(label, state)` | A number between two ends, or two of them, by dragging or with the arrow keys. `number_text` writes it. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". A screen reader says plain text after the label. |
<!-- end -->

</details>
