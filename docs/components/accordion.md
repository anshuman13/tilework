---
title: Accordion
group: Navigation
summary: Opens and closes the parts of a page under their titles.
names: [Accordion]
also: [collapsible, details, disclosure, expander]
related: [tabs, section, tree]
since: 0.1.0
---

## Example

![Two questions in a card. The first is open and shows its answer](images/accordion-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Accordion::new("help")
    .open_part("Can I change the dates?", "Yes, until the day before you leave.")
    .part("Can I bring a dog?", "In the last coach.")
```
<!-- end -->

</details>

## States

![A closed question, and a faded one](images/accordion-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
Accordion::new("states")
    .part("Can I bring a dog?", "In the last coach.")
    .disabled_part("Can I bring a horse?")
```
<!-- end -->

</details>

## When to use

- For questions and answers

## When not to use

- Sections, if most people need all parts
- Tabs, if they need one part at a time

## Do and don't

- Do open the part people come for.
- Do give a part a `part_id` if its title changes, such as one with a number in it.
- Don't put an accordion in an accordion.

## Keyboard

Tab goes from title to title. Enter and Space open and close one.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Accordion` | Titles that open what is under them, in a card. It keeps by itself which are open, by their title or `part_id`, also while a part is gone. |
| `Accordion::new(id)` | A card without parts yet. |
| `.part(title, body)` | A part that starts closed. |
| `.open_part(title, body)` | A part that starts open. |
| `.disabled_part(title)` | A part that cannot be opened now. |
| `.part_id(id)` | An id for the part before it, so that it stays open and keeps the focus. For a title that changes, or that two parts have. |
| `.one_at_a_time()` | Opening a part closes the others. |
<!-- end -->

</details>
