---
title: Menu
group: Over the page
summary: Opens a list of actions, choices or filters at a button.
names: [menu::more, menu::button, menu::button_on, menu::RowMenu, menu::on_right_click, menu::select, menu::count, menu::filter, menu::filter_on, menu::Entry, kit::menu_item, kit::menu_row]
also: [dropdown, action menu, action list, context menu, right-click]
related: [button, select, list-row, search-field]
since: 0.1.0
---

## Example

![A page called Oslo with an open menu: Rename and Copy link with their keys at the right, and a red Delete under a line](images/menu-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let actions = vec![
    Entry::new("Rename", "edit", |_, _| println!("rename")).keys("f2"),
    Entry::new("Copy link", "copy", |_, _| println!("copy")).keys("secondary-shift-c"),
    Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
];
kit::title_bar("Oslo", None, &c)
    .child(menu::more("more", actions))
```
<!-- end -->

</details>

## Variants

### On a row

For the actions of one row, `menu::button` shows on the row, and `menu::on_right_click` opens the same menu at the pointer.

![A row called Oslo with a menu at the pointer](images/menu-row-light.png)

<details>
<summary>Code</summary>

<!-- code: row -->
```rust
let actions = Rc::new(vec![
    Entry::new("Rename", "edit", |_, _| println!("rename")),
    Entry::new("Delete", "trash", |_, _| println!("ask first")).danger(),
]);
let row = kit::row("oslo", &c)
    .child(kit::lines("Oslo", Some("Four days in May".into()), &c))
    .child(menu::button("oslo", actions.clone()).of("Oslo"));
let row = menu::on_right_click("oslo", kit::round_ends(row, true, true), actions);
kit::list(vec![row], kit::ROW_PAD, &c)
```
<!-- end -->

</details>

### To choose one

For the order of a list, `menu::select` shows what is chosen and puts a tick at it.

![A button that says Newest, with Newest and Oldest under it. Newest has a tick](images/menu-choose-light.png)

<details>
<summary>Code</summary>

<!-- code: choose -->
```rust
let orders = ["Newest", "Oldest"].map(|name| Entry::new(name, "", move |_, _| println!("{name}")));
menu::select("order", "Newest", Rc::new(orders.into()))
```
<!-- end -->

</details>

### To filter

For filters, `menu::filter` takes entries made with `toggle`. Each can be on by itself, and `group` puts a name over some.

![A page called Trips with an open filter menu. Only mine and With a hotel stand under the name Show, and Newest first under Order](images/menu-filter-light.png)

<details>
<summary>Code</summary>

<!-- code: filter -->
```rust
let filters = vec![
    Entry::toggle("Only mine", true, |_, _| println!("changed")).group("Show"),
    Entry::toggle("With a hotel", false, |_, _| println!("changed")),
    Entry::toggle("Newest first", true, |_, _| println!("changed")).group("Order"),
];
kit::title_bar("Trips", None, &c)
    .child(menu::filter("filter", filters))
```
<!-- end -->

</details>

## When to use

- For a page or row's less used actions
- For a list's order or filters

## When not to use

- For the most used action, use a [button](button.md).
- For a value in a form, use a [select](select.md).
- For text or controls, use a [popover](popover.md).

## Do and don't

- Do start an action with a verb.
- Do put `danger` last.
- Do bind what `keys` shows.
- Don't make the right click the only way.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Opens the menu, and picks the entry. |
| <kbd>Shift</kbd> <kbd>F10</kbd> | Opens the right click menu of a row. |
| <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>Home</kbd>, <kbd>End</kbd> | Moves in the menu. |
| <kbd>A</kbd> to <kbd>Z</kbd> | Moves to an entry with that letter. |
| <kbd>Tab</kbd>, <kbd>Escape</kbd> | Closes it. |

## Accessibility

- Call `Theme::sync_menus` as your root is drawn, or the picked entry is not marked for the keys.
- Name the button of a row with `of`, so that it says "More for Oslo".

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `menu::more(id, entries)` | The rest of a page's actions, in its header. |
| `menu::button(key, entries)` | The last child of a `kit::row`, which gives its name with `RowMenu::of`. It shows while the pointer is on the row, and while the button has the focus or its menu is open. |
| `menu::button_on(key, on, entries)` | The same, which also shows while its row is `on`: the one the keys act on. |
| `menu::on_right_click(key, row, entries)` | `row` with the menu on a right click. |
| `menu::select(id, chosen, entries)` | A button that says what is chosen and opens the choices. The one called `chosen` has a tick. Where its name is cut, it shows in full in a tooltip. |
| `menu::count(id, label, tip, entries, color)` | Muted text in a page's header that opens what it counts, such as the names behind "3 people". |
| `menu::filter(id, entries)` | The filters of a page, at the right of its search field. It stays highlighted while one is on. |
| `menu::filter_on(id, on, entries)` | The same for choices of which one always has the tick: `on` says whether they narrow or change what shows. |
| `kit::menu_item(label, key, danger)` | An entry for a gpui-kit menu, with its key at the right as you write it. The menu's rows are spaced 28px apart. `menu::Entry` writes the keys as the system does. |
| `kit::menu_row(label, key, cx)` | The content of a `menu_item`, for an item that adds something of its own. |

### menu::RowMenu

The menu button of a row, from `button` or `button_on`.

| Name | What it does |
| --- | --- |
| `.of(name)` | The name of the row. The tooltip and a screen reader then say "More for Oslo", which tells the buttons of a list apart. |

### menu::Entry

One item of a menu and what it does.

| Name | What it does |
| --- | --- |
| `menu::Entry::new(label, icon, act)` | An item with a codicon before it, or none when `icon` is empty. |
| `menu::Entry::toggle(label, on, act)` | An item of a filter menu. |
| `.danger()` | Marks an item that deletes or drops something: it is red, under a line. |
| `.apart()` | Starts a new part of the menu, with a line above the item. |
| `.group(name)` | Starts a new part as `apart` does, with its name above the item. |
| `.keys(keys)` | The keys that do the same, such as "secondary-c", as `kbd` takes them. They show at the right; bind them in the app. |
<!-- end -->

</details>
