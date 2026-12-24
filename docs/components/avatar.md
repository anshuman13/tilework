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

![The letters KB in a circle](images/avatar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Avatar::new("Kim Berg")
```
<!-- end -->

</details>

## Variants

The letters show until a picture loads.

![A round picture, and a small circle with KB](images/avatar-sizes-light.png)

<details>
<summary>Code</summary>

<!-- code: sizes -->
```rust
let avatars = [Avatar::new("Robin Dahl").picture(face), Avatar::new("Kim Berg").small()];
```
<!-- end -->

</details>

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

- A tile, for a thing or a place

## Do and don't

- Do write the name beside it when there is room.

## Accessibility

A screen reader says the whole name, which is also the tooltip.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Avatar` | A person or a thing as a circle: its picture, or the first letters of its name. |
| `Avatar::new(name)` | The letters of this name, which is also the tooltip. |
| `.picture(picture)` | A picture, such as a path or an `Arc<Image>`. The letters show until it loads, and if it fails to. |
| `.small()` | As small as a pill, for a row of text. |
| `avatars(people, most, c)` | Avatars over each other, at most `most` of them and then how many more there are. In a narrow place it shows as many as fit, and at least one. |
<!-- end -->

</details>
