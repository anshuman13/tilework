---
title: Themes
group: Foundations
summary: Seven ready themes in light and dark. An app picks one by its name.
also: [dark mode, custom colors, brand]
related: [colour, button, accessibility]
since: 0.2.0
---

## The seven themes

![Seven small windows, one for each theme, with a chosen row, a quiet bubble, a link and a filled button](images/theming-themes-light.png)

Violet is the default, and status, code and charts look the same in each.

## Pick one

List `themes::ALL` by `name`, keep the `id`, then call `Theme::sync_components`.

<details>
<summary>Code</summary>

<!-- code: pick -->
```rust
// What the settings of the app have.
let id = "teal";
themes::by_id(id).unwrap_or(themes::VIOLET).apply(cx);
```
<!-- end -->

</details>

## Light, dark or as the system

Call `Theme::follow_system`, or `Theme::follow` and `Theme::sync_components` when people can choose.

## Your own accent

The main button, chosen rows, tabs, focus ring and selected text follow it.

<details>
<summary>Code</summary>

<!-- code: accent -->
```rust
// The accent for dark, then the one for light.
let teal = Palettes::accents(rgb(0x00bfa6).into(), rgb(0x0b574b).into());
Theme::set(teal, cx);
```
<!-- end -->

</details>

## Shapes

`Theme::set_shape` changes the sizes and looks of the parts.

<details>
<summary>Code</summary>

<!-- code: shape -->
```rust
// After the colours, which set the default shape.
let mut shape = Shape::default();
shape.prop.height = tokens::HEIGHT_SMALL;
shape.group_header.ground = |c| c.background_row_hover;
Theme::set_shape(shape, cx);
```
<!-- end -->

</details>

## Check it

![Four lines, each with a pair of colours and the contrast they reach and need](images/theming-check-light.png)

Test that `contrast::check` returns an empty list for both palettes.

<details>
<summary>Code</summary>

<!-- code: check -->
```rust
// The accent for dark, then the one for light. This grey is too close to both pages.
let grey = Palettes::accents(rgb(0x777777).into(), rgb(0x777777).into());
let rows = contrast::check(&grey.light).into_iter().take(4).map(|low| {
    kit::still_row(SharedString::from(low.to_string()))
        .child(kit::icon("warning", tokens::ICON, c.warn))
        .child(div().flex_1().min_w_0().child(low.to_string()))
        .into_any_element()
});
kit::list(rows.collect(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## More than the accent

Start from `dark()` and `light()`, and replace the fields that differ.

## Do and don't

- Do offer the ready themes before you make one.
- Do take a light step of your colour for dark, and a dark one otherwise.
- Don't choose red, amber or green, which show status.
