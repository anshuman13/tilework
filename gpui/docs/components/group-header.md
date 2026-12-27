---
title: Group header
group: Layout
summary: Names the rows that have the same state in a long list.
names: [GroupHeader]
also: [list group, group row, sticky header]
related: [section, board, list-row]
since: 0.4.0
---

## Example

![Booked 2 with a green mark, an arrow and a plus, over two rows](images/group-header-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Bookings {
    open: bool,
}

impl Render for Bookings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let head = GroupHeader::new("booked", "Booked")
            .mark("mark-done", c.mark_done)
            .count(2)
            .on_add("New booking", |_, _, _| println!("new"))
            .on_fold(
                self.open,
                cx.listener(|bookings, _, _, cx| {
                    bookings.open = !bookings.open;
                    cx.notify();
                }),
            );
        let rows = ["Night train to Bodø", "Cabin in Reine"].map(|name| {
            kit::row(name, &c)
                .min_h(tokens::H_LIST)
                .rounded(tokens::R_CONTROL)
                .child(kit::lines(name, None, &c))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_2)
            .child(head)
            .children(rows.into_iter().filter(|_| self.open))
    }
}
```
<!-- end -->

</details>

## Variants

### Tinted

For the one group to look at first, `tinted` gives the ground the colour of the mark.

![Waits for you 1 on a yellow ground](images/group-header-tinted-light.png)

<details>
<summary>Code</summary>

<!-- code: tinted -->
```rust
GroupHeader::new("asks", "Waits for you")
    .mark("mark-question", c.warn)
    .count(1)
    .tinted()
```
<!-- end -->

</details>

### Closed

With `on_fold`, an arrow shows whether the group is open. A [theme](../foundations/theming.md) says where it stands.

![Three closed headers, Under way, Waiting and Done, each in the colour of its mark](images/group-header-folded-light.png)

<details>
<summary>Code</summary>

<!-- code: folded -->
```rust
let states = [
    ("Under way", "mark-half", c.mark_going, 2),
    ("Waiting", "mark-empty", c.fg_muted, 5),
    ("Done", "mark-done", c.mark_done, 3),
];
let heads = states.map(|(name, mark, color, n)| {
    GroupHeader::new(name, name)
        .mark(mark, color)
        .count(n)
        .tinted()
        .on_fold(false, |_, _, _| println!("open"))
});
```
<!-- end -->

</details>

## When to use

- In a long list that is grouped by state, person or day

## When not to use

- Over a card or a form, use a [section](section.md).

## Do and don't

- Do keep a group with no rows out of the list.
- Don't tint more than two groups, unless the tint of your theme is faint.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the header and then to its button. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Closes or opens the group. |

## Accessibility

A screen reader says the count after the name, and whether the group is open.

## API

<details>
<summary>API</summary>

<!-- api -->
### GroupHeader

The line over rows that have something in common, such as their state: its mark, its name and how many they are, on a quiet ground. In a long list without cards it parts the groups better than a `kit::section`.

| Name | What it does |
| --- | --- |
| `GroupHeader::new(id, label)` | A line with this name. |
| `.mark(name, color)` | The icon of what the rows have in common, in its colour. |
| `.count(n)` | How many rows there are. A screen reader says it after the name. |
| `.tinted()` | Tints the ground in the colour of the mark, all of it or from the left, as the [shape] of the theme says. |
| `.on_add(label, add)` | Adds a button at the end that makes a new row in this group. `label` is what it does, such as "New task". |
| `.on_fold(open, fold)` | A press closes the group or opens it again. Draw its rows only while it is `open`. An arrow shows which it is. |
<!-- end -->

</details>
