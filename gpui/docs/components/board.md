---
title: Board
group: Content
summary: Shows cards in columns, one column for each state.
names: [Board, Lane, BoardCard]
also: [kanban, columns, swimlane]
related: [property-chip, group-header, table]
since: 0.4.0
---

## Example

![Three columns, Planned with two cards, Started with one and Done with one](images/board-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Tasks {
    // Each task and its column.
    at: [(&'static str, usize); 4],
}

const LANES: [(&str, &str); 3] = [
    ("Planned", "mark-empty"),
    ("Started", "mark-half"),
    ("Done", "mark-done"),
];

impl Render for Tasks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let tasks = cx.weak_entity();
        let mut board = Board::new("trip", "The trip").on_move(move |card, lane, _, cx| {
            let _ = tasks.update(cx, |tasks, cx| tasks.put(card, lane, cx));
        });
        for (i, (name, mark)) in LANES.into_iter().enumerate() {
            let tasks = self.at.iter().filter(|(_, lane)| *lane == i);
            let cards = tasks.map(|&(task, _)| {
                BoardCard::new(task, task)
                    .meta("Before 3 May")
                    .prop(Prop::new(SharedString::from(format!("{task} trip")), "Lofoten").icon("hexagon"))
                    .on_click(move |_, _, _| println!("{task}"))
            });
            let color = [c.fg_muted, c.warn, c.ok][i];
            let lane = Lane::new(name, name).mark(mark, color).cards(cards);
            board = board.lane(lane.on_add("New task", |_, _, _| println!("new")));
        }
        div().h(px(300.)).child(board)
    }
}

impl Tasks {
    fn put(&mut self, card: &str, lane: &str, cx: &mut Context<Self>) {
        let to = LANES.iter().position(|(name, _)| *name == lane);
        let task = self.at.iter_mut().find(|(task, _)| *task == card);
        if let Some((task, to)) = task.zip(to) {
            task.1 = to;
            cx.notify();
        }
    }
}
```
<!-- end -->

</details>

## States

### The open card

Use `on` for the card whose page shows beside the board.

![Two cards under Started 2. The first has a coloured edge](images/board-open-light.png)

<details>
<summary>Code</summary>

<!-- code: open -->
```rust
let card = |name: &'static str| BoardCard::new(name, name).on_click(|_, _, _| println!("open"));
let lane = Lane::new("started", "Started")
    .mark("mark-half", c.warn)
    .count(2)
    .cards([card("Find a ferry").on(true), card("Rent a car")]);
let board = Board::new("open", "The trip").lane(lane);
```
<!-- end -->

</details>

## When to use

- For work that moves through a few states

## When not to use

- To compare dates or sums, use a [table](table.md).
- For more than about 6 states, use a list with [group headers](group-header.md).

## Do and don't

- Do offer the move in a menu too, for people without a mouse.
- Do show a long column in parts, with `foot` to load more.
- Don't say the state on the card. The column says it.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next column. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves over the cards of a column. |
| <kbd>Enter</kbd> | Opens the card. |

## Accessibility

A screen reader finds each column as a list, with its name and count.

## API

<details>
<summary>API</summary>

<!-- api -->
### Board

Cards in columns, one for each state. Each column scrolls by itself, and more columns than fit scroll sideways. It is as high as what it is in. Tab goes from column to column, the arrow keys move over the cards and Enter opens one.

| Name | What it does |
| --- | --- |
| `Board::new(id, label)` | An empty board. `label` is what a screen reader calls it. |
| `.lane(lane)` | One more column, at the right. |
| `.on_move(put)` | Cards can be dragged to another column. It gets the ids of the card and of the column. Let the user do the same without a mouse, such as in the menu of what the card opens. |

### Lane

A column of a `Board` with the cards of one state.

| Name | What it does |
| --- | --- |
| `Lane::new(id, label)` | An empty column with this name. |
| `.mark(name, color)` | The icon of its state, in its colour. |
| `.count(n)` | How many there are, also of those that do not show. |
| `.on_add(label, add)` | Adds a button that makes a new card in this column. `label` is what it does, such as "New task". |
| `.cards(cards)` | Its cards, from the top. |
| `.foot(el)` | What stands under the cards, such as a `nav::load_more`. |

### BoardCard

A card of a `Lane`: a title on at most three lines, a muted line over it and what is known of it under it.

| Name | What it does |
| --- | --- |
| `BoardCard::new(id, title)` | A card with this title. Its id is its own in the whole board. |
| `.meta(text)` | Muted text over the title, such as a date. |
| `.prop(prop)` | One thing that is known of it, under the title. |
| `.on(on)` | Whether this is the card that is open. |
| `.on_click(click)` | What a press does: open what the card stands for. |
<!-- end -->

</details>
