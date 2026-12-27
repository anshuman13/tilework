---
title: Search menu
group: Over the page
summary: Finds one or several of many entries by typing.
names: [SearchMenu]
also: [picker, filterable menu, searchable dropdown, select panel]
related: [menu, combobox, property-chip, filter-bar]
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

With `several`, each entry has a check box and the menu stays open. A box that is off shows only while the pointer or the keys are on its entry.

![Three trips, two of them with a ticked box](images/search-menu-several-light.png)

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

### Nested

With `nested`, an entry made with `Entry::within` opens its entries in a second menu at the side, each with a check box.

![A menu with State and Place, and at its side the three states with their counts. Booked is ticked](images/search-menu-nested-light.png)

<details>
<summary>Code</summary>

<!-- code: nested -->
```rust
struct Filters {
    on: Vec<&'static str>,
}

impl Render for Filters {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let value = |name: &'static str, trips: &'static str| {
            let filters = cx.weak_entity();
            let turn = move |_: &mut Window, cx: &mut App| {
                let _ = filters.update(cx, |filters, cx| {
                    filters.turn(name);
                    cx.notify();
                });
            };
            Entry::new(name, "", turn).on(self.on.contains(&name)).note(trips)
        };
        let states = vec![
            value("Waiting", "2 trips").mark("mark-empty", c.fg_muted),
            value("Under way", "1 trip").mark("mark-half", c.mark_going),
            value("Booked", "3 trips").mark("mark-done", c.mark_done),
        ];
        let places = vec![value("Lofoten", "4 trips"), value("Copenhagen", "2 trips")];
        let filters = vec![
            Entry::within("State", states).icon("mark-half"),
            Entry::within("Place", places).icon("hexagon"),
        ];
        SearchMenu::new("filters", Button::new("open", "Filter"), filters)
            .placeholder("Add a filter")
            .keys("f")
            .nested()
    }
}

impl Filters {
    fn turn(&mut self, name: &'static str) {
        let n = self.on.len();
        self.on.retain(|other| *other != name);
        if self.on.len() == n {
            self.on.push(name);
        }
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
| <kbd>→</kbd>, <kbd>Enter</kbd> | Opens the menu at the side of an entry. |
| <kbd>←</kbd> | Goes back from the menu at the side while its field is empty. |
| <kbd>Esc</kbd> | Empties the field, then closes the menu at the side, and then the menu. |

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
| `SearchMenu::new(id, trigger, entries)` | A menu at `trigger`. An entry that has others within it shows them under its name, or at its side with `nested`. |
| `.placeholder(text)` | What the field says before anything is typed, such as "Find a project". |
| `.keys(keys)` | The keys that open it, such as "f", as `kbd` takes them. They show at the right of the field; bind them in the app, with `open`. |
| `.several()` | Several can be on together: each entry has a check box, and the menu stays open after a pick. The box of one that is off shows only while the pointer or the keys are on the entry. |
| `.nested()` | An entry made with `Entry::within` opens its entries in a second menu at its side, when the pointer is on it, with → or with Enter. That one has a search field of its own, and check boxes that keep it open. ← or Escape goes back. |
| `.anchor(anchor)` | The corner of the menu that stands at the button. At first it is the top left, so the menu opens under the button. |
| `.open(open)` | Opens and closes it from the app, such as with a key. Keep the value up to date with `on_open_change`. |
| `.on_open_change(change)` | Runs when the user opens or closes it, also by picking an entry, with whether it is open now. |
<!-- end -->

</details>
