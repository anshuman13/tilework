---
title: Toast
group: Over the page
summary: Says for a few seconds what was done, and lets the user undo it.
names: [Toasts, Toast]
related: [banner, note, confirm-dialog]
since: 0.1.0
---

## When to use

- After something that leaves no trace on the screen, such as copying a link.
- After deleting or archiving, with Undo.
- When something failed while the user went on with something else.

## When not to use

- For an error in a field, use the `error` of the field.
- For something that stays true, such as being offline, use a banner.
- When the page shows the result anyway, say nothing.

## Example

![Trip archived with an Undo button, at the bottom of the window](images/toast-example-light.png)

Keep one `Toasts` for each window and draw it last in the root.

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
        // The toasts come last in the root of the window.
        div()
            .relative()
            .h(px(160.))
            .child(div().flex().child(Button::new("archive", "Archive").on_click(archive)))
            .child(self.toasts.clone())
    }
}
```
<!-- end -->

## Variants

![Three toasts: Link copied, Trip archived with Undo, and an error](images/toast-kinds-light.png)

- A toast goes after five seconds. It waits while the pointer is on it.
- An error stays until the user closes it. So does one with `stays`.
- At most three show. A new one takes the place of the oldest.

## Do and don't

- Do say what happened in a few words: "Trip archived".
- Do name the reason of a failure when the user can act on it.
- Don't put more than one action in it.

## Accessibility

- A screen reader reads it when it appears, without moving the focus.
- Five seconds are too short for some people. Offer Undo in a second place, such as the archive.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Toasts` | The toasts of a window. Make one with `cx.new(\|_\| Toasts::default())`, draw it as the last child of the window's root, and `push` news to it from anywhere. |
| `.push(toast, cx)` | Shows a toast for five seconds, or longer while the pointer is on it. The oldest goes when there are too many. |
| `.clear(cx)` | Takes all toasts away. |
| `Toast` | One line of news for `Toasts`. |
| `Toast::new(text)` | What happened, such as "Copied". |
| `.tone(tone)` | Whether it worked. An error stays until the user closes it. |
| `.action(label, act)` | A button such as Undo, which closes the toast too. |
| `.stays()` | Stays until the user closes it. |
<!-- end -->
