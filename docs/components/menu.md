---
title: Menu
group: Over the page
summary: Opens a list of actions, choices or filters at a button.
names: [menu::more, menu::button, menu::button_on, menu::on_right_click, menu::select, menu::count, menu::filter, menu::filter_on, menu::Entry, kit::menu_item, kit::menu_row]
related: [button, select, list-row, search-field]
since: 0.1.0
---

## When to use

- `menu::more` for the actions of a page that are used less often.
- `menu::button` and `menu::on_right_click` for the actions of a row.
- `menu::select` to change the order or the view of a list.
- `menu::filter` for filters that are on or off.
- `menu::count` for the names behind a number, such as "3 people".

## When not to use

- For the most used action, use a button beside the menu.
- For a value in a form, use a select.

## Example

![A page called Oslo with an open menu: Rename, Copy link, and a red Delete under a line](images/menu-example-light.png)

An entry marked with `danger` is red and stands under a line. Put it last.

<!-- code: example -->
```rust
let actions = vec![
    Entry::new("Rename", "edit", |_, _| println!("rename")),
    Entry::new("Copy link", "copy", |_, _| println!("copy")),
    Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
];
kit::title_bar("Oslo", None, &c)
    .child(menu::more("more", actions))
```
<!-- end -->

## Variants

A row shows its menu button under the pointer. A right click opens the same menu.

![A row called Oslo with a menu at the pointer](images/menu-row-light.png)

<!-- code: row -->
```rust
let actions = Rc::new(vec![
    Entry::new("Rename", "edit", |_, _| println!("rename")),
    Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
]);
let row = kit::row("oslo", &c)
    .child(kit::lines("Oslo", Some("Four days in May".into()), &c))
    .child(menu::button("oslo", actions.clone()));
let row = menu::on_right_click("oslo", kit::round_ends(row, true, true), actions);
kit::list(vec![row], kit::ROW_PAD, &c)
```
<!-- end -->

![A button that says Newest with an arrow, and the muted text 3 people](images/menu-choose-light.png)

<!-- code: choose -->
```rust
let orders = ["Newest", "Oldest"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
let people = ["Kim", "Alex", "Robin"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
div()
    .flex()
    .items_center()
    .gap(tokens::SPACE_16)
    .child(menu::select("order", "Newest", Rc::new(orders.into())))
    .child(menu::count(
        "people",
        "3 people".into(),
        "Who comes along".into(),
        people.into(),
        c.fg_muted,
    ))
```
<!-- end -->

![A page called Trips with an open filter menu. Only mine has a tick](images/menu-filter-light.png)

<!-- code: filter -->
```rust
let filters = vec![
    Entry::toggle("Only mine", true, |_, _| println!("changed")),
    Entry::toggle("With a hotel", false, |_, _| println!("changed")),
];
kit::title_bar("Trips", None, &c)
    .child(menu::filter("filter", filters))
```
<!-- end -->

`apart` starts a new part, with a line above it. In a menu where one choice always has a tick, `filter_on` says whether the
button is lit.

![An open menu: By name with a tick, By date, and Show past trips under a line](images/menu-parts-light.png)

<!-- code: parts -->
```rust
let by_date = false;
let view = vec![
    Entry::toggle("By name", !by_date, |_, _| println!("name")),
    Entry::toggle("By date", by_date, |_, _| println!("date")),
    Entry::toggle("Show past trips", false, |_, _| println!("past")).apart(),
];
kit::title_bar("Trips", None, &c)
    .child(menu::filter_on("view", by_date, view))
```
<!-- end -->

`kit::menu_item` shows the key of an action at its right, for a menu you build with gpui-kit.
`kit::menu_row` is its inside, for an item that adds something.

![A menu with Open and its key, and a red Delete with its key](images/menu-keys-light.png)

<!-- code: keys -->
```rust
let trip = Plain::new("trip").label("Trip").dropdown_menu(|menu, _, _| {
    menu.item(kit::menu_item("Open", "↩", false))
        .item(kit::menu_item("Delete", "⌫", true))
});
```
<!-- end -->

## Do and don't

- Do start each entry with a verb.
- Do give all entries an icon, or none.
- Don't make the right click the only way. Give the row a button too.
- Don't go past about ten entries.

## Accessibility

- Enter opens the menu, the arrow keys move, Enter chooses and Escape closes it.
- Call `Theme::sync_menus` each time your root is drawn, and the picked entry gets a line at its left while the keys are used.
- The button of a row shows only under the pointer. Give the page another way to these actions, such as a key.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `menu::more(id, entries)` | The rest of a page's actions, in its header. |
| `menu::button(key, entries)` | The last child of a `kit::row`. |
| `menu::button_on(key, on, entries)` | The same, which also shows while its row is `on`: the one the keys act on. |
| `menu::on_right_click(key, row, entries)` | `row` with the menu on a right click. |
| `menu::select(id, chosen, entries)` | A button that says what is chosen and opens the choices. |
| `menu::count(id, label, tip, entries, color)` | Muted text in a page's header that opens what it counts, such as the names behind "3 people". |
| `menu::filter(id, entries)` | The filters of a page, at the right of its search field. It stays lit while one is on. |
| `menu::filter_on(id, on, entries)` | The same for choices of which one always has the tick: `on` says whether they narrow or change what shows. |
| `menu::Entry` | One item of a menu and what it does. |
| `menu::Entry::new(label, icon, act)` | An item with a codicon before it, or none when `icon` is empty. |
| `menu::Entry::toggle(label, on, act)` | An item of a filter menu. |
| `.danger()` | Marks an item that deletes or drops something: it is red, under a line. |
| `.apart()` | Starts a new part of the menu, with a line above the item. |
| `kit::menu_item(label, key, danger)` | A menu entry with its key at the right. The menu's rows stand 28px apart. |
| `kit::menu_row(label, key, cx)` | What stands in a `menu_item`, for an item that adds something of its own. |
<!-- end -->
