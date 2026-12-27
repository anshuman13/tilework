---
title: Search menu
group: Over the page
summary: Finds one or several of many entries by typing.
names: [SearchMenu]
also: [picker, filterable menu, searchable dropdown, select panel]
related: [menu, combobox, property-chip]
since: 0.4.0
---

## Example

![A menu under the button Lofoten, with a search field and four trips. Lofoten has a tick](images/search-menu-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trip {
    at: &'static str,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = ["Lofoten", "Copenhagen", "Visby", "Tallinn"].map(|name| {
            let trip = cx.weak_entity();
            let pick = move |_: &mut Window, cx: &mut App| {
                let _ = trip.update(cx, |trip, _| trip.at = name);
            };
            Entry::new(name, "hexagon", pick).on(self.at == name)
        });
        SearchMenu::new("trip", Button::new("open", self.at), entries.into()).placeholder("Find a trip")
    }
}
```
<!-- end -->

</details>

## Variants

### Several at once

With `several`, each entry has a check box and the menu stays open.

![Three trips with check boxes, two of them ticked](images/search-menu-several-light.png)

<details>
<summary>Code</summary>

<!-- code: several -->
```rust
struct Trips {
    on: [bool; 3],
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = ["Lofoten", "Copenhagen", "Visby"].into_iter().enumerate();
        let entries = names.map(|(i, name)| {
            let trips = cx.weak_entity();
            let turn = move |_: &mut Window, cx: &mut App| {
                let _ = trips.update(cx, |trips, cx| {
                    trips.on[i] = !trips.on[i];
                    cx.notify();
                });
            };
            Entry::new(name, "", turn).on(self.on[i])
        });
        SearchMenu::new("trips", Button::new("open", "Trips"), entries.collect()).several()
    }
}
```
<!-- end -->

</details>

## When to use

- To pick from more than about eight entries where the pick works at once

## When not to use

- For fewer entries, use a [menu](menu.md).
- In a form, use a [combobox](combobox.md).

## Do and don't

- Do say in the field what is looked for, such as "Find a trip".
- Don't put actions and values in one menu.

## Keyboard

| Key | What it does |
| --- | --- |
| Letters | Narrows the entries. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves over the entries. |
| <kbd>Enter</kbd> | Picks the entry. |
| <kbd>Esc</kbd> | Empties the field, and then closes the menu. |

## Accessibility

A screen reader says how many entries fit while someone types, and which are chosen.

## API

<details>
<summary>API</summary>

<!-- api -->
### SearchMenu

A menu with a search field over its entries, which opens at a `Button`, a `Prop` or an `IconButton`. Typing narrows the entries, the arrow keys move over them and Enter picks one.

| Name | What it does |
| --- | --- |
| `SearchMenu::new(id, trigger, entries)` | A menu at `trigger`. An entry that has others within it shows them under its name. |
| `.placeholder(text)` | What the field says before anything is typed, such as "Find a project". |
| `.several()` | Several can be on together: each entry has a check box, and the menu stays open after a pick. |
<!-- end -->

</details>
