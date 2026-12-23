---
title: Error messages
group: Patterns
summary: What to say when something fails, and where to show it.
also: [alert, failure, retry]
related: [error-state, banner, toast, empty-state]
since: 0.2.0
---

## How it works

![A red banner says Could not save the trip, that the changes are still here, and has Try again](images/error-messages-banner-light.png)

<details>
<summary>Code</summary>

<!-- code: banner -->
```rust
Banner::new("not-saved", Tone::Err, "Could not save the trip")
    .text("The server did not answer. Your changes are still here.")
    .button(Button::new("again", "Try again").on_click(|_, _, _| println!("again")))
```
<!-- end -->

</details>

- **Say what did not work,** and why if that helps.
- **Say what to do now,** with a button.
- **Keep what the user made,** and tell them so.

### One part of the page

The rest of the page still works.

![Under Weather a card says Could not load the weather, with Retry](images/error-messages-part-light.png)

<details>
<summary>Code</summary>

<!-- code: part -->
```rust
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
kit::group(
    kit::section("Weather", &c),
    kit::failed("Could not load the weather", Some(retry), &c),
)
```
<!-- end -->

</details>

## When to use

- A `Banner`, when what the user did failed
- `kit::failed`, when one part is missing
- `kit::empty_state`, when the page cannot be shown

## When not to use

- An error at the field, for a wrong value

## Do and don't

- Do try again quietly first, when the app can.
- Don't blame the user.
- Don't show codes. `kit::failed` puts them behind Details.

## Accessibility

- `Banner`, `Toasts` and `kit::failed` are read out when they appear.
- An error toast stays until it is closed or three newer errors come.
