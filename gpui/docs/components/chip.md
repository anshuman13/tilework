---
title: Chip
group: Controls
summary: Turns a filter on or off with one click.
names: [kit::chip]
also: [toggle, filter chip, filter group, filter button]
related: [checkbox, tag, segmented-control]
since: 0.1.0
---

## Example

![Direct is filled, With a bed and Refundable have a border](images/chip-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Search {
    on: [bool; 3],
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let chips = ["Direct", "With a bed", "Refundable"].into_iter().enumerate();
        let chips = chips.map(|(i, name)| {
            kit::chip(i, name, self.on[i], &c).on_click(cx.listener(move |search, _, _, cx| {
                search.on[i] = !search.on[i];
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(tokens::SPACE_8).children(chips)
    }
}
```
<!-- end -->

</details>

## Variants

### Over a list

Place the chips right over the list they narrow, in a row that wraps with `flex_wrap`.

![The chips Direct and With a bed over a list of two trains. Direct is on](images/chip-list-light.png)

<details>
<summary>Code</summary>

<!-- code: list -->
```rust
let chips = div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_8)
    .child(kit::chip("direct", "Direct", true, &c))
    .child(kit::chip("bed", "With a bed", false, &c));
let trains = [("08:25", "Direct, 6 h 40 min"), ("23:03", "Direct, 7 h 55 min")].map(|(time, about)| {
    kit::row(time, &c)
        .child(kit::lines(time, Some(about.into()), &c))
        .into_any_element()
});
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_12)
    .child(chips)
    .child(kit::list(trains.into(), kit::ROW_PAD, &c))
```
<!-- end -->

</details>

## States

### On and off

The third value of `kit::chip` says whether it is on. A filled one narrows the list.

![Direct is on and filled, Refundable is off and has a border](images/chip-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_8)
    .child(kit::chip("on", "Direct", true, &c))
    .child(kit::chip("off", "Refundable", false, &c))
```
<!-- end -->

</details>

## When to use

- To narrow a list by things that can be on together

## When not to use

- When only one can be on, use a [segmented control](segmented-control.md).
- For a property that cannot be clicked, use a [tag](tag.md).
- For an action, use a [button](button.md).

## Do and don't

- Do keep the text to one or two words.
- Don't mix filters and actions in one row.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next chip. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Turns it on or off. |

## Accessibility

A screen reader says the text and whether the chip is on.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::chip(id, text, on, c)` | A filter chip: muted outline, filled when chosen. Tab reaches it, and Enter or Space presses it. A name longer than the row is cut and shows in full in a tooltip. Give a row of chips `flex_wrap`. |
<!-- end -->

</details>
