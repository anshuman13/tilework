---
title: Section
group: Layout
summary: Groups related rows under a small label.
names: [kit::section, kit::group]
also: [group label, fieldset, subheading]
related: [card, page, accordion]
since: 0.1.0
---

## Example

![The label Today over a card with two rows](images/section-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let rows = ["Book the train", "Call the hotel"]
    .map(|name| kit::row(name, &c).child(kit::lines(name, None, &c)).into_any_element());
kit::group(kit::section("Today", &c), kit::list(rows.into(), kit::ROW_PAD, &c))
```
<!-- end -->

</details>

## Variants

![The label Later with an Add action at its right](images/section-action-light.png)

<details>
<summary>Code</summary>

<!-- code: action -->
```rust
let head = kit::section("Later", &c).child(kit::action("add", "Add", "add", &c));
kit::group(head, kit::empty("Nothing to do later", &c))
```
<!-- end -->

</details>

## When to use

- To split a page into parts of rows, such as Today and Later

## When not to use

- An accordion, for parts that open and close
- No label, on a page with one group

## Do and don't

- Do use one or two words.

## Accessibility

A screen reader finds the label as a heading.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::section(label, c)` | A section: its label row over its body, 8px apart. A screen reader finds the label as a heading of level 2. |
| `kit::group(head, body)` | A `section` label over its card or list. |
<!-- end -->

</details>
