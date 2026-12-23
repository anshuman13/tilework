---
title: Tag
group: Marks and content
summary: Marks something with a word, which the user can take away.
names: [Tag, kit::pill]
related: [chip, badge]
since: 0.1.0
---

## When to use

- For words the user adds, such as "Family".
- `kit::pill` for a state, such as "Booked".

## When not to use

- For a filter, use a chip.
- For a number, use a badge.

## Example

![The tags Family, Winter and By train, each with a cross](images/tag-example-light.png)

Without `on_remove` the tag has no cross.

<!-- code: example -->
```rust
struct Trip {
    tags: Vec<&'static str>,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tags = self.tags.iter().map(|name| {
            let name = *name;
            Tag::new(name, name).on_remove(cx.listener(move |trip, _, _, cx| {
                trip.tags.retain(|tag| *tag != name);
                cx.notify();
            }))
        });
        div().flex().flex_wrap().gap(tokens::SPACE_8).children(tags)
    }
}
```
<!-- end -->

## Variants

![Train to Oslo is Booked in green, Hotel is Not paid in amber](images/tag-pill-light.png)

<!-- code: pill -->
```rust
let rows = [("Train to Oslo", "Booked", c.ok), ("Hotel", "Not paid", c.warn)].map(|(name, state, color)| {
    kit::row(name, &c)
        .child(kit::lines(name, None, &c))
        .child(kit::pill(state, color))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

## States

![A grey tag, a green one, an amber one and a faded one](images/tag-states-light.png)

## Do and don't

- Do use one or two words.
- Do give a row one at most.
- Don't rely on the colour.

## Accessibility

- Tab reaches the cross, called "Remove Family".

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Tag` | A word put on something, which can be taken away again when it has `on_remove`. |
| `Tag::new(id, text)` | A tag with this text. |
| `.tone(tone)` | What it is about, which gives its colour. |
| `.disabled(disabled)` | Cannot be taken away now. |
| `.on_remove(take)` | Adds a button that takes it away. |
| `kit::pill(text, tone)` | A tinted capsule: status, counts, schedules. |
<!-- end -->
