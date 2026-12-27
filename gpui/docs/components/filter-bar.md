---
title: Filter bar
group: Controls
summary: Shows the filters of a list and changes them where they stand.
names: [FilterBar, Filter]
also: [query builder, active filters, applied filters]
related: [chip, search-menu, search-field]
since: 0.4.0
---

## Example

![Trip is Lofoten, Visby, in one capsule with a cross, then a plus and Clear](images/filter-bar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Search {
    not: bool,
    trips: Vec<&'static str>,
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let search = cx.weak_entity();
        let change = |change: fn(&mut Self, &'static str), with: &'static str| {
            let search = search.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = search.update(cx, |search, cx| {
                    change(search, with);
                    cx.notify();
                });
            }
        };
        let how = [("is", false), ("is not", true)].map(|(name, not)| {
            Entry::new(name, "", change(|s, with| s.not = with == "is not", name)).on(self.not == not)
        });
        let trips = ["Lofoten", "Copenhagen", "Visby"]
            .map(|trip| Entry::new(trip, "", change(Self::turn, trip)).on(self.trips.contains(&trip)));
        let none = change(|s, _| s.trips.clear(), "");
        let filter = Filter::new("by-trip", "Trip")
            .icon("hexagon")
            .how(if self.not { "is not" } else { "is" }, how.into())
            .values(self.trips.join(", "), trips.into())
            .on_remove(move |_, window, cx| none(window, cx));
        let all = change(|s, _| s.trips.clear(), "");
        let bar = FilterBar::new("filters", "Filters")
            .offer(vec![Entry::new("Trip", "hexagon", change(Self::turn, "Lofoten"))])
            .on_clear(move |_, window, cx| all(window, cx));
        if self.trips.is_empty() { bar } else { bar.filter(filter) }
    }
}

impl Search {
    fn turn(&mut self, trip: &'static str) {
        let n = self.trips.len();
        self.trips.retain(|other| *other != trip);
        if self.trips.len() == n {
            self.trips.push(trip);
        }
    }
}
```
<!-- end -->

</details>

## Variants

### In a box

Over a long list, `framed` sets the filters apart from the rows with a box.

![Two filters in a box, Trip is Lofoten and Status is Booked, with Clear at the right end](images/filter-bar-framed-light.png)

<details>
<summary>Code</summary>

<!-- code: framed -->
```rust
let trip = Filter::new("a-trip", "Trip").icon("hexagon").how("is", how());
let state = Filter::new("a-state", "Status").icon("mark-half").how("is", how());
FilterBar::new("framed", "Filters")
    .framed()
    .filter(trip.values("Lofoten", trips).on_remove(|_, _, _| println!("trip")))
    .filter(state.values("Booked", states).on_remove(|_, _, _| println!("status")))
    .on_clear(|_, _, _| println!("cleared"))
```
<!-- end -->

</details>

## States

### Choosing values

The values open a menu with a search field. It stays open, so that several can be ticked.

![The menu under the filter, with Lofoten ticked](images/filter-bar-values-light.png)

<details>
<summary>Code</summary>

<!-- code: values -->
```rust
let trips = ["Lofoten", "Copenhagen", "Visby"]
    .map(|trip| Entry::new(trip, "", move |_, _| println!("{trip}")).on(trip == "Lofoten"));
FilterBar::new("bar", "Filters")
    .filter(Filter::new("trip", "Trip").values("Lofoten", trips.into()))
```
<!-- end -->

</details>

## When to use

- Over a list that people narrow by several things at once

## When not to use

- For two or three filters that are always the same, use [chips](chip.md).
- To find a name, use a [search field](search-field.md).

## Do and don't

- Do take a filter away when its last value goes.
- Don't show an empty bar. Open the first filter from a button in the toolbar.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves into the bar, and then out of it. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves between the parts. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Opens a part or takes the filter away. |

## Accessibility

A screen reader says the whole filter at each part, such as "Trip is Lofoten".

## API

<details>
<summary>API</summary>

<!-- api -->
### FilterBar

The filters of a list in a row over it. Each can be changed or taken away where it stands, and a button adds another. Draw it while a filter is on. Tab goes in and out of it, and ← and → move between its parts.

| Name | What it does |
| --- | --- |
| `FilterBar::new(id, label)` | An empty row. `label` is what a screen reader calls it. |
| `.filter(filter)` | One more filter that is on. |
| `.offer(entries)` | What can still be filtered by, in the menu of a button after the filters. |
| `.on_clear(clear)` | Adds a button at the end that takes all filters away. |
| `.framed()` | Puts the row in a box of its own, so that it stands out from the list under it. |

### Filter

One filter of a `FilterBar`: what it looks at, how it compares and with which values.

| Name | What it does |
| --- | --- |
| `Filter::new(id, name)` | A filter by what is called `name`. |
| `.icon(name)` | A codicon before the name. |
| `.how(now, entries)` | How it compares now, such as "is not", and the menu with the other ways. |
| `.values(now, entries)` | The values it has now, as text, and all it can have. Its menu has a search field and check boxes. |
| `.on_remove(remove)` | Adds a button that takes the filter away. |
<!-- end -->

</details>
