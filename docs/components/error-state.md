---
title: Error state
group: Marks and content
summary: Says that something could not be loaded, with a way to try again.
names: [kit::failed]
related: [empty-state, banner, toast]
since: 0.1.0
---

## When to use

- In the place of a list or card that did not load.

## When not to use

- For a field, use its `error`.
- For an action that failed, use a toast.
- When the whole app is offline, use a banner.

## Example

![A red line in a card: Could not load the trips: Not connected, with a Retry button](images/error-state-example-light.png)

<!-- code: example -->
```rust
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
kit::failed("Could not load the trips: Not connected", Some(retry), &c)
```
<!-- end -->

## Variants

Technical words go behind Details. `Hooks::failure` decides which.

![Could not load the trips with a Hide button, and under it the raw reason](images/error-state-details-light.png)

<!-- code: details -->
```rust
let why = "Could not load the trips: missing field `city` at line 3 column 12";
kit::failed(why, None, &c)
```
<!-- end -->

## Do and don't

- Do say what did not work: "Could not load the trips".
- Do keep the old data when there is some, and say that it is old.
- Don't show codes.

## Accessibility

- It is not read out when it appears.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::failed(text, retry, c)` | What failed to load or save, in one line, with its Retry when there is one. A raw reason stands behind Details. |
<!-- end -->
