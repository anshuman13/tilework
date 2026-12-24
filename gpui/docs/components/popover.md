---
title: Popover
group: Over the page
summary: Shows more details beside a button when it is clicked.
names: [popover, Popover]
also: [overlay, popup, rich tooltip]
related: [tooltip, hover-card, menu, sheet]
since: 0.1.0
---

## Example

![A button that says 4,200 in all, with an open card under it that lists train, hotel and museum](images/popover-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let price = popover("price", Button::new("why", "4,200 in all"), |_, cx| {
    let c = Theme::of(cx).c;
    div()
        .w(px(220.))
        .child(facts([("Train", "1,400"), ("Hotel", "2,500"), ("Museum", "300")], &c))
});
```
<!-- end -->

</details>

## Variants

### With settings

For a few settings that work at once, put their controls in the card.

![A button called Show on the map, with a card under it that has the switches Hotels and Train stations](images/popover-settings-light.png)

<details>
<summary>Code</summary>

<!-- code: settings -->
```rust
struct Map {
    on: [bool; 2],
}

impl Render for Map {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let map = cx.entity();
        let on = self.on;
        let shown = popover("shown", Button::new("show", "Show on the map"), move |_, _| {
            let switches = ["Hotels", "Train stations"].into_iter().enumerate().map(|(i, name)| {
                let map = map.clone();
                Switch::new(name, name, on[i]).on_change(move |on, _, cx| {
                    map.update(cx, |map, cx| {
                        map.on[i] = *on;
                        cx.notify();
                    });
                })
            });
            div()
                .flex()
                .flex_col()
                .w(px(220.))
                .gap(tokens::SPACE_8)
                .children(switches)
        });
        div().flex().child(shown)
    }
}
```
<!-- end -->

</details>

## When to use

- For details or a few settings of one button

## When not to use

- For one short text, use a [tooltip](tooltip.md).
- For actions, use a [menu](menu.md).
- For a form, use a [dialog](dialog.md).

## Do and don't

- Do keep it small.
- Don't open a popover from a popover.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Opens it, and the focus goes into it. |
| <kbd>Tab</kbd>, <kbd>Shift</kbd> <kbd>Tab</kbd> | Stays in it, and scrolls a long one. |
| <kbd>Escape</kbd> | Closes it. |

## Accessibility

The focus goes back to the button when it closes.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `popover(id, trigger, content)` | Content that opens at a button and stays until Escape, a click beside it or another press of the button. The focus goes into it, Tab stays in it, and the focus goes back when it closes. It scrolls when it is higher than the window. |

### Popover

What `popover` returns. Its style is that of the card.

| Name | What it does |
| --- | --- |
| `.label(label)` | What a screen reader calls it. Without this it has the name of its `Button` or `IconButton`; give one to a popover at any other button. |
| `.anchor(anchor)` | The corner of the card that stands at the button. At first it is the top left, so the card opens under the button. |
| `.open(open)` | Opens and closes it from the app, such as from a button inside it. Keep the value up to date with `on_open_change`. |
| `.on_open_change(change)` | Runs when the user opens or closes it, with whether it is open now. |
<!-- end -->

</details>
