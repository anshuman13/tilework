---
title: Avatar
group: Content
summary: Shows a person by picture or by the first letters of the name.
names: [Avatar, avatars]
also: [avatar stack, avatar group, profile picture, user]
related: [hover-card, icon, list-row]
since: 0.1.0
---

## Example

![The letters KB in a circle beside the name Kim Berg](images/avatar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_8)
    .child(Avatar::new("Kim Berg"))
    .child("Kim Berg")
```
<!-- end -->

</details>

## Variants

### Picture and sizes

Give it a photo with `picture`. The letters show until it loads. Use `small` in a row of one line.

![A row with a round picture and the name Robin Dahl, and a lower row with a small KB](images/avatar-sizes-light.png)

<details>
<summary>Code</summary>

<!-- code: sizes -->
```rust
let robin = kit::row("robin", &c)
    .child(Avatar::new("Robin Dahl").picture(face))
    .child(kit::lines("Robin Dahl", Some("Made the trip".into()), &c));
let kim = kit::row("kim", &c)
    .child(Avatar::new("Kim Berg").small())
    .child(kit::lines("Kim Berg", None, &c));
```
<!-- end -->

</details>

### Group

For the people who share something, `avatars` lays them over each other and counts the rest.

![Three circles over each other, and +2](images/avatar-group-light.png)

<details>
<summary>Code</summary>

<!-- code: group -->
```rust
let people = ["Kim Berg", "Alex Moe", "Robin Dahl", "Sam Lie", "Noa Vik"].map(Avatar::new);
avatars(people, 3, &c)
```
<!-- end -->

</details>

## When to use

- To show who made or shares something

## When not to use

- For a thing or a place, use the tile of an [icon](icon.md).
- For more about the person, put a [hover card](hover-card.md) around it.

## Do and don't

- Do write the name beside it when there is room.
- Don't show more than four circles in a group.

## Accessibility

A screen reader says the whole name, which is also the tooltip.

## API

<details>
<summary>API</summary>

<!-- api -->
### Avatar

A person or a thing as a circle: its picture, or the first letters of its name.

| Name | What it does |
| --- | --- |
| `Avatar::new(name)` | The letters of this name, which is also the tooltip. |
| `.picture(picture)` | A picture, such as a path or an `Arc<Image>`. The letters show until it loads, and if it fails to. |
| `.small()` | As small as a pill, for a row of text. |

### Functions

| Name | What it does |
| --- | --- |
| `avatars(people, most, c)` | Avatars over each other, at most `most` of them and then how many more there are. In a narrow place it shows as many as fit, and at least one. |
<!-- end -->

</details>
