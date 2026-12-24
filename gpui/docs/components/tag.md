---
title: Tag
group: Content
summary: Marks something with a word that the user can remove.
names: [Tag, kit::pill]
also: [label, token, pill, input chip, health, state label]
related: [chip, badge]
since: 0.1.0
---

## Example

![The tags Family and Winter, each with a cross](images/tag-example-light.png)

<details>
<summary>Code</summary>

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
        div().flex().gap(tokens::SPACE_8).children(tags)
    }
}
```
<!-- end -->

</details>

## Variants

### State

For a state that the user cannot remove, `kit::pill` takes a word and its colour: `ok` for done, `warn` for a risk and `err` for a failure.

![Train to Oslo is Booked, in green](images/tag-pill-light.png)

<details>
<summary>Code</summary>

<!-- code: pill -->
```rust
let row = kit::row("train", &c)
    .child(kit::lines("Train to Oslo", None, &c))
    .child(kit::pill("Booked", c.ok));
```
<!-- end -->

</details>

## States

### Plain, amber and disabled

Give a tag a `tone` when its word is a warning, and use `disabled` while it cannot be removed.

![A grey tag, an amber one and a faded one](images/tag-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let tags = [
    Tag::new("plain", "Family"),
    Tag::new("warn", "Almost full").tone(Tone::Warn),
    Tag::new("off", "Winter").on_remove(|_, _, _| {}).disabled(true),
];
```
<!-- end -->

</details>

## When to use

- For words the user adds, such as "Family"
- For the state of a row, such as "Booked"

## When not to use

- For a filter, use a [chip](chip.md).
- For a number, use a [badge](badge.md).

## Do and don't

- Do use one or two words.
- Don't rely on the colour. The word has to say it too.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the cross. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Removes the tag. |

## Accessibility

- The cross is called "Remove Family".
- When a tag goes, the focus goes to the next one, else to the one before. After the only one, focus the field that adds them.

## API

<details>
<summary>API</summary>

<!-- api -->
### Tag

A word put on something, which can be taken away again when it has `on_remove`. When it goes with the focus on its cross, the focus goes to the tag after it, or to the one before when it was the last.

| Name | What it does |
| --- | --- |
| `Tag::new(id, text)` | A tag with this text. |
| `.tone(tone)` | What it is about, which gives its colour. |
| `.disabled(disabled)` | Cannot be taken away now. |
| `.on_remove(take)` | Adds a button that takes it away. |

### Functions

| Name | What it does |
| --- | --- |
| `kit::pill(text, tone)` | A tinted capsule: status, counts, schedules. It shows in full in a tooltip where a narrow row cuts it. |
<!-- end -->

</details>
