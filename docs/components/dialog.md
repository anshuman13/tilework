---
title: Dialog
group: Over the page
summary: Holds a short task over the page until the user finishes or closes it.
names: [Modal]
related: [confirm-dialog, sheet, popover]
since: 0.1.0
---

## When to use

- For a short form that must be finished or cancelled.

## When not to use

- For yes or no before deleting, use a confirm dialog.
- To keep the list in view, use a sheet.
- For something that is done, use a toast.
- For a long form, make a page.

## Example

![A dialog called New trip over a faded page, with a Name field and the buttons Cancel and Make trip](images/dialog-example-light.png)

`close` runs on Escape, on the close button and on a click beside it.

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
                .text("You can change all of it later.")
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

## Variants

- `width` makes it wider than 400 px.
- `held` keeps it open on a click beside it, for a form.
- `side` makes it a sheet.

## Do and don't

- Do name the button after what it does: "Make trip", not "OK".
- Do focus the first field with `focus`.
- Don't open a dialog from a dialog.

## Accessibility

- Tab stays inside, Escape closes, and the focus goes back.
- A screen reader says the title and `text`.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Modal` | Content over the whole window, in the middle or as a panel at the `side`. Tab stays in it, and Escape, its close button or a click beside it closes it. Draw it for as long as it is open; the focus goes back when it is gone. A question with two answers is `kit::dialog`. |
| `Modal::new(id, title, close)` | A dialog with this title. `close` runs when the user closes it: stop drawing it then. Escape and a click beside it come as an empty `ClickEvent`. |
| `.text(text)` | A line under the title that says what this is for. |
| `.side()` | A panel over the full height at the right of the window. |
| `.width(width)` | Wider or narrower than a question. It never gets wider than the window. |
| `.held()` | A click beside it does not close it, for a form that would lose what was typed. |
| `.focus(field)` | Puts the focus here when it opens, such as in its first field: `.focus(&name.focus_handle(cx))`. The focus goes back all the same when it closes, which it does not when the app moves it itself. |
| `.button(button)` | A button at its foot. The main one comes last. |
<!-- end -->
