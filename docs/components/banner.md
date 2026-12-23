---
title: Banner
group: Marks and content
summary: Tells something about the whole page that stays true for a while.
names: [Banner, Tone]
related: [toast, error-state]
since: 0.1.0
---

## When to use

- For a state that affects everything on the page, such as being offline.
- For something the user should do soon, with a button that does it.

## When not to use

- For the result of an action, use a toast.
- For a part that failed to load, use an error state in its place.

## Example

![A blue-grey banner that says This trip has no hotel, with the button Find one and a cross](images/banner-example-light.png)

<!-- code: example -->
```rust
Banner::new("no-hotel", Tone::Warn, "This trip has no hotel")
    .text("Rooms in Oslo go fast in May.")
    .button(Button::new("find", "Find one").on_click(|_, _, _| println!("search")))
    .on_close(|_, _, _| println!("closed"))
```
<!-- end -->

## Variants

![Four banners: blue for news, green for done, blue-grey for a risk and red for a failure](images/banner-tones-light.png)

The tone gives the colour and the icon. Leave `on_close` out while the user has to know about it.

## Do and don't

- Do put it at the top of the page, under the title.
- Do show one at a time, the most important one.
- Don't use it to advertise.

## Accessibility

- A screen reader reads a banner with `Tone::Err` at once, and the others when it is free.
- The icon and the words carry the meaning, so it does not depend on colour.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Banner` | Something the user must know about this page, in the page itself and over its full width. |
| `Banner::new(id, tone, title)` | A banner with one line of text. |
| `.text(text)` | More under that line, such as what to do. |
| `.button(button)` | A button at its end. |
| `.on_close(close)` | Adds a close button. |
| `Tone` | What a mark, banner or toast is about, which gives it its colour and icon. |
| `Tone::Neutral` | Nothing to act on. |
| `Tone::Info` | Something to know. |
| `Tone::Ok` | It worked. |
| `Tone::Warn` | Something to look at. |
| `Tone::Err` | It failed. |
| `.color(c)` | Its colour in these colours. |
<!-- end -->
