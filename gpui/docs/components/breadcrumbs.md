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

### Long names

When there is little room, a long name is cut and shows in full in a tooltip.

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

### Many steps

When cutting names is not enough, the steps in the middle go in a menu behind three dots.

![A path with three dots, and under them a menu with the steps that did not fit](images/breadcrumbs-menu-light.png)

<details>
<summary>Code</summary>

<!-- code: menu -->
```rust
[
    "Norway",
    "Oslo in the winter",
    "Places to stay",
    "Hotels at the harbour",
]
.into_iter()
.fold(Breadcrumbs::new("deep"), |path, name| {
    path.step(name, move |_, _| println!("to {name}"))
})
.here("Harbour House")
```
<!-- end -->

</details>

## When to use

- On a page two or more levels down

## When not to use

- For one step back, use a [link](link.md).
- To look around in all folders, use a [tree](tree.md).

## Do and don't

- Do use the titles the pages have.
- Don't use them for the steps of a form.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next step, or to the menu of the others. |
| <kbd>Enter</kbd> | Opens the page or the menu. |

## Accessibility

After a step is opened, Tab goes on from the last step of the new path.

## API

<details>
<summary>API</summary>

<!-- api -->
### Breadcrumbs

The way to this page, such as "Trips / Oslo / Hotel". Each step but the last goes back to its page. Without room for all, the steps in the middle go in a menu.

| Name | What it does |
| --- | --- |
| `Breadcrumbs::new(id)` | A path without steps yet. |
| `.step(name, go)` | A page above this one, and how to go there. |
| `.here(name)` | This page, last. |
<!-- end -->

</details>
