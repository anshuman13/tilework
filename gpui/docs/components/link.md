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

![The sentence Oslo is one of 12 trips, and after it the link See all trips in the accent colour](images/link-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_4)
    .child("Oslo is one of 12 trips.")
    .child(Link::new("trips", "See all trips").on_click(|_, _, _| println!("to the trips")))
```
<!-- end -->

</details>

## Variants

### To a website

Use `url` for a page outside the app. An arrow after the text says that it leaves.

![A line about the night train, and after it the link Timetable, which ends in an arrow](images/link-website-light.png)

<details>
<summary>Code</summary>

<!-- code: website -->
```rust
div()
    .flex()
    .flex_wrap()
    .gap(tokens::SPACE_4)
    .child("The night train leaves at 23:03.")
    .child(Link::new("timetable", "Timetable").url("https://example.com/timetable"))
```
<!-- end -->

</details>

## States

### Off

Use `disabled` while there is nothing to open yet.

![A faded link](images/link-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
Link::new("off", "See all trips")
    .disabled(true)
```
<!-- end -->

</details>

## When to use

- To go to a page of the app
- To open a website

## When not to use

- To change or start something, use a [button](button.md).
- To show the pages above this one, use [breadcrumbs](breadcrumbs.md).

## Do and don't

- Do name the place, such as "Timetable".
- Don't write "Click here".

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the link. |
| <kbd>Enter</kbd> | Opens it. |

## Accessibility

A screen reader does not say that a link leaves the app. Say it in the text when it matters.

## API

<details>
<summary>API</summary>

<!-- api -->
### Link

Text that goes somewhere: a page of the app with `on_click`, or a web page with `url`.

| Name | What it does |
| --- | --- |
| `Link::new(id, label)` | A link with this text. |
| `.url(url)` | Opens this address in the browser, and shows an arrow that says so. |
| `.disabled(disabled)` | Goes nowhere now. Tab passes it. If it has the focus by then, it keeps it. |
| `.on_click(click)` | What a press does, before the address opens. |
<!-- end -->

</details>
