---
title: Slider
group: Fields
summary: Sets an amount between two ends by dragging or with the keys.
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

### Two ends

For a lowest and a highest value, give the state two values. It then has two handles.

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

### Disabled

Use `disabled` when the amount cannot be changed now.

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

- For an exact number, use a [number field](number-field.md).
- For up to four fixed values, use a [segmented control](segmented-control.md).

## Do and don't

- Do let the change show at once.
- Do choose a step that makes sense.
- Don't make the range so large that a small move jumps far.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next handle. |
| <kbd>←</kbd>, <kbd>→</kbd>, <kbd>↑</kbd>, <kbd>↓</kbd> | Moves it by a step. |
| <kbd>Page Up</kbd>, <kbd>Page Down</kbd> | Moves it by ten steps. |
| <kbd>Home</kbd>, <kbd>End</kbd> | Moves it as far as it can go. Two handles never pass each other. |

## Accessibility

A screen reader says the label, the help and the value of each handle.

## API

<details>
<summary>API</summary>

<!-- api -->
### Field

A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there.

| Name | What it does |
| --- | --- |
| `Field::slider(label, state)` | A number between two ends, or two of them, by dragging or with the keys. Tab stops at each handle. `number_text` writes it, and the track keeps its width at every value. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field, which a screen reader says after the label. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. A screen reader says it as it comes, and with the field when the user comes back to it. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
<!-- end -->

</details>
