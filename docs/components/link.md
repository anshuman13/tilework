---
title: Link
group: Controls
summary: Goes to another page of the app or to a website.
names: [Link]
related: [button, breadcrumbs, load-more]
since: 0.1.0
---

## When to use

- To go to a page of the app.
- To open a website, with `url`. An arrow says so.

## When not to use

- To change something, use a button.

## Example

![The links All trips and Timetable. Timetable ends in an arrow](images/link-example-light.png)

<!-- code: example -->
```rust
div()
    .flex()
    .gap(tokens::SPACE_16)
    .child(Link::new("trips", "All trips").on_click(|_, _, _| println!("to the trips")))
    .child(Link::new("timetable", "Timetable").url("https://example.com/timetable"))
```
<!-- end -->

## States

![A link in the accent colour beside a faded one](images/link-states-light.png)

It is underlined under the pointer.

## Do and don't

- Do name the place: "Timetable".
- Don't write "Click here".

## Accessibility

- Tab reaches it and Enter opens it.
- A screen reader does not say that the link leaves the app.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Link` | Text that goes somewhere: a page of the app with `on_click`, or a web page with `url`. |
| `Link::new(id, label)` | A link with this text. |
| `.url(url)` | Opens this address in the browser, and shows an arrow that says so. |
| `.disabled(disabled)` | Goes nowhere now. |
| `.on_click(click)` | What a press does, before the address opens. |
<!-- end -->
