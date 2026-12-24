---
title: Sheet
group: Over the page
summary: Shows a panel at the right of the window, over the page.
names: [Modal]
also: [drawer, flyout, side panel, side sheet]
related: [dialog, popover, page]
since: 0.1.0
---

## Example

![A panel called Filters at the right with a switch and a Done button. The page at the left is faded](images/sheet-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trips {
    open: bool,
    mine: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let show = |open: bool| {
            cx.listener(move |trips, _: &ClickEvent, _, cx| {
                trips.open = open;
                cx.notify();
            })
        };
        let sheet = self.open.then(|| {
            let mine = cx.listener(|trips, on, _, cx| {
                trips.mine = *on;
                cx.notify();
            });
            Modal::new("filters", "Filters", show(false))
                .side()
                .width(px(300.))
                .child(Switch::new("mine", "Only mine", self.mine).on_change(mine))
                .button(Button::new("done", "Done").primary().on_click(show(false)))
        });
        div()
            .flex()
            .child(Button::new("filter", "Filters").on_click(show(true)))
            .children(sheet)
    }
}
```
<!-- end -->

</details>

## When to use

- For filters or details that do not fit in a popover
- For a form too high for a dialog

## When not to use

- A dialog, for a short question
- A split, to keep using the page beside it

## Do and don't

- Do let filters work at once.
- Do use `held` when it holds a form.

## Keyboard

Tab stays inside, Escape closes, and the focus goes back.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Modal` | Content over the whole window, in the middle or as a panel at the `side`. Tab stays in it, and Escape, its close button or a click beside it closes it. What does not fit in the window scrolls, and the buttons stay. Draw it for as long as it is open; the focus goes back when it is gone. A question with two answers is `kit::dialog`. |
| `Modal::new(id, title, close)` | A dialog with this title. `close` runs when the user closes it: stop drawing it then. Escape and a click beside it come as an empty `ClickEvent`. |
| `.text(text)` | A line under the title that says what this is for. |
| `.side()` | A panel over the full height at the right of the window. |
| `.width(width)` | Wider or narrower than a question. It is at most as wide as the window. |
| `.held()` | A click beside it does not close it, for a form that would lose what was typed. |
| `.focus(field)` | Puts the focus here when it opens, such as in its first field: `.focus(&name.focus_handle(cx))`. The focus goes back all the same when it closes, which it does not when the app moves it itself. |
| `.button(button)` | A button at its foot. The main one comes last. |
<!-- end -->

</details>
