---
title: Link
group: Controls
summary: Goes to another page of the app or to a website.
names: [Link]
also: [anchor, hyperlink, text button]
related: [button, breadcrumbs, load-more]
since: 0.1.0
---

## Example

![The link All trips in the accent colour](images/link-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Link::new("trips", "All trips")
    .on_click(|_, _, _| println!("to the trips"))
```
<!-- end -->

</details>

## Variants

With `url` it opens a website, and an arrow says so.

![The link Timetable, which ends in an arrow](images/link-website-light.png)

<details>
<summary>Code</summary>

<!-- code: website -->
```rust
Link::new("timetable", "Timetable")
    .url("https://example.com/timetable")
```
<!-- end -->

</details>

## States

![A faded link](images/link-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
Link::new("off", "All trips")
    .disabled(true)
```
<!-- end -->

</details>

## When to use

- To go to a page of the app
- To open a website

## When not to use

- A button, to change something

## Do and don't

- Do name the place, such as "Timetable".
- Don't write "Click here".

## Keyboard

Tab reaches it and Enter opens it.

## Accessibility

A screen reader does not say that the link leaves the app.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Link` | Text that goes somewhere: a page of the app with `on_click`, or a web page with `url`. |
| `Link::new(id, label)` | A link with this text. |
| `.url(url)` | Opens this address in the browser, and shows an arrow that says so. |
| `.disabled(disabled)` | Goes nowhere now. Tab passes it. If it has the focus by then, it keeps it. |
| `.on_click(click)` | What a press does, before the address opens. |
<!-- end -->

</details>
