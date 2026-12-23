---
title: Finding
group: Patterns
summary: How search and filters work together on one list.
also: [search, filter, sort, query, facet]
related: [search-field, chip, menu, pagination, load-more, long-list]
since: 0.2.0
---

## How it works

![A search field, chips for two cities, the count 4 hotels, and four rows](images/finding-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
const HOTELS: [(&str, &str); 4] = [
    ("Harbour House", "Bergen"),
    ("Old Mill", "Oslo"),
    ("Station Hotel", "Oslo"),
    ("The Lantern", "Bergen"),
];

struct Hotels {
    words: Entity<InputState>,
    city: Option<&'static str>,
}

impl Hotels {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a hotel by name"));
        cx.subscribe(&words, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { words, city: None }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.city = None;
        self.words.update(cx, |words, cx| words.set_value("", window, cx));
        cx.notify();
    }
}

impl Render for Hotels {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value().trim().to_lowercase();
        let found: Vec<_> = HOTELS
            .iter()
            .filter(|(name, city)| name.to_lowercase().contains(&words) && self.city.is_none_or(|only| only == *city))
            .collect();
        let chips = ["Oslo", "Bergen"].map(|city| {
            let on = self.city == Some(city);
            kit::chip(city, city, on, &c).on_click(cx.listener(move |hotels, _, _, cx| {
                hotels.city = (!on).then_some(city);
                cx.notify();
            }))
        });
        let count = match found.len() {
            1 => "1 hotel".to_owned(),
            n => format!("{n} hotels"),
        };
        let rows = found.iter().map(|(name, city)| {
            let row = kit::row(*name, &c)
                .aria_label(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::end(*city, c.fg_muted))
                .on_click(move |_, _, _| println!("open {name}"));
            kit::stop(row, &c, cx).into_any_element()
        });
        let list = if found.is_empty() {
            let clear = cx.listener(|hotels, _, window, cx| hotels.clear(window, cx));
            kit::empty("No hotel fits", &c).child(
                div()
                    .flex()
                    .justify_center()
                    .pb(tokens::SPACE_16)
                    .child(Button::new("clear", "Clear search and filters").on_click(clear)),
            )
        } else {
            kit::list(rows.collect(), kit::ROW_PAD, &c)
        };
        // The down arrow goes from the search to the first hotel.
        keys::over(div(), "Hotels", None)
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .child(kit::search(&self.words, &c))
            .child(div().flex().gap(tokens::SPACE_8).children(chips))
            .child(kit::group(
                kit::section(count.clone(), &c).child(kit::tell("count", count)),
                list,
            ))
    }
}
```
<!-- end -->

</details>

- **Narrow the list as the user types.** Say what the search looks in.
- **Show how many there are,** and which filters are on.
- **Offer to clear it all** when nothing fits.

### Nothing fits

![The search says Castle. A card says No hotel fits, with a button that clears the search and filters](images/finding-none-light.png)

## When to use

- When a list can grow past about 20 rows
- `kit::chip` for up to five filters, `menu::filter` for more

## When not to use

- A good order, for a short list
- A table that sorts, to compare numbers

## Do and don't

- Do go back to the first page when a filter changes.
- Do keep the search when the user opens a row and comes back.
- Don't load more rows by scrolling alone.

## Accessibility

- Bind `keys::find` to ⌘F or Ctrl+F.
- `keys::over` makes rows with `kit::stop` one Tab stop, with the arrow keys inside.
- Name each row with `aria_label`, and have the count read out with `kit::tell`.
