---
title: Error state
group: Content
summary: Says that something could not be loaded, and offers Retry.
names: [kit::failed]
also: [error page, retry, failed]
related: [empty-state, banner, toast]
since: 0.1.0
---

## Example

![A red line in a card: Could not load the trips: Not connected, with a Retry button](images/error-state-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
kit::failed("Could not load the trips: Not connected", Some(retry), &c)
```
<!-- end -->

</details>

## Variants

### With details

Technical words go behind Details, and `Hooks::failure` decides which.

![Could not load the trips with a Hide button, and under it the raw reason](images/error-state-details-light.png)

<details>
<summary>Code</summary>

<!-- code: details -->
```rust
let why = "Could not load the trips: missing field `city` at line 3 column 12";
kit::failed(why, None, &c)
```
<!-- end -->

</details>

## When to use

- In the place of a list or card that did not load

## When not to use

- For a wrong value, use the `error` of the [text field](text-field.md).
- For an action that failed, use a [toast](toast.md).
- When the whole app is offline, use a [banner](banner.md).

## Do and don't

- Do say what did not work: "Could not load the trips".
- Do keep the old data when there is some, and say that it is old.
- Don't show a code without words.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to Retry or Details. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses it. |

## Accessibility

A screen reader says it when it appears.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::failed(text, retry, c)` | What failed to load or save, in one line, with its Retry when there is one. A raw reason goes behind Details. Tab reaches both buttons. For cards made in a loop, give each Retry an id of its own, so that Details stays with its card. |
<!-- end -->

</details>
