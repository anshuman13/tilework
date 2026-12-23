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

Build Undo when you can. People stop reading a question that comes every time.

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

The row goes at once and a toast offers Undo for five seconds. Delete for real only when the toast is gone.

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

- The title asks about the thing: "Delete this trip?"
- The text says what else goes, and that it cannot be undone.
- The button repeats the verb, not "OK".
- `deletes` makes the button red, and Enter alone does not press it.

### Where the action stands

Last in a menu, under a line, with `Entry::danger`.

## Do and don't

- Do say how many: "Delete 12 photos".
- Do say "Remove" when the thing still exists elsewhere, and "Delete" when it does not.
- Don't write "Are you sure?".
- Don't put Delete beside Save.

## Accessibility

- Focus the next row with `keys::go`.
- Offer Undo with ⌘Z or Ctrl+Z as well.
