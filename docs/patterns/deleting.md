---
title: Deleting
group: Patterns
summary: Takes something away, with a way back or a question first.
related: [toast, confirm-dialog, menu]
since: 0.2.0
---

## When to use

| What goes | How |
| --- | --- |
| Can be brought back | do it at once and offer Undo |
| Is gone for good | ask first |
| Is gone for good and much hangs on it, such as a whole account | ask, and let the user type its name |

Build Undo when you can. A question that comes every time is soon answered without reading.

## How it works

### At once, with Undo

![A list with Bergen and Trondheim, and under it a toast that says Oslo archived, with Undo](images/deleting-undo-light.png)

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

    fn archive(&mut self, at: usize, cx: &mut Context<Self>) {
        let name = self.names.remove(at);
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
            let archive = cx.listener(move |trips, _, _, cx| trips.archive(at, cx));
            kit::still_row(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::button(("archive", at), "Archive", &c).on_click(archive))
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

The row goes in the same moment. The toast stays five seconds, and longer while the pointer is on it. Undo puts the row back where
it was. Delete for real only when the toast is gone, or keep what was deleted in a list for some days.

### Ask first

![A question: Delete this trip? It says what goes with it, and has Cancel and a red Delete trip](images/deleting-ask-light.png)

<!-- code: ask -->
```rust
let text = "The plan, 12 photos and 3 bookings go with it. You cannot get them back.";
kit::dialog(
    "delete",
    "Delete this trip?",
    text,
    "Delete trip",
    |_, _, _| println!("deleted"),
    |_, _, _| println!("kept"),
)
.deletes()
```
<!-- end -->

- The title is a question about the thing: "Delete this trip?" Leave long names out of it.
- The text says what else goes and that it cannot be had back.
- The button repeats the verb. "OK" and "Yes" say nothing without the title.
- `deletes` makes the button red, and Enter alone does not press it.

### Where the action stands

Put Delete last in a menu, under a line, with `Entry::danger`. On the thing's own page it may stand at the very end.

## Do and don't

- Do say how many: "Delete 12 photos".
- Do name what stays, when people may fear for it: "The bookings stay."
- Do use "Remove" for taking something out of a list while it still exists, and "Delete" when it does not.
- Don't write "Are you sure?". Say what happens.
- Don't put Delete beside Save.

## Accessibility

- When the row that had the focus goes, give the focus to the next one with `keys::go`.
- Undo in a toast can be hard to reach in time. Offer it with ⌘Z or Ctrl+Z as well.
