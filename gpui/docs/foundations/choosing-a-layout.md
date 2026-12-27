---
title: Choosing a layout
group: Foundations
summary: Whether to show things as a list, a table, a board or cards, and where colour goes.
also: [list or table, view, page template, colour on a page, overview]
related: [page-layout, table, board, card, list-row, status]
since: 0.5.0
---

## Which one

Start with what people come to do.

| They want to | Take | Page |
| --- | --- | --- |
| find one and open it | rows, under a `GroupHeader` for each state | `PageLayout::list` |
| move work from one state to the next | a [board](../components/board.md) | `PageLayout::board` |
| compare the same values of many things | a [table](../components/table.md) | `PageLayout::list` |
| know a thing by its picture | a card for each | `PageLayout::list` |
| read or change one thing | its text, with the facts beside it | `PageLayout::detail` |
| set how something works | groups of settings | `PageLayout::settings` |

## The same tasks twice

A list holds more, and a board shows where work piles up.

![Three tasks as rows under Planned and Started, and below them as cards in two columns](images/choosing-a-layout-same-light.png)

<details>
<summary>Code</summary>

<!-- code: same -->
```rust
let tasks = [("Buy a map", 0), ("Pay for the cabin", 0), ("Find a ferry", 1)];
let lanes = [("Planned", "mark-empty"), ("Started", "mark-half")];
let list = lanes.iter().enumerate().flat_map(|(at, (name, mark))| {
    let rows = tasks.iter().filter(move |(_, lane)| *lane == at).map(|&(task, _)| {
        kit::row(task, &c)
            .min_h(tokens::H_LIST)
            .child(kit::lines(task, None, &c))
            .into_any_element()
    });
    let head = GroupHeader::new(*name, *name).mark(*mark, c.fg_muted);
    std::iter::once(head.into_any_element()).chain(rows).collect::<Vec<_>>()
});
let board = lanes
    .iter()
    .enumerate()
    .fold(Board::new("board", "Tasks"), |board, (at, (name, mark))| {
        let cards = tasks.iter().filter(|(_, lane)| *lane == at);
        let cards = cards.map(|&(task, _)| BoardCard::new(task, task));
        board.lane(Lane::new(*name, *name).mark(*mark, c.fg_muted).cards(cards))
    });
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_24)
    .child(div().flex().flex_col().children(list))
    .child(div().h(px(190.)).child(board))
```
<!-- end -->

</details>

## Colour on a page

Leave the page grey and colour what needs attention.

![Three bookings. Only Cancelled is red, the other two are grey](images/choosing-a-layout-quiet-light.png)

<details>
<summary>Code</summary>

<!-- code: quiet -->
```rust
let row = |name: &'static str, mark: &str, color, state: &'static str| {
    kit::row(name, &c)
        .child(kit::icon(mark, tokens::ICON_ROW, color))
        .child(kit::lines(name, None, &c))
        .child(kit::end(state, color))
        .into_any_element()
};
let rows = vec![
    row("Night train to Bodø", "mark-failed", c.err, "Cancelled"),
    row("Cabin in Reine", "mark-half", c.fg_muted, "Asked"),
    row("Ferry to Moskenes", "mark-empty", c.fg_muted, "Planned"),
];
kit::list(rows, kit::ROW_PAD, &c)
```
<!-- end -->

</details>

## Too much colour

Here nothing stands out.

![The same bookings with a red, a blue and a yellow tag, and a filled button in every row](images/choosing-a-layout-loud-light.png)

## Do and don't

- Do say a state once: in the group header or in the row.
- Do use green for done, yellow for what waits for someone and red for failed.
- Don't put a long list in a card. It fills the page.
- Don't make a table of two columns.
