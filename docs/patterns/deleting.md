---
title: Deleting
group: Patterns
summary: When to offer Undo and when to ask first.
also: [destructive action, remove, undo, archive]
related: [toast, confirm-dialog, menu]
since: 0.2.0
---

## How it works

![A list with Bergen and Trondheim, and under it a toast that says Oslo archived, with Undo](images/deleting-undo-light.png)

<details>
<summary>Code</summary>

<!-- code: undo -->
```rust
struct Trips {
    names: Vec<&'static str>,
    toasts: Entity<Toasts>,
}

impl Trips {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            names: vec!["Oslo", "Bergen", "Trondheim"],
            toasts: cx.new(|_| Toasts::default()),
        }
    }

    fn archive(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.names.remove(at);
        if at == self.names.len() {
            // No row takes the place of the last one, so the focus goes to the row before it.
            window.focus_prev(cx);
        }
        let trips = cx.weak_entity();
        let undo = move |_: &mut Window, cx: &mut App| {
            // The page can be gone by now.
            let _ = trips.update(cx, |trips, cx| {
                trips.names.insert(at.min(trips.names.len()), name);
                cx.notify();
            });
        };
        let toast = Toast::new(format!("{name} archived")).action("Undo", undo);
        self.toasts.update(cx, |toasts, cx| toasts.push(toast, cx));
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = self.names.iter().enumerate().map(|(at, name)| {
            let archive = cx.listener(move |trips, _, window, cx| trips.archive(at, window, cx));
            // Named by its place, so the focus goes on to the next row when this one goes.
            kit::still_row(at)
                .child(kit::lines(*name, None, &c))
                .child(Button::new(("archive", at), "Archive").on_click(archive))
                .into_any_element()
        });
        div()
            .relative()
            .h(px(210.))
            .child(kit::list(rows.collect(), kit::ROW_PAD, &c))
            .child(self.toasts.clone())
    }
}
```
<!-- end -->

</details>

- **Do it at once and offer Undo** when it can be brought back.
- **Ask first** when it is gone for good.
- **Delete for real** only when the toast is gone.

### Ask first

Say what else goes, and repeat the verb on the button.

![A question over a faded page: Delete this trip? It has Cancel and a red Delete trip](images/deleting-ask-light.png)

<details>
<summary>Code</summary>

<!-- code: ask -->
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
            let text = "Its plan, 12 photos and 3 bookings go with it. You cannot get them back.";
            let title = "Delete this trip?";
            kit::dialog("delete", title, text, "Delete trip", ask(false), ask(false)).deletes()
        });
        div()
            .flex()
            .child(Button::new("ask", "Delete trip").on_click(ask(true)))
            .children(question)
    }
}
```
<!-- end -->

</details>

## Do and don't

- Do say how many, such as "Delete 12 photos".
- Do put Delete last in a menu, with `Entry::danger`.
- Don't write "Are you sure?".
- Don't say "Delete" when the thing still exists elsewhere. Say "Remove".

## Accessibility

- Move the focus to the next row, or from the last to the one before it, with `keys::go` for a `kit::stop`.
- After Undo, the toast gives the focus back.
- Offer Undo with ⌘Z or Ctrl+Z as well.
