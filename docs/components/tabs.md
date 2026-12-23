---
title: Tabs
group: Navigation
summary: Switches between the parts of one page.
names: [Choices::tabs, Choice]
related: [segmented-control, accordion, breadcrumbs]
since: 0.1.0
---

## When to use

- When a page has parts and the user needs one at a time.

## When not to use

- For another view of the same, use a segmented control.
- For other pages, use the sidebar.

## Example

![Plan, Bookings with a 3, and Costs over a line. Plan is underlined](images/tabs-example-light.png)

`count` says how many are behind a tab.

<!-- code: example -->
```rust
struct Trip {
    part: usize,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let parts = [
            Choice::new("Plan"),
            Choice::new("Bookings").count(3),
            Choice::new("Costs"),
        ];
        let tabs =
            Choices::tabs("parts", "Parts of the trip", parts, self.part).on_pick(cx.listener(|trip, at, _, cx| {
                trip.part = *at;
                cx.notify();
            }));
        let body = ["Four days in Oslo", "Train, hotel, museum", "4,200 so far"][self.part];
        div().flex().flex_col().gap(tokens::SPACE_16).child(tabs).child(body)
    }
}
```
<!-- end -->

## Variants

Tabs that do not fit scroll sideways.

![Tabs cut off at the right side of a narrow page](images/tabs-many-light.png)

## Do and don't

- Do use one or two words.
- Do put the most used first.
- Don't hide an error behind a closed tab. Mark the tab.

## Accessibility

- Tab reaches the row. The arrow keys choose.
- The count is not read out. Put it in the page too.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Choices::tabs(id, label, items, at)` | The parts of a page over a line. More tabs than fit scroll sideways. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |
| `Choice` | One of `Choices`. A plain text is one too. |
| `Choice::new(label)` | A choice with this text. |
| `.help(text)` | A muted line under the text of a radio button. |
| `.count(n)` | How many things a tab holds. |
| `.disabled(disabled)` | Cannot be chosen now. The arrow keys step over it. |
<!-- end -->
