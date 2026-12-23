---
title: Sheet
group: Over the page
summary: Shows a panel at the right of the window, over the page.
names: [Modal]
related: [dialog, popover, page]
since: 0.1.0
---

## When to use

- For filters or details that belong to the page, when there are too many for a popover.
- For a form that is too high for a dialog.

## When not to use

- For a short question or form, use a dialog.
- For details the user reads while working in the list, give them a column in the page. A sheet blocks the page.

## Example

![A panel called Filters at the right with a switch and a Done button. The page at the left is faded](images/sheet-example-light.png)

A sheet is a `Modal` with `side`.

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

## Do and don't

- Do give it a title that says what it changes.
- Do let a change in filters work at once.
- Do keep it open on a click beside it with `held` when it holds a form.

## Accessibility

- It behaves as a dialog: Tab stays inside, Escape closes it and the focus goes back.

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
