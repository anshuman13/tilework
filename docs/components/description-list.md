---
title: Description list
group: Marks and content
summary: Lists facts about one thing, with their names at the left.
names: [facts]
related: [table, list-row]
since: 0.1.0
---

## When to use

- For the details of one thing, such as a booking or a file.

## When not to use

- To compare several things, use a table.
- For facts that open or change, use rows.

## Example

![Address, Check in and Rules at the left with their values at the right. The rules go over two lines](images/description-list-example-light.png)

A value can be any element, such as a link.

<!-- code: example -->
```rust
let hotel = [
    ("Address", "Example Street 12, Oslo"),
    ("Check in", "From 15:00"),
    (
        "Rules",
        "Quiet from 23:00 to 07:00. Pets are welcome in the rooms on the ground floor, for a small fee.",
    ),
];
facts(hotel, &c)
```
<!-- end -->

## Do and don't

- Do keep the names short. Long ones are cut.
- Do leave out what is not known.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `facts(rows, c)` | Names and what they are, in two columns: "Size" and "2.1 MB". A long value goes over more lines. |
<!-- end -->
