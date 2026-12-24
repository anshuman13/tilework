---
title: Section
group: Layout
summary: Groups related rows under a small label.
names: [kit::section, kit::group, kit::tell]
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

### With an action

For something that belongs to one group, such as adding a row, put the action at the end of its label.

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

- For parts that open and close, use an [accordion](accordion.md).
- For the title of a page, use the title bar of the [page](page.md).
- On a page with one group, leave the label out.

## Do and don't

- Do use one or two words.
- Don't give a group a label and a card with the same title.

## Accessibility

A screen reader finds the label as a heading. For a count that changes, add `kit::tell`, which has it read out.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::section(label, c)` | A section: its label row over its body, 8px apart. Actions go on the right with `.child`, or below in a narrow page. A screen reader finds the label as a heading of level 2. |
| `kit::group(head, body)` | A `section` label over its card or list. |
| `kit::tell(id, words)` | Has a screen reader say `words` when they change, such as the number of results while someone types. It draws nothing, is silent as the page opens, and waits until the words stay the same for a moment. Keep it on the page also when nothing is found. Put it beside the text that shows the same. |
<!-- end -->

</details>
