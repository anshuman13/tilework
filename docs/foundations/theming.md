---
title: Your own colours
group: Foundations
summary: Gives an app its own accent, or its own colours, and checks that they can be read.
related: [colour, button, accessibility]
since: 0.2.0
---

## Another accent

Pass `Palettes::accents` to `Theme::set` once, after `tilework_gpui::init`. The main button, chosen rows, the focus ring and
selected text follow it.

Take a light step of your colour for dark, and a dark one for light.

## Check it

![Four lines, each with a pair of colours and the contrast they reach and need](images/theming-check-light.png)

<!-- code: check -->
```rust
// The accent for dark, then the one for light. This grey is too close to both pages.
let grey = Palettes::accents(rgb(0x777777).into(), rgb(0x777777).into());
let rows = contrast::check(&grey.light).into_iter().take(4).map(|low| {
    kit::still_row(SharedString::from(low.to_string()))
        .child(kit::icon("warning", tokens::ICON, c.warn))
        .child(low.to_string())
        .into_any_element()
});
kit::list(rows.collect(), kit::ROW_PAD, &c)
```
<!-- end -->

Call `contrast::check` for both in a test of your app. An empty list is fine.

## More than the accent

Change what differs and take the rest from `dark()` or `light()`:

`Colors { card: rgb(0x202830).into(), ..dark() }`

Leave the colours for done, soon and failed as they are.

## Light, dark or as the system

`Theme::follow_system` goes with the system. To let people choose, pass a `Mode` to `Theme::follow`, then call
`Theme::sync_components`.

## Do and don't

- Do take all steps from one palette tool.
- Do choose an accent that does not look like a state: no red, amber or green.
- Don't make the accent the colour of large areas.
- Don't write a colour in a page. Put it in the theme.
