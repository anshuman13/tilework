---
title: Confirm dialog
group: Over the page
summary: Asks before an action that cannot be undone.
names: [kit::dialog, dialog::Dialog]
also: [alert dialog, confirmation dialog, confirm modal]
related: [dialog, toast, button]
since: 0.1.0
---

## Example

![A question over a faded page: Delete the trip? It has the buttons Cancel and a red Delete](images/confirm-dialog-example-light.png)

<details>
<summary>Code</summary>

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

</details>

## Variants

### Without deleting

When nothing is deleted, leave out `deletes`. The button is not red, and a new press of Enter answers yes.

![A question about moving a trip, with the buttons Cancel and Move](images/confirm-dialog-safe-light.png)

<details>
<summary>Code</summary>

<!-- code: safe -->
```rust
let text = "Everyone on the trip gets a message.";
kit::dialog("move", "Move the trip to May?", text, "Move", ask(false), ask(false))
```
<!-- end -->

</details>

### For good

With `for_good`, Cancel is the main button and Enter presses it. `files` lists what goes.

![A question about three files with their names, a filled Cancel and a Delete in red words](images/confirm-dialog-for-good-light.png)

<details>
<summary>Code</summary>

<!-- code: for-good -->
```rust
let text = "Nothing brings these files back.";
kit::dialog("empty", "Delete 3 files?", text, "Delete", ask(false), ask(false))
    .files(["tickets.pdf", "map.png", "notes.md"])
    .note("The trip itself stays.")
    .for_good()
```
<!-- end -->

</details>

## When to use

- Before deleting something for good
- Before something that reaches other people

## When not to use

- When it can be undone, do it at once and offer Undo in a [toast](toast.md).
- For a question with other answers than yes and Cancel, use a [dialog](dialog.md).

## Do and don't

- Do say what goes with it, such as the bookings.
- Do repeat the verb on the button: "Delete".
- Don't ask about things people do all day.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves between the buttons. |
| <kbd>Enter</kbd> | Presses the button with the focus. With `deletes`, Enter alone does nothing. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Scrolls a long text. |
| <kbd>Escape</kbd> | Cancels. |

## Accessibility

The focus goes back to where it was when the question closes.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `kit::dialog(id, title, text, act, yes, no)` | Asks before something is done. `act` names the button, `yes` runs when it is pressed and `no` when it is not; stop drawing the dialog in both. A long name takes more lines. With an empty `act` there is only Cancel to press. |

### dialog::Dialog

A question over the whole window, made with `dialog`. Draw it with `children` for as long as the app asks.

| Name | What it does |
| --- | --- |
| `.deletes()` | Deletes or drops what cannot be had back at once: the button is red and Enter alone does not press it. |
| `.for_good()` | Nothing brings it back: Cancel is the filled button, which Enter presses, and the other one only has red words. |
| `.careful()` | Enter alone does not press the button, for what reaches other people. |
| `.files(names)` | The files it changes, in a list that scrolls when it is long. |
| `.note(text)` | Muted words under the text and the files. |
| `.off(label)` | A button beside the others that cannot be pressed now, such as "Waiting for the others". |
<!-- end -->

</details>
