---
title: Breadcrumbs
group: Navigation
summary: Shows the way to this page and goes back up it.
names: [Breadcrumbs]
related: [link, tabs, page]
since: 0.1.0
---

## When to use

- On a page that is two or more levels down.

## When not to use

- On the first level, the title of the page is enough.
- For the steps of a form. They are not places to go back to.

## Example

![Trips, Oslo and Hotel with arrows between them. Hotel is strong](images/breadcrumbs-example-light.png)

<!-- code: example -->
```rust
Breadcrumbs::new("path")
    .step("Trips", |_, _| println!("to all trips"))
    .step("Oslo", |_, _| println!("to Oslo"))
    .here("Hotel")
```
<!-- end -->

## Variants

Names of up to 16 letters stay whole. Longer ones share the room that is left, and a tooltip shows them in full.

![A path in which two long names are cut](images/breadcrumbs-long-light.png)

## Do and don't

- Do use the titles the pages have.
- Do end with the page that is open.

## Accessibility

- Tab goes from step to step and Enter opens one.
- A screen reader calls it Path, from `Strings::path`.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Breadcrumbs` | The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page. |
| `Breadcrumbs::new(id)` | A path without steps yet. |
| `.step(name, go)` | A page above this one, and how to go there. |
| `.here(name)` | This page, last. |
<!-- end -->
