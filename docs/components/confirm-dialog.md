---
title: Confirm dialog
group: Over the page
summary: Asks before something is done that cannot be undone.
names: [kit::dialog, dialog::Dialog]
related: [dialog, toast, button]
since: 0.1.0
---

## When to use

- Before deleting something for good.
- Before something that reaches other people.

## When not to use

- When it can be undone, do it and offer Undo in a toast.
- For a form, use a dialog.

## Example

![A question over a faded page: Delete the trip? It has the buttons Cancel and a red Delete](images/confirm-dialog-example-light.png)

The first function runs when the user agrees, the second when they do not.

<!-- code: example -->
```rust
struct Trip {
    asks: bool,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ask = |asks: bool| {
            cx.listener(move |trip, _: &ClickEvent, _, cx| {
                trip.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            let text = "Its 12 days and 3 bookings go with it. This cannot be undone.";
            kit::dialog(
                "delete-trip",
                "Delete the trip?",
                text,
                "Delete",
                ask(false),
                ask(false),
            )
            .deletes()
        });
        div()
            .flex()
            .child(Button::new("delete", "Delete trip").on_click(ask(true)))
            .children(question)
    }
}
```
<!-- end -->

## Variants

Without `deletes`, the button is not red and Enter presses it.

![A question about moving a trip, with the buttons Cancel and Move](images/confirm-dialog-safe-light.png)

## Do and don't

- Do name the thing: "Delete the trip?".
- Do say what goes with it, such as the bookings.
- Do repeat the verb on the button, not "OK".
- Don't ask about things people do all day.

## Accessibility

- With `deletes`, Enter alone does nothing.
- Escape cancels, and the focus goes back.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::dialog(id, title, text, act, yes, no)` | Asks before something is done. `act` names the button, `yes` runs when it is pressed and `no` when it is not; stop drawing the dialog in both. |
| `dialog::Dialog` | A question over the whole window, made with `dialog`. Draw it with `children` for as long as the app asks. |
| `.deletes()` | Deletes or drops what cannot be had back at once: the button is red and Enter alone does not press it. |
<!-- end -->
