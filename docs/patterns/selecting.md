---
title: Selecting
group: Patterns
summary: How people do the same thing to several rows at once.
related: [checkbox, list-row, table, menu]
since: 0.2.0
---

## When to use

- When people do the same to many rows, such as delete or move.

## When not to use

- For one row at a time, use the row's menu.
- To choose values for a form, see Choosing a field.

## How it works

### Nothing is selected

![Three photos with a checkbox each, under a checkbox that says 3 photos](images/selecting-none-light.png)

The head says how many rows there are, without actions.

### Some are selected

![Two of three photos are ticked. The head says 2 of 3 selected, with Move and Delete 2 at its right](images/selecting-some-light.png)

<!-- code: some -->
```rust
const PHOTOS: [(&str, &str); 3] = [
    ("Harbour", "3 May"),
    ("Mountain railway", "4 May"),
    ("Fish market", "4 May"),
];

#[derive(Default)]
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
                .child(kit::end(*day, c.fg_muted))
                .into_any_element()
        });
        kit::group(head, kit::list(rows.collect(), kit::ROW_PAD, &c))
    }
}
```
<!-- end -->

The count and the actions take the place of the first line. The box in the head is half on; a press selects all.

### More rows than show

The box in the head selects this page. Under it, offer "Select all 312", and repeat that number before deleting.

### After the action

Clear the selection and say what was done in one toast with Undo. If some failed, keep those selected.

## Do and don't

- Do keep the selection while the user scrolls, sorts or turns the page.
- Do put the number on the action: "Delete 2".
- Don't let one click both open and select. The box selects, the row opens.
- Don't show more than three actions. The rest go in `menu::more`.

## Accessibility

- Each box has its row's name as its label.
- Tab reaches each box, and Space ticks it.
