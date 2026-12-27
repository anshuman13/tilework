---
title: Menu
group: Over the page
summary: Opens a list of actions, choices or filters at a button.
names: [menu::more, menu::button, menu::button_on, menu::RowMenu, menu::on_right_click, menu::select, menu::count, menu::filter, menu::filter_on, menu::Entry, kit::menu_item, kit::menu_row, menu::choose, menu::Choose, menu::more_small, menu::icon, menu::fill]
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

`menu::choose` shows the entry that is on, with its `mark` and a tick. `menu::select` takes the name instead.

![A button that says Booked with a half filled mark, and its menu: Planned, Booked with Today and a tick, and Done](images/menu-choose-light.png)

<details>
<summary>Code</summary>

<!-- code: choose -->
```rust
let states = vec![
    Entry::new("Planned", "", |_, _| println!("planned")).mark("mark-empty", c.fg_muted),
    Entry::new("Booked", "", |_, _| println!("booked"))
        .mark("mark-half", c.accent)
        .note("Today")
        .on(true),
    Entry::new("Done", "", |_, _| println!("done")).mark("mark-done", c.ok),
];
menu::choose("state", states)
```
<!-- end -->

</details>

### Looks

`round` is for a page header, `quiet` for a line of text, `width` for the value of a field, and `wide` for a small panel.

![Five buttons: Oslo in a capsule, Every trip as muted text, Oslo as a value without an edge, a low Oslo, and Later](images/menu-looks-light.png)

<details>
<summary>Code</summary>

<!-- code: looks -->
```rust
let trips = |chosen: bool| {
    vec![
        Entry::new("Every trip", "", |_, _| println!("every")).on(!chosen),
        Entry::new("Oslo", "", |_, _| println!("oslo"))
            .mark("hexagon-half", c.accent)
            .on(chosen),
    ]
};
let looks = div()
    .flex()
    .flex_wrap()
    .items_center()
    .gap(tokens::SPACE_12)
    .child(menu::choose("round", trips(true)).round())
    .child(menu::choose("quiet", trips(false)).quiet())
    .child(menu::choose("value", trips(true)).width(px(100.)))
    .child(menu::choose("wide", trips(true)).wide(px(120.)))
    .child(menu::choose("later", vec![Entry::new("Tomorrow", "", |_, _| println!("ok"))]).none("Later"));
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
| `menu::choose(id, entries)` | A button that shows the entry that is on, with its mark, and opens the entries. `select` is the same for a name that you have already. |
| `menu::more_small(id, entries)` | The same as `more`, small, for the end of a line of text or the head of a picture. |
| `menu::icon(id, icon, name, entries)` | A button with only an icon that opens a menu, such as the ways to add something. Its name is its tooltip. |
| `menu::fill(menu, entries, window, cx)` | Fills a menu of gpui-kit with entries, for a button of your own that opens one. |

### menu::RowMenu

The menu button of a row, from `button` or `button_on`.

| Name | What it does |
| --- | --- |
| `.of(name)` | The name of the row. The tooltip and a screen reader then say "More for Oslo", which tells the buttons of a list apart. |
| `.in_place_of(el)` | What stands in its place until it shows, such as when the row was changed. |

### menu::Entry

One item of a menu and what it does.

| Name | What it does |
| --- | --- |
| `menu::Entry::new(label, icon, act)` | An item with a codicon before it, or none when `icon` is empty. |
| `menu::Entry::toggle(label, on, act)` | An item of a filter menu. |
| `menu::Entry::within(label, entries)` | An item that opens more items at its side. |
| `.icon(icon)` | A codicon before it, such as for one made with `within`. |
| `.on(on)` | The one of its menu that is chosen has a tick. |
| `.mark(icon, color)` | An icon in a colour of its own that says what the item is, such as the state it stands for. |
| `.note(text)` | Muted text at the right, such as when it was used last. |
| `.about(text)` | Muted text under the label that says what the item is for. |
| `.disabled(disabled)` | Cannot be picked now. Say why in its `note` where that is not plain. |
| `.run(window, cx)` | Does what the item does, for a button beside the menu that repeats it. |
| `.danger()` | Marks an item that deletes or drops something: it is red, under a line. |
| `.apart()` | Starts a new part of the menu, with a line above the item. |
| `.group(name)` | Starts a new part as `apart` does, with its name above the item. |
| `.keys(keys)` | The keys that do the same, such as "secondary-c", as `kbd` takes them. They show at the right; bind them in the app. |

### menu::Choose

A button that shows which of its entries is on and opens them, made with `choose`.

| Name | What it does |
| --- | --- |
| `.none(text)` | What it says while no entry is on, such as "Later" or "Add to a trip". |
| `.round()` | Round ends, for what narrows a page, in its header. It is muted while the entry that is on has no mark, as one that shows everything. |
| `.quiet()` | Muted text without an edge, for a line of text. |
| `.tall()` | As high as a small search field, to stand beside one. |
| `.width(width)` | The value of a field in a column of this width, without an edge. Its menu is as wide. |
| `.wide(width)` | As wide as this and low, with its arrow at the right, for a list of settings in a small panel. |
<!-- end -->

</details>
