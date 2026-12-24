---
title: Description list
group: Content
summary: Lists facts about one thing, with their names at the left.
names: [facts]
also: [data list, definition list, key value, metadata]
related: [table, list-row]
since: 0.1.0
---

## Example

A long value goes on over more lines.

![Address, Check in, Breakfast and Getting there at the left with their values at the right. The last value takes several lines](images/description-list-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let hotel = [
    ("Address", "Example Street 12, Oslo"),
    ("Check in", "From 15:00"),
    ("Breakfast", "7:00 to 10:00"),
    (
        "Getting there",
        "Take tram 12 from the station to the harbour, then walk for five minutes along the water.",
    ),
];
facts(hotel, &c)
```
<!-- end -->

</details>

## When to use

- For the details of one thing, such as a booking or a file

## When not to use

- To compare several things, use a [table](table.md).
- For facts that open or change, use [list rows](list-row.md).

## Do and don't

- Do keep the names short. Long ones are cut, and show in full only under the pointer.
- Do leave out what is not known.
- Don't end a name with a colon.

## Accessibility

A screen reader reads each name before its value.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `facts(rows, c)` | Names and what they are, in two columns: "Size" and "2.1 MB". A long value goes over more lines, and a long name is cut and shows in full in a tooltip. |
<!-- end -->

</details>
