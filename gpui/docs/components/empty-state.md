---
title: Empty state
group: Content
summary: Says that a page or group is empty, and what will be there.
names: [kit::empty, kit::empty_state]
also: [blankslate, empty prompt, no results, zero state]
related: [error-state, skeleton]
since: 0.1.0
---

## Example

![A dashed frame with a calendar, the title No trips yet and a line about what will be here](images/empty-state-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let text = "Trips you plan show up here, the next one first.";
kit::empty_state("calendar", "No trips yet", text, &c)
```
<!-- end -->

</details>

## Variants

`kit::empty` is for one group of a page.

![A section called This week with a card that says No trips this week](images/empty-state-group-light.png)

<details>
<summary>Code</summary>

<!-- code: group -->
```rust
kit::group(kit::section("This week", &c), kit::empty("No trips this week", &c))
```
<!-- end -->

</details>

## When to use

- For a page or group that has nothing in it yet

## When not to use

- An error state, when loading failed
- Nothing at all, for a group that is seldom filled

## Do and don't

- Do say how the page gets filled.
- Do say when a filter hides everything: "No trip has that name".

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::empty(text, c)` | A card that says in a few words that a group has no rows. |
| `kit::empty_state(name, title, text, c)` | A whole page or group with nothing in it: an icon, what that means and what to do, in a dashed frame. |
<!-- end -->

</details>
