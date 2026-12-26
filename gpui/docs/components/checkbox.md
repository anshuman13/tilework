---
title: Checkbox
group: Controls
summary: Turns one thing on or off, or picks several from a list.
names: [Checkbox, kit::check, kit::pick_mark]
also: [check box, tick box, checkbox group]
related: [switch, radio-group, chip]
since: 0.1.0
---

## Example

![A ticked box called Send me a copy](images/checkbox-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Share {
    copy: bool,
}

impl Render for Share {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("copy", "Send me a copy", self.copy).on_change(cx.listener(|share, on, _, cx| {
            share.copy = *on;
            cx.notify();
        }))
    }
}
```
<!-- end -->

</details>

## Variants

### Some of a group

When only some of the boxes below are on, the one over them shows a dash. Pass `None` for it.

![Everything has a dash. Under it Passport is ticked and Tickets is not](images/checkbox-some-light.png)

<details>
<summary>Code</summary>

<!-- code: some -->
```rust
struct Packing {
    packed: [bool; 2],
}

impl Render for Packing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `None` when some are on and some are not.
        let [first, second] = self.packed;
        let all = (first == second).then_some(first);
        let every = cx.listener(|list, on, _, cx| {
            list.packed = [*on; 2];
            cx.notify();
        });
        let things = ["Passport", "Tickets"];
        let boxes = things.into_iter().enumerate().map(|(i, name)| {
            Checkbox::new(name, name, self.packed[i]).on_change(cx.listener(move |list, on, _, cx| {
                list.packed[i] = *on;
                cx.notify();
            }))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_4)
            .child(Checkbox::new("all", "Everything", all).on_change(every))
            .child(div().flex().flex_col().pl(tokens::SPACE_24).children(boxes))
    }
}
```
<!-- end -->

</details>

### Tasks

In a list of things to do, `kit::check` is the box alone, for a row that has its own text.

![Two tasks: Book the train is done, Call the hotel is not](images/checkbox-task-light.png)

<details>
<summary>Code</summary>

<!-- code: task -->
```rust
let rows = [("Book the train", true), ("Call the hotel", false)].map(|(name, done)| {
    kit::row(name, &c)
        .role(Role::CheckBox)
        .aria_label(name)
        .aria_toggled(done.into())
        .child(kit::check(done, &c))
        .child(kit::lines(name, None, &c))
        .into_any_element()
});
kit::list(rows.into(), kit::LEAD_INSET, &c)
```
<!-- end -->

</details>

### Answers

`kit::pick_mark` is the mark alone before an answer in a row: round, or a box where several can be on.

![Two answers: By train is picked, By plane is not](images/checkbox-answers-light.png)

<details>
<summary>Code</summary>

<!-- code: answers -->
```rust
let rows = [("By train", "Seven hours", true), ("By plane", "One hour", false)].map(|(name, about, on)| {
    kit::row(name, &c)
        .role(Role::RadioButton)
        .aria_label(name)
        .aria_toggled(on.into())
        .child(kit::pick_mark(on, false, &c))
        .child(kit::lines(name, Some(about.into()), &c))
        .into_any_element()
});
kit::list(rows.into(), kit::LEAD_INSET, &c)
```
<!-- end -->

</details>

## States

### Off, wrong and disabled

Use `invalid` when a box has to be ticked first, with the reason under it, and `disabled` when it cannot be changed.

![A box that is off, a red one with the reason under it, and a faded one that is on](images/checkbox-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let wrong = div()
    .child(Checkbox::new("terms", "I accept the terms", false).invalid(true))
    .child(
        div()
            .text_size(tokens::TEXT_SMALL)
            .text_color(c.err)
            .child("Accept the terms to book"),
    );
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_12)
    .child(Checkbox::new("off", "Send me a copy", false))
    .child(wrong)
    .child(Checkbox::new("fixed", "Breakfast, which is included", true).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a yes or no that is saved with a button
- To pick any number from a short list

## When not to use

- When it works at once, use a [switch](switch.md).
- To pick exactly one, use a [radio group](radio-group.md).
- To pick several from a long list, use a [combobox](combobox.md).

## Do and don't

- Do write what is true when it is ticked.
- Do say beside a red box what is wrong.
- Don't write a label with "not" in it.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next box. |
| <kbd>Space</kbd> | Ticks it or takes the tick away. |

## Accessibility

A screen reader says the label, and whether the box is on, off or in between.

## API

<details>
<summary>API</summary>

<!-- api -->
### Checkbox

A box that is on or off by itself, with its text. Use a `Switch` for what works at once.

| Name | What it does |
| --- | --- |
| `Checkbox::new(id, label, on)` | `on` is a `bool`, or `None` when some of the boxes below it are on and some is not. |
| `.help(text)` | A muted line under the text. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.invalid(invalid)` | Marks it as wrong, such as terms that are not accepted. |
| `.on_change(set)` | What a press does, with the new value. A box that was half on goes on. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::check(done, c)` | The round check of a task row; done fills it with the primary colour and a tick. A screen reader is told the state with the row around it, unless that row has an `aria_toggled`. |
| `kit::pick_mark(on, several, c)` | The mark before an answer in a card of its own: round, or with `several` a box that others can be on beside. The card tells a screen reader whether it is picked. In a form, use `Choices::radio` or a `Checkbox`. |
<!-- end -->

</details>
