---
title: Avatar
group: Marks and content
summary: Shows a person by picture or by the first letters of the name.
names: [Avatar, avatars]
related: [hover-card, icon, list-row]
since: 0.1.0
---

## When to use

- To show who made or shares something.
- `avatars` for a few people together.

## When not to use

- For a thing or a place, use a tile, which is on the page of the icon.

## Example

![A row with KB in a circle, the text Oslo, made by Kim, and three circles with +2](images/avatar-example-light.png)

`avatars` shows as many as you say, and then how many more there are.

<!-- code: example -->
```rust
let people = ["Kim Berg", "Alex Moe", "Robin Dahl", "Sam Lie", "Noa Vik"].map(Avatar::new);
kit::still_row("oslo")
    .child(Avatar::new("Kim Berg"))
    .child(kit::lines("Oslo", Some("Made by Kim".into()), &c))
    .child(avatars(people, 3, &c))
```
<!-- end -->

## Variants

![A round picture, a circle with KB, and a small one](images/avatar-sizes-light.png)

- `picture` shows an image. The letters stand there while it loads, and when it does not load.
- `small` is as high as a line of text.

## Do and don't

- Do write the name beside it when there is room. Two letters are a weak clue.
- Don't show the user their own avatar on everything they made.

## Accessibility

- A screen reader says the whole name, which is also the tooltip.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Avatar` | A person or a thing as a circle: its picture, or the first letters of its name. |
| `Avatar::new(name)` | The letters of this name, which is also the tooltip. |
| `.picture(picture)` | A picture, such as a path or an `Arc<Image>`. The letters stand there until it is loaded, and when it is not. |
| `.small()` | As small as a pill, for a row of text. |
| `avatars(people, most, c)` | Avatars over each other, `most` of them and then how many more there are. |
<!-- end -->
