---
title: Toast
group: Over the page
summary: Says for a few seconds what was done, and lets the user undo it.
names: [Toasts, Toast]
also: [snackbar, sonner, notification, undo]
related: [banner, note, confirm-dialog]
since: 0.1.0
---

## Example

![Trip archived with an Undo button, at the bottom of the window](images/toast-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trip {
    toasts: Entity<Toasts>,
}

impl Trip {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            toasts: cx.new(|_| Toasts::default()),
        }
    }

    fn archive(&mut self, cx: &mut Context<Self>) {
        let toast = Toast::new("Trip archived").action("Undo", |_, _| println!("back again"));
        self.toasts.update(cx, |toasts, cx| toasts.push(toast, cx));
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let archive = cx.listener(|trip, _, _, cx| trip.archive(cx));
        div()
            .relative()
            .h(px(120.))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .child(Button::new("archive", "Archive").on_click(archive)),
            )
            .child(self.toasts.clone())
    }
}
```
<!-- end -->

</details>

## Variants

### Done and failed

Use `Tone::Ok` for what worked and `Tone::Err` for what failed. An error stays, and the others go after five seconds, or ten with an action.

![Two toasts: Link copied with a green tick, and an error in red](images/toast-kinds-light.png)

<details>
<summary>Code</summary>

<!-- code: kinds -->
```rust
toasts.push(Toast::new("Link copied").tone(Tone::Ok), cx);
toasts.push(Toast::new("Could not save the trip: Not connected").tone(Tone::Err), cx);
```
<!-- end -->

</details>

## When to use

- After something the page does not show, such as copying a link
- After deleting, with Undo

## When not to use

- For a wrong value, use the `error` of the [text field](text-field.md).
- For a state that lasts, use a [banner](banner.md).
- For news about one page, use a [note](note.md).

## Do and don't

- Do keep one `Toasts` per window, drawn last in its root.
- Do say why something failed.
- Don't put the only Undo in it. Ten seconds can be short.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>F8</kbd> | Moves to the newest toast, and back. |
| <kbd>Tab</kbd> | Moves to its button. |

## Accessibility

It is read out, and waits under the pointer or focus and in an inactive window.

## API

<details>
<summary>API</summary>

<!-- api -->
### Toasts

The toasts of a window, over its dialogs and menus too. Make one with `cx.new(|_| Toasts::default())`, draw it as the last child of the window's root, and `push` news to it from anywhere. F8 moves the focus to the newest toast, also out of a dialog, and back. A screen reader finds them as "Notifications (F8)", and the newest shows F8 when it comes after a key press. Both leave the key out once the app binds F8 to something else.

| Name | What it does |
| --- | --- |
| `.push(toast, cx)` | Shows a toast for five seconds, or ten when it has an action. While the pointer or the focus is on one, all stay where they are, and a new one is read out but shows only after that, for its full time. The time stops meanwhile, and while the user is in another window, and goes on after that for at least two seconds. When there are more than three, the oldest that goes by itself makes room. One that stays goes only for another that stays. When one goes while the focus is on it, the focus goes back to where it was. |
| `.above(foot, cx)` | Keeps them this far from the foot of the page, over a bar or a field that stands there. |
| `.clear(cx)` | Takes all toasts away. |

### Toast

One line of news for `Toasts`.

| Name | What it does |
| --- | --- |
| `Toast::new(text)` | What happened, such as "Copied". A long text scrolls, also with the arrow keys from the buttons of the toast. |
| `.tone(tone)` | Whether it worked. An error stays until the user closes it. |
| `.action(label, act)` | A button such as Undo, which closes the toast too. |
| `.stays()` | Stays until the user closes it. |
<!-- end -->

</details>
