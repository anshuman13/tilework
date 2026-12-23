---
title: Empty state
group: Marks and content
summary: Says that there is nothing here, and what will be.
names: [kit::empty, kit::empty_state]
related: [error-state, skeleton]
since: 0.1.0
---

## When to use

- `kit::empty_state` for a whole page without content, such as on the first day.
- `kit::empty` for one group of a page.

## When not to use

- When loading failed, use an error state.
- When a group is seldom filled, leave the group out.

## Example

![A dashed frame with a calendar, the title No trips yet and a line about what will stand here](images/empty-state-example-light.png)

<!-- code: example -->
```rust
let text = "Trips you plan stand here, the next one first.";
kit::empty_state("calendar", "No trips yet", text, &c)
```
<!-- end -->

## Variants

![A section called This week with a card that says No trips this week](images/empty-state-group-light.png)

<!-- code: group -->
```rust
kit::group(kit::section("This week", &c), kit::empty("No trips this week", &c))
```
<!-- end -->

## Do and don't

- Do say how the page gets filled. The button that does it stands in the header of the page.
- Do say it when a filter hides everything: "No trip has that name".
- Don't joke, and don't blame the user.

## Accessibility

- It is plain text, which a screen reader reads in its place on the page.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::empty(text, c)` | A card that says in a few words that a group has no rows. |
| `kit::empty_state(name, title, text, c)` | A whole page or group with nothing in it: an icon, what that means and what to do, in a dashed frame. |
<!-- end -->
