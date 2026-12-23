---
title: Section
group: Layout
summary: Groups what belongs together under a small label.
names: [kit::section, kit::group]
related: [card, page, accordion]
since: 0.1.0
---

## When to use

- To split a page into parts of rows, such as Today and Later.

## When not to use

- For parts the user opens and closes, use an accordion.
- On a page with one group. The title of the page is enough.

## Example

![The label Today with an Add action at its right, over a card with two rows](images/section-example-light.png)

`kit::group` puts the label over the card. What you add to the label goes to its right.

<!-- code: example -->
```rust
let head = kit::section("Today", &c).child(kit::action("add", "Add", "add", &c));
let rows = ["Book the train", "Call the hotel"]
    .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element());
kit::group(head, kit::list(rows.into(), kit::ROW_PAD, &c))
```
<!-- end -->

## Do and don't

- Do use one or two words.
- Do put the action for this group beside its label.
- Don't show a section that is empty most of the time.

## Accessibility

- The label is plain text. A screen reader does not announce it as a heading.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::section(label, c)` | A section: its label row over its body, 8px apart. |
| `kit::group(head, body)` | A `section` label over its card or list. |
<!-- end -->
