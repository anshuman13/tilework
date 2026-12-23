---
title: Accordion
group: Navigation
summary: Opens and closes the parts of a page under their titles.
names: [Accordion]
related: [tabs, section, tree]
since: 0.1.0
---

## When to use

- For questions and answers.
- For settings that few people change.

## When not to use

- If most people need all parts, show them as sections.
- If they need one part at a time, use tabs.

## Example

![Three questions in a card. The first is open and shows its answer, the last is faded](images/accordion-example-light.png)

It keeps by itself which parts are open. With `one_at_a_time`, opening one closes the others.

<!-- code: example -->
```rust
Accordion::new("help")
    .open_part("Can I change the dates?", "Yes, until the day before you leave.")
    .part("Can I bring a dog?", "In the last coach.")
    .disabled_part("Can I bring a horse?")
    .one_at_a_time()
```
<!-- end -->

## Do and don't

- Do let the title say what is inside: "Can I change the dates?".
- Do open the part people come for with `open_part`.
- Don't put an accordion in an accordion.

## Accessibility

- Tab goes from title to title. Enter and Space open and close one.
- A screen reader says whether a part is open.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Accordion` | Titles that open what is under them, in a card. It keeps by itself which are open. |
| `Accordion::new(id)` | A card without parts yet. |
| `.part(title, body)` | A part that starts closed. |
| `.open_part(title, body)` | A part that starts open. |
| `.disabled_part(title)` | A part that cannot be opened now. |
| `.one_at_a_time()` | Opening a part closes the others. |
<!-- end -->
