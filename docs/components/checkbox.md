---
title: Checkbox
group: Controls
summary: Turns one thing on or off, or picks several from a list.
names: [Checkbox, kit::check]
related: [switch, radio-group, chip]
since: 0.1.0
---

## When to use

- For a yes or no in a form that is saved with a button.
- To pick any number of things from a short list.
- For one box that stands for several others, which can be partly on.

## When not to use

- For a setting that works at once, use a switch.
- To pick exactly one, use a radio group.
- To filter a list, use chips.

## Example

![A ticked box called Send me a copy, with a muted line under it](images/checkbox-example-light.png)

<!-- code: example -->
```rust
struct Share {
    copy: bool,
}

impl Render for Share {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("copy", "Send me a copy", self.copy)
            .help("It goes to your own address")
            .on_change(cx.listener(|share, on, _, cx| {
                share.copy = *on;
                cx.notify();
            }))
    }
}
```
<!-- end -->

## Variants

Pass `None` when some of the boxes below are on and some are off. A press then turns all of them on.

![Everything has a dash. Under it Passport is ticked, Tickets and Charger are not](images/checkbox-some-light.png)

<!-- code: some -->
```rust
struct Packing {
    packed: [bool; 3],
}

impl Render for Packing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // `None` when some are on and some are not.
        let all = self.packed.iter().all(|on| *on == self.packed[0]);
        let all = all.then_some(self.packed[0]);
        let every = cx.listener(|list, on, _, cx| {
            list.packed = [*on; 3];
            cx.notify();
        });
        let things = ["Passport", "Tickets", "Charger"];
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

`kit::check` is the round mark of a task. It only draws the mark, so the row has to tell what it is and handle the click.

![Two tasks: Book the train is done, Call the hotel is not](images/checkbox-task-light.png)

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

## States

![Boxes that are off, on, partly on and wrong, and two disabled ones](images/checkbox-states-light.png)

`invalid` makes the box red. Say beside it what is wrong.

## Do and don't

- Do write what is true when the box is ticked: "Send me a copy".
- Don't write it as a denial, such as "Don't send a copy".

## Accessibility

- Tab reaches each box and Space changes it. A click on the text does too.
- A screen reader says the text, the state (also when it is partly on) and the help.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Checkbox` | A box that is on or off by itself, with its text. Use a `Switch` for what works at once. |
| `Checkbox::new(id, label, on)` | `on` is a `bool`, or `None` when some of what it stands for is on and some is not. |
| `.help(text)` | A muted line under the text. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.invalid(invalid)` | Marks it as wrong, such as terms that are not accepted. |
| `.on_change(set)` | What a press does, with the new value. A box that was half on goes on. |
| `kit::check(done, c)` | The round check of a task row; done fills it with the primary colour and a tick. |
<!-- end -->
