---
title: Reordering
group: Patterns
summary: How people put rows in their own order, with or without the mouse.
also: [drag and drop, sortable, sort order]
related: [list-row, menu]
since: 0.2.0
---

## How it works

![Three numbered stops, Oslo, Bergen and Trondheim, each with a menu button](images/reordering-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Stops {
    names: Vec<&'static str>,
}

// The row that is dragged, and what shows under the pointer meanwhile.
#[derive(Clone)]
struct Dragged {
    from: usize,
    name: &'static str,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        kit::card(&Theme::of(cx).c).p(tokens::SPACE_8).child(self.name)
    }
}

impl Stops {
    fn put(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let name = self.names.remove(from);
        self.names.insert(to, name);
        cx.notify();
    }
}

impl Render for Stops {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let last = self.names.len() - 1;
        let rows = self.names.iter().enumerate().map(|(i, &name)| {
            // The same without a mouse.
            let step = |label: &'static str, to: usize| {
                let stops = cx.weak_entity();
                Entry::new(label, "", move |_, cx| {
                    let _ = stops.update(cx, |stops, cx| stops.put(i, to, cx));
                })
            };
            let up = (i > 0).then(|| step("Move up", i - 1));
            let down = (i < last).then(|| step("Move down", i + 1));
            let drop = cx.listener(move |stops, dragged: &Dragged, _, cx| stops.put(dragged.from, i, cx));
            kit::still_row(name)
                .cursor_grab()
                .on_drag(Dragged { from: i, name }, |dragged, _, _, cx| {
                    cx.new(|_| dragged.clone())
                })
                .drag_over::<Dragged>(move |row, _, _, _| row.bg(c.list_hover))
                .on_drop(drop)
                // As wide for each number, so that the names line up.
                .child(kit::meta(format!("{}", i + 1), c.fg_muted).w(tokens::SPACE_16))
                .child(kit::lines(name, None, &c))
                .child(menu::button_on(name, true, Rc::new(up.into_iter().chain(down).collect())).of(name))
                .into_any_element()
        });
        kit::list(rows.collect(), kit::ROW_PAD, &c)
    }
}
```
<!-- end -->

</details>

- **Drag a row from anywhere.** The row it will land on lights up.
- **Offer Move up and Move down** in the row's menu.
- **Save the new order at once.**

## When to use

- When only the user knows the order, such as the stops of a trip

## When not to use

- Sorting, when a date or a name gives the order
- "Move to top", in a long list

## Do and don't

- Do number the rows when the place matters.
- Don't start a drag from a button or a field in the row.

## Accessibility

- A screen reader cannot drag, so the menu has to do the same.
- Give the menu button its row's name as the key, so the focus goes along with the row.
