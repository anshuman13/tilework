---
title: Dialog
group: Over the page
summary: Holds a short task over the page until the user finishes or closes it.
names: [Modal]
also: [modal, overlay, lightbox]
related: [confirm-dialog, sheet, popover]
since: 0.1.0
---

## Example

![A dialog called New trip over a faded page, with a Name field and the buttons Cancel and Make trip](images/dialog-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trips {
    name: Entity<InputState>,
    asks: bool,
}

impl Trips {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo")),
            asks: false,
        }
    }

    fn ask(&mut self, asks: bool, cx: &mut Context<Self>) {
        self.asks = asks;
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let new = Button::new("new", "New trip").on_click(cx.listener(|trips, _, _, cx| trips.ask(true, cx)));
        let dialog = self.asks.then(|| {
            let close = || cx.listener(|trips, _: &ClickEvent, _, cx| trips.ask(false, cx));
            Modal::new("new-trip", "New trip", close())
                .held()
                .focus(&self.name.focus_handle(cx))
                .child(Field::text("Name", &self.name))
                .button(Button::new("cancel", "Cancel").on_click(close()))
                .button(Button::new("make", "Make trip").primary().on_click(close()))
        });
        div().flex().child(new).children(dialog)
    }
}
```
<!-- end -->

</details>

## When to use

- For a short form

## When not to use

- A confirm dialog, before deleting
- A sheet, for a longer form

## Do and don't

- Do name the button after what it does: "Make trip".
- Do use `held` for a form, so a click beside it loses nothing.
- Don't open a dialog from a dialog.

## Keyboard

Tab stays inside, Escape closes, and the focus goes back. The arrow keys scroll a long text.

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
