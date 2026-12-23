---
title: Tag
group: Marks and content
summary: Marks something with a word, which the user can take away.
names: [Tag, kit::pill]
related: [chip, badge]
since: 0.1.0
---

## When to use

- For words the user puts on something, such as "Family" on a trip.
- `kit::pill` for the state of a row, such as "Booked".

## When not to use

- To turn a filter on or off, use a chip.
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

![Train to Oslo is Booked in green, Hotel is Not paid in blue-grey](images/tag-pill-light.png)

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

![A grey tag, a green one, a blue-grey one and a faded one](images/tag-states-light.png)

## Do and don't

- Do keep it to one or two words.
- Do give a row one pill at most.
- Don't rely on the colour. The word has to say it.

## Accessibility

- Tab reaches the cross, and Enter takes the tag away.
- A screen reader calls the cross "Remove Family", from `Strings::remove`.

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
