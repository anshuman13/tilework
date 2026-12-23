---
title: Status
group: Patterns
summary: Shows how something is going, with the same five levels everywhere.
related: [tag, badge, banner, toast]
since: 0.2.0
---

## When to use

- When things are in one of a few states and the user looks for those that need them.

## When not to use

- For kinds, such as a city trip or a hike, use a `Tag` without a tone, or the `hue_*` colours in a chart.
- For what happened over time, use a timeline.

## How it works

![Five tags with their meaning: Not known in grey, On time in green, Boarding in blue, Late in amber, Cancelled in red](images/status-levels-light.png)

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
        .child(div().w(px(120.)).flex().child(Tag::new(name, name).tone(tone)))
        .child(div().text_color(c.fg_muted).child(means))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

| Level | It means | Health | Priority | A job |
| --- | --- | --- | --- | --- |
| `Tone::Neutral` | nothing is known, or it does not matter | No data | Low | Waiting |
| `Tone::Ok` | as it should be | Healthy | | Done |
| `Tone::Info` | happens now, and is fine | Starting | Normal | Running |
| `Tone::Warn` | look at it soon | Slow | High | Late |
| `Tone::Err` | someone is needed now | Down | Urgent | Failed |

Take your own words and keep the levels. If you need a sixth, two of your states probably ask for the same action.

### In a list

![Three trains. Bergen has a red tag Cancelled, Trondheim an amber 12 min late, and Stavanger none](images/status-list-light.png)

<!-- code: list -->
```rust
// The worst first. A train that is on time needs no colour.
let trains = [
    ("Bergen", "Leaves at 08:25", Some(("Cancelled", Tone::Err))),
    ("Trondheim", "Leaves at 09:02", Some(("12 min late", Tone::Warn))),
    ("Stavanger", "Leaves at 08:40", None),
];
let rows = trains.map(|(to, when, state)| {
    kit::row(to, &c)
        .aria_label(to)
        .child(kit::lines(to, Some(when.into()), &c))
        .children(state.map(|(name, tone)| Tag::new(name, name).tone(tone)))
        .into_any_element()
});
kit::list(rows.into(), kit::ROW_PAD, &c)
```
<!-- end -->

Leave out the tag of whatever is as it should be. In a list where most is fine, the few tags then stand out. Put the worst first,
or offer that order.

### Which mark

| Where | Mark |
| --- | --- |
| In a row or a title | `Tag` with a word |
| Where there is no room for a word | `Badge::dot`, whose label a screen reader says |
| How many need something | `Badge::count` |
| The whole page | `Banner` |
| It happened just now | a toast |

## Do and don't

- Do use the same word for a state everywhere, also in filters and messages.
- Do say how much where you can: "12 min late" tells more than "Late".
- Don't let the colour stand alone. Some people do not see red and green apart.
- Don't use `Tone::Err` for something that is only unusual.
- Don't use these colours for decoration, or for lines in a chart that have no good and bad.

## Accessibility

- Put the state in the `aria_label` of its row: "Bergen, cancelled".
- All tones pass the contrast check on the page and on a card, in light and dark.
