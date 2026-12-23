---
title: Setting row
group: Layout
summary: Shows a setting with its name at the left and its control at the right.
names: [kit::setting]
related: [card, switch, segmented-control]
since: 0.2.0
---

## When to use

- On a settings page, in a `kit::list` under a section.

## When not to use

- In a form with a Save button, use `Field`.

## Example

![Start with, Mail before a trip and Old trips, each with its control at the right](images/setting-row-example-light.png)

<!-- code: example -->
```rust
struct Settings {
    start: usize,
    mail: bool,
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
        let mail = Switch::new("mail", "Mail before a trip", self.mail)
            .help("The evening before you leave")
            .on_change(cx.listener(|s, on, _, cx| {
                s.mail = *on;
                cx.notify();
            }));
        let mail = div().px(kit::ROW_PAD - tokens::SPACE_4).py(tokens::SPACE_8).child(mail);
        let clean = Button::new("clean", "Delete").on_click(|_, _, _| println!("ask first"));
        let rows = vec![
            kit::setting("Start with", None, start, &c).into_any_element(),
            mail.into_any_element(),
            kit::setting("Old trips", Some("12 trips take 40 MB".into()), clean, &c).into_any_element(),
        ];
        kit::group(kit::section("Trips", &c), kit::list(rows, kit::ROW_PAD, &c))
    }
}
```
<!-- end -->

## Do and don't

- Do save each change at once.
- Do name what is set: "Mail before a trip".
- Don't put two controls in a row.

## Accessibility

- Give the control the same name as the row.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `kit::setting(name, help, control, c)` | A setting: its name, one muted line when the name does not say enough, and its control at the right. For a `list`; a `Switch` has its own text and goes in the list without it. |
<!-- end -->
