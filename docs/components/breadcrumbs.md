---
title: Breadcrumbs
group: Navigation
summary: Shows where this page is and links to the pages above it.
names: [Breadcrumbs]
related: [link, tabs, page]
since: 0.1.0
---

## When to use

- On a page that is two or more levels down.

## When not to use

- For the steps of a form.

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

Names over 16 letters are cut, with the whole name in a tooltip.

![A path in which two long names are cut](images/breadcrumbs-long-light.png)

## Do and don't

- Do use the titles the pages have.

## Accessibility

- Tab goes from step to step and Enter opens one.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Breadcrumbs` | The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page. |
| `Breadcrumbs::new(id)` | A path without steps yet. |
| `.step(name, go)` | A page above this one, and how to go there. |
| `.here(name)` | This page, last. |
<!-- end -->
