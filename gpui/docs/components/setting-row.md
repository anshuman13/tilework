---
title: Setting row
group: Layout
summary: Shows a setting with its name at the left and its control at the right.
names: [kit::setting]
also: [preferences, settings, options]
related: [card, switch, segmented-control]
since: 0.2.0
---

## Example

![Start with and Old trips, each with its control at the right](images/setting-row-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Settings {
    start: usize,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let start = Choices::segments("start", "Start with", ["Day", "Week"], self.start).on_pick(cx.listener(
            |s, at, _, cx| {
                s.start = *at;
                cx.notify();
            },
        ));
        let clean = Button::new("clean", "Delete").on_click(|_, _, _| println!("ask first"));
        let rows = vec![
            kit::setting("Start with", None, start, &c).into_any_element(),
            kit::setting("Old trips", Some("12 trips take 40 MB".into()), clean, &c).into_any_element(),
        ];
        kit::list(rows, kit::ROW_PAD, &c)
    }
}
```
<!-- end -->

</details>

## Variants

### With a switch

A switch has its own text, so it goes in the list without `kit::setting`.

![Mail before a trip with a switch at the right](images/setting-row-switch-light.png)

<details>
<summary>Code</summary>

<!-- code: switch -->
```rust
let mail = Switch::new("mail", "Mail before a trip", self.on).on_change(cx.listener(|s, on, _, cx| {
    s.on = *on;
    cx.notify();
}));
let row = div().px(kit::ROW_PAD - tokens::SPACE_4).py(tokens::SPACE_8).child(mail);
kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## When to use

- On a settings page, in a `kit::list` under a section

## When not to use

- In a form with a Save button, use a [text field](text-field.md) or another `Field`.

## Do and don't

- Do save each change at once.
- Do name what is set: "Mail before a trip".
- Don't put two controls in a row.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the control of the next row. |

## Accessibility

Give the control the same name as the row.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::setting(name, help, control, c)` | A setting: its name, one muted line when the name does not say enough, and its control at the right, or below in a narrow page. For a `list`; a `Switch` has its own text and goes in the list without it. |
<!-- end -->

</details>
