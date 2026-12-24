---
title: Checkbox
group: Controls
summary: Turns one thing on or off, or picks several from a list.
names: [Checkbox, kit::check]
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

Pass `None` when only some of the boxes below are on.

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

## States

![A box that is off, a red one, and a faded one that is on](images/checkbox-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_16)
    .child(Checkbox::new("off", "Off", false))
    .child(Checkbox::new("wrong", "Wrong", false).invalid(true))
    .child(Checkbox::new("fixed", "Disabled", true).disabled(true))
```
<!-- end -->

</details>

## When to use

- For a yes or no that is saved with a button
- To pick any number from a short list

## When not to use

- A switch, if it works at once
- A radio group, to pick exactly one

## Do and don't

- Do write what is true when it is ticked.
- Do say beside a red box what is wrong.

## Keyboard

Tab reaches each box and Space changes it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Checkbox` | A box that is on or off by itself, with its text. Use a `Switch` for what works at once. |
| `Checkbox::new(id, label, on)` | `on` is a `bool`, or `None` when some of the boxes below it are on and some is not. |
| `.help(text)` | A muted line under the text. |
| `.disabled(disabled)` | Cannot be changed now. Tab passes it. If it has the focus by then, it keeps it. |
| `.invalid(invalid)` | Marks it as wrong, such as terms that are not accepted. |
| `.on_change(set)` | What a press does, with the new value. A box that was half on goes on. |
| `kit::check(done, c)` | The round check of a task row; done fills it with the primary colour and a tick. A screen reader is told the state with the row around it, unless that row has an `aria_toggled`. |
<!-- end -->

</details>
