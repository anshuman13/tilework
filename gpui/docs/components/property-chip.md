---
title: Property chip
group: Content
summary: Tells one thing about a row or card.
names: [Prop]
also: [attribute, metadata, field chip]
related: [tag, search-menu, board]
since: 0.4.0
---

## Example

![Booked with a green mark, Lofoten with a hexagon, and 3 May with a calendar](images/property-chip-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_4)
    .child(Prop::new("state", "Booked").mark("mark-done", c.ok))
    .child(Prop::new("trip", "Lofoten").icon("hexagon"))
    .child(Prop::new("day", "3 May").icon("calendar"))
```
<!-- end -->

</details>

## Variants

### With progress

A ring shows how far something is. Say it in words too.

![Rings that are empty, a quarter, three quarters and wholly filled](images/property-chip-progress-light.png)

<details>
<summary>Code</summary>

<!-- code: progress -->
```rust
let steps = [("0 of 4", 0.), ("1 of 4", 0.25), ("3 of 4", 0.75), ("4 of 4", 1.)];
let chips = steps.map(|(text, part)| Prop::new(text, text).done(part));
div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_4)
    .children(chips)
```
<!-- end -->

</details>

### To change it

At a `SearchMenu`, a press on the chip changes what it tells.

![The chip Lofoten with a menu of three trips under it](images/property-chip-menu-light.png)

<details>
<summary>Code</summary>

<!-- code: menu -->
```rust
let trips = ["Lofoten", "Copenhagen", "Visby"]
    .map(|trip| Entry::new(trip, "hexagon", move |_, _| println!("{trip}")).on(trip == "Lofoten"));
let chip = Prop::new("chip", "Lofoten").icon("hexagon");
SearchMenu::new("trips", chip, trips.into())
    .placeholder("Find a trip")
```
<!-- end -->

</details>

## When to use

- At the end of a row or the foot of a card

## When not to use

- For a state that needs a colour, use a [tag](tag.md).
- To narrow a list, use a [chip](chip.md).

## Do and don't

- Do show the two or three that people compare.
- Don't repeat what the group or column says already.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Opens the menu of one that can be changed. |

## Accessibility

The icon is not read out, so the text has to say enough by itself.

## API

<details>
<summary>API</summary>

<!-- api -->
### Prop

One thing that is known of a row or card, such as its project, in a small outlined chip. It only tells, until it has an `on_click` or opens a `SearchMenu` to change it.

| Name | What it does |
| --- | --- |
| `Prop::new(id, text)` | A chip with this text. A long one is cut and shows in full in a tooltip. |
| `.icon(name)` | A codicon before the text that says what is told. |
| `.mark(name, color)` | An icon in a colour of its own, such as the mark of a state. |
| `.done(part)` | A ring before the text, filled as far as this part of 1. |
| `.on_click(click)` | Makes it a button that changes what it tells. |
<!-- end -->

</details>
