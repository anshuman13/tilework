---
title: Tabs
group: Navigation
summary: Goes between the parts of one page.
names: [Choices::tabs, Choice]
related: [segmented-control, accordion, breadcrumbs]
since: 0.1.0
---

## When to use

- When a page has a few parts and the user needs one at a time.

## When not to use

- To show the same thing in another way, use a segmented control.
- For steps in an order, use a page with a button that goes on.
- To go to other pages, use the list at the side of the window.

## Example

![Plan, Bookings with a 3, and Costs over a line. Plan is underlined](images/tabs-example-light.png)

`count` shows how many things are behind a tab.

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

Tabs that do not fit scroll sideways, and the chosen one comes into view.

![Tabs cut off at the right side of a narrow page](images/tabs-many-light.png)

## Do and don't

- Do name a tab with one or two words.
- Do put the part that is used most first.
- Don't hide an error behind a tab that is not open. Mark the tab.
- Don't put tabs in tabs.

## Accessibility

- Tab reaches the row as a whole. The arrow keys, Home and End choose in it.
- A screen reader says the name, the place in the row and which one is open. It does not say the count, so put that in the page too.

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
