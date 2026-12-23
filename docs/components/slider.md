---
title: Slider
group: Fields
summary: Sets an amount between two ends by dragging.
names: [Field::slider]
related: [number-field, progress]
since: 0.1.0
---

## When to use

- For an amount whose exact number matters little, such as volume or zoom.
- For a lowest and a highest value, such as a price.

## When not to use

- When the exact number matters, use a number field.
- For fewer than about five steps, use a segmented control.

## Example

![A slider called Volume with 40 at its right](images/slider-example-light.png)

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

## Variants

A state with two values has two handles.

![Price of a night from 500 to 1,800, and a faded slider](images/slider-range-light.png)

<!-- code: range -->
```rust
let price = window.use_keyed_state("price", cx, |_, _| {
    SliderState::new()
        .min(0.)
        .max(3000.)
        .step(100.)
        .default_value(500.0..1800.0)
});
let field = Field::slider("Price of a night", &price);
```
<!-- end -->

## Do and don't

- Do let the change show at once.
- Do choose a step that makes sense. Nobody needs 1,234 as the highest price of a hotel.

## Accessibility

- The arrow keys move the handle by one step.
- The number beside the slider is written with `Hooks::number_text`, so it follows the user's language.

## API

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
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
<!-- end -->
