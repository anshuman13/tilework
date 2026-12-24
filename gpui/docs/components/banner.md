---
title: Banner
group: Content
summary: Shows a message about the whole page until it no longer applies.
names: [Banner, Tone]
also: [alert, callout, notice]
related: [toast, error-state]
since: 0.1.0
---

## Example

![An amber banner that says This trip has no hotel, with the button Find one](images/banner-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Banner::new("no-hotel", Tone::Warn, "This trip has no hotel")
    .button(Button::new("find", "Find one").on_click(|_, _, _| println!("search")))
```
<!-- end -->

</details>

## Variants

### Tones

`Info` is for news, `Ok` for something that worked, `Warn` for a risk and `Err` for a failure. The tone gives the colour and the icon.

![Four banners: blue for news, green for done, amber for a risk and red for a failure](images/banner-tones-light.png)

<details>
<summary>Code</summary>

<!-- code: tones -->
```rust
let banners = [
    Banner::new("info", Tone::Info, "The timetable changes on Sunday"),
    Banner::new("ok", Tone::Ok, "Everything is booked"),
    Banner::new("warn", Tone::Warn, "This trip has no hotel"),
    Banner::new("err", Tone::Err, "The payment did not go through"),
];
```
<!-- end -->

</details>

### With text and a cross

Explain it with `text`. Let the user close news with `on_close`.

![A blue banner about a train that does not run, with a line about the new seat and a cross](images/banner-text-light.png)

<details>
<summary>Code</summary>

<!-- code: text -->
```rust
Banner::new("strike", Tone::Info, "The night train does not run on Friday")
    .text("Your seat is moved to the train at 08:25 on Saturday.")
    .on_close(|_, _, _| println!("closed"))
```
<!-- end -->

</details>

## When to use

- For a state of the whole page, such as being offline

## When not to use

- For the result of an action, use a [toast](toast.md).
- For a part that failed to load, use an [error state](error-state.md).

## Do and don't

- Do put it at the top of the page, under the title.
- Do show one at a time.
- Don't add `on_close` when the user has to know.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to its button and its cross. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Presses one. |

## Accessibility

- `Tone::Err` is read out at once, and the others when the screen reader is free.
- When a banner goes, the focus goes back to where it was.

## API

<details>
<summary>API</summary>

<!-- api -->
### Banner

Something the user must know about this page, in the page itself and over its full width. When it goes while the focus is on it, the focus goes back to where it was.

| Name | What it does |
| --- | --- |
| `Banner::new(id, tone, title)` | A banner with one line of text. |
| `.text(text)` | More under that line, such as what to do. |
| `.button(button)` | A button at its end, or below the text in a narrow place. |
| `.on_close(close)` | Adds a close button. |

### Tone

What a mark, banner or toast is about, which gives it its colour and icon.

| Name | What it does |
| --- | --- |
| `Tone::Neutral` | Nothing to act on. |
| `Tone::Info` | Something to know. |
| `Tone::Ok` | It worked. |
| `Tone::Warn` | Something to look at. |
| `Tone::Err` | It failed. |
| `.color(c)` | Its colour in these colours. |
<!-- end -->

</details>
