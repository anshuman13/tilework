---
title: Selecting
group: Patterns
summary: How people do the same thing to several rows at once.
also: [bulk actions, multi-select, batch]
related: [checkbox, list-row, table, menu]
since: 0.2.0
---

## How it works

![Two of three photos are ticked. The head says 2 of 3 selected, with Move and Delete 2 at its right](images/selecting-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
const PHOTOS: [(&str, &str); 3] = [
    ("Harbour", "3 May"),
    ("Mountain railway", "4 May"),
    ("Fish market", "4 May"),
];

struct Photos {
    picked: BTreeSet<usize>,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = self.picked.len();
        // Half on while some are picked and some are not.
        let all = match n {
            0 => Some(false),
            n if n == PHOTOS.len() => Some(true),
            _ => None,
        };
        let label = if n == 0 {
            format!("{} photos", PHOTOS.len())
        } else {
            format!("{n} of {} selected", PHOTOS.len())
        };
        let pick_all = cx.listener(|photos, on, _, cx| {
            photos.picked = if *on {
                (0..PHOTOS.len()).collect()
            } else {
                BTreeSet::new()
            };
            cx.notify();
        });
        // The actions show only when there is something to do them to.
        let actions = (n > 0).then(|| {
            div()
                .flex()
                .gap(tokens::SPACE_8)
                .child(Button::new("move", "Move").quiet())
                .child(Button::new("delete", format!("Delete {n}")).quiet())
        });
        let head = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .min_h(tokens::H_CONTROL)
            .px(kit::ROW_PAD)
            .child(Checkbox::new("all", label, all).on_change(pick_all))
            .children(actions);
        let rows = PHOTOS.iter().enumerate().map(|(i, (name, day))| {
            let pick = cx.listener(move |photos, on, _, cx| {
                if *on {
                    photos.picked.insert(i);
                } else {
                    photos.picked.remove(&i);
                }
                cx.notify();
            });
            kit::still_row(*name)
                .child(Checkbox::new(*name, *name, self.picked.contains(&i)).on_change(pick))
                .child(div().flex_1())
                .child(kit::meta(*day, c.fg_muted))
                .into_any_element()
        });
        kit::group(head, kit::list(rows.collect(), kit::ROW_PAD, &c))
    }
}
```
<!-- end -->

</details>

- **Show the actions when something is selected,** at most three.
- **Put the number on the action:** "Delete 2".
- **Say what was done** in one toast with Undo, and clear the selection.

## When to use

- When people do the same to many rows, such as delete or move

## When not to use

- The row's menu, for one row at a time

## Do and don't

- Do keep the selection while the user scrolls, sorts or turns the page. After a sort, call `Selection::moved`.
- Do keep the rows that failed selected.
- Don't let one click both open and select.
- Don't select rows out of sight unasked. Offer "Select all 312".

## Accessibility

- Each box has its row's name as its label.
- Tab reaches each box, and Space ticks it.
- Without boxes, pass the keys to `Selection::key_down`, which also takes ⌘A and Escape.
