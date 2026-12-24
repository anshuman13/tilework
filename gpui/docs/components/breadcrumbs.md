---
title: Breadcrumbs
group: Navigation
summary: Shows where this page is and links to the pages above it.
names: [Breadcrumbs]
also: [path, trail]
related: [link, tabs, page]
since: 0.1.0
---

## Example

![Trips, Oslo and Hotel with arrows between them. Hotel is strong](images/breadcrumbs-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Breadcrumbs::new("path")
    .step("Trips", |_, _| println!("to all trips"))
    .step("Oslo", |_, _| println!("to Oslo"))
    .here("Hotel")
```
<!-- end -->

</details>

## Variants

Without room for all, long names are cut and the steps in the middle go in a menu.

![A path in which the long name in the middle is cut](images/breadcrumbs-long-light.png)

<details>
<summary>Code</summary>

<!-- code: long -->
```rust
Breadcrumbs::new("long")
    .step("Trips", |_, _| println!("to all trips"))
    .step("Oslo in the winter with everyone we know", |_, _| println!("to Oslo"))
    .here("Hotel")
```
<!-- end -->

</details>

## When to use

- On a page two or more levels down

## When not to use

- A link, for one step back

## Do and don't

- Do use the titles the pages have.
- Don't use them for the steps of a form.

## Keyboard

Tab goes from step to step, and to the menu of the others. Enter opens one, and Tab then goes on from this page's step.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Breadcrumbs` | The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page. Without room for all, the steps in the middle go in a menu. |
| `Breadcrumbs::new(id)` | A path without steps yet. |
| `.step(name, go)` | A page above this one, and how to go there. |
| `.here(name)` | This page, last. |
<!-- end -->

</details>
