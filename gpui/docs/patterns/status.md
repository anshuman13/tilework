---
title: Status
group: Patterns
summary: Five levels of status, used the same way everywhere.
also: [health, severity, state label, traffic light]
related: [tag, badge, banner, toast]
since: 0.2.0
---

## How it works

![Three trains. Bergen has a red tag Cancelled, Trondheim an amber 12 min late, and Stavanger none](images/status-list-light.png)

<details>
<summary>Code</summary>

<!-- code: list -->
```rust
// The worst first. A train that is on time needs no colour.
let trains = [
    ("Bergen", "Leaves at 08:25", Some(("Cancelled", Tone::Err))),
    ("Trondheim", "Leaves at 09:02", Some(("12 min late", Tone::Warn))),
    ("Stavanger", "Leaves at 08:40", None),
];
let rows = trains.map(|(to, when, state)| {
    let said = state.map_or("on time", |(name, _)| name);
    kit::row(to, &c)
        .aria_label(format!("{to}, {said}"))
        .child(kit::lines(to, Some(when.into()), &c))
        .children(state.map(|(name, tone)| Tag::new(name, name).tone(tone)))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

- **Put the worst first.**
- **Leave out the tag** of what is as it should be.
- **Say how much,** such as "12 min late".

### Five levels

Use your own words and keep the levels.

![Five tags with their meaning: Not known in grey, On time in green, Boarding in blue, Late in amber, Cancelled in red](images/status-levels-light.png)

<details>
<summary>Code</summary>

<!-- code: levels -->
```rust
let levels = [
    ("Not known", Tone::Neutral, "Nothing was heard, or it is not set"),
    ("On time", Tone::Ok, "As it should be"),
    ("Boarding", Tone::Info, "Happens now, and is fine"),
    ("Late", Tone::Warn, "Look at it soon"),
    ("Cancelled", Tone::Err, "Needs someone now"),
];
let rows = levels.map(|(name, tone, means)| {
    kit::still_row(name)
        .child(
            div()
                .flex_none()
                .w(px(96.))
                .flex()
                .child(Tag::new(name, name).tone(tone)),
        )
        .child(div().flex_1().min_w_0().text_color(c.fg_muted).child(means))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## When to use

- A `Tag`, in a row or a title
- `Badge::dot`, where a word has no room
- `Badge::count`, for how many need something

## When not to use

- A `Timeline`, for what happened over time

## Do and don't

- Do use one word for a state everywhere.
- Don't rely on colour alone.
- Don't use `Tone::Err` unless something failed or needs action now.

## Accessibility

- Put the state in the `aria_label` of its row, such as "Bergen, cancelled".
- `Badge::dot` has a label that a screen reader says.
