---
title: Tabs
group: Navigation
summary: Switches between the parts of one page.
names: [Choices::tabs, Choices::pills, Choice]
also: [pill tabs, view switcher, underline nav, underline panels, tab nav, tab bar]
related: [segmented-control, accordion, breadcrumbs]
since: 0.1.0
---

## Example

![Plan, Bookings and Costs over a line. Plan is underlined, and its text is below](images/tabs-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trip {
    part: usize,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let parts = ["Plan", "Bookings", "Costs"].map(Choice::new);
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

</details>

## Variants

### With a count

To tell how much a part holds before it is opened, give its `Choice` a `count`.

![Two tabs, Plan and Bookings. Bookings has a 3](images/tabs-count-light.png)

<details>
<summary>Code</summary>

<!-- code: count -->
```rust
let parts = [Choice::new("Plan"), Choice::new("Bookings").count(3)];
Choices::tabs("count", "Parts of the trip", parts, 0)
```
<!-- end -->

</details>

### More than fit

Tabs that do not fit scroll sideways, with a shade at the side where more are.

![Tabs cut off at the right side of a narrow page, under a shade](images/tabs-many-light.png)

<details>
<summary>Code</summary>

<!-- code: many -->
```rust
let parts = ["Overview", "Bookings", "Travellers", "Documents", "Costs"].map(Choice::new);
Choices::tabs("many", "Parts of the trip", parts, 0)
```
<!-- end -->

</details>

### Pills

For views of one list, such as open and done, `Choices::pills` has round ends and no line.

![Open with a 4 is filled, Done and All are plain, and all have a border](images/tabs-pills-light.png)

<details>
<summary>Code</summary>

<!-- code: pills -->
```rust
let parts = [Choice::new("Open").count(4), Choice::new("Done"), Choice::new("All")];
Choices::pills("pills", "Bookings", parts, 0)
```
<!-- end -->

</details>

## States

### Chosen and disabled

The chosen tab has a line under it. Use `disabled` on a part that has nothing yet.

![Plan is chosen, and Costs is faded](images/tabs-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let parts = [Choice::new("Plan"), Choice::new("Costs").disabled(true)];
Choices::tabs("states", "Parts of the trip", parts, 0)
```
<!-- end -->

</details>

## When to use

- To show one part of a page at a time

## When not to use

- For another view of the same thing, use a [segmented control](segmented-control.md).
- For the pages of the app, use the [sidebar](sidebar.md).
- For open documents, use [document tabs](document-tabs.md).

## Do and don't

- Do put the most used first.
- Don't hide an error behind a closed tab. Mark the tab.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the chosen tab, and then out of the row. |
| <kbd>←</kbd>, <kbd>→</kbd> | Chooses the tab before or after. |
| <kbd>Home</kbd>, <kbd>End</kbd> | Chooses the first or the last. |

## Accessibility

A screen reader says the count after the name.

## API

<details>
<summary>API</summary>

<!-- api -->
### Choices

One of a few, as radio buttons, segments, tabs or pills. Tab reaches the group, and the arrow keys, Home and End choose in it.

| Name | What it does |
| --- | --- |
| `Choices::tabs(id, label, items, at)` | The parts of a page over a line. More tabs than fit scroll sideways, with a shade at the side where more are. |
| `Choices::pills(id, label, items, at)` | Tabs with round ends and no line, for the views of one list, such as Open and Done. More than fit scroll sideways. |
| `.disabled(disabled)` | Nothing can be chosen now. |
| `.on_pick(pick)` | What a choice does, with its place in the list. |

### Choice

One of `Choices`. A plain text is one too.

| Name | What it does |
| --- | --- |
| `Choice::new(label)` | A choice with this text. |
| `.count(n)` | How many things a tab holds. A screen reader says it after the text. |
| `.disabled(disabled)` | Cannot be chosen now. The arrow keys step over it. |
<!-- end -->

</details>
