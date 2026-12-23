---
title: Finding
group: Patterns
summary: How search, filters and page numbers work together on one list.
related: [search-field, chip, menu, pagination, load-more, long-list]
since: 0.2.0
---

## When to use

- When a list can grow past about 20 rows.

## When not to use

- For a short list, a good order is enough.
- To compare numbers, use a table that sorts.

## How it works

![A search field, chips for three cities, the count 9 hotels, four rows, and page numbers](images/finding-example-light.png)

<!-- code: example -->
```rust
const PAGE: usize = 4;
const HOTELS: [(&str, &str); 9] = [
    ("Harbour House", "Bergen"),
    ("Old Mill", "Oslo"),
    ("Station Hotel", "Oslo"),
    ("North Light", "Tromsø"),
    ("The Lantern", "Bergen"),
    ("River Inn", "Trondheim"),
    ("Garden Rooms", "Oslo"),
    ("Fjord View", "Bergen"),
    ("The Attic", "Trondheim"),
];

struct Hotels {
    words: Entity<InputState>,
    city: Option<&'static str>,
    page: usize,
}

impl Hotels {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a hotel by name"));
        cx.subscribe(&words, |hotels, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                // Another list starts at its first page.
                hotels.page = 0;
                cx.notify();
            }
        })
        .detach();
        Self {
            words,
            city: None,
            page: 0,
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.city = None;
        self.page = 0;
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
        let chips = ["Oslo", "Bergen", "Trondheim"].map(|city| {
            let on = self.city == Some(city);
            kit::chip(city, city, on, &c).on_click(cx.listener(move |hotels, _, _, cx| {
                hotels.city = (!on).then_some(city);
                hotels.page = 0;
                cx.notify();
            }))
        });
        let count = match found.len() {
            1 => "1 hotel".to_owned(),
            n => format!("{n} hotels"),
        };
        let rows = found.iter().skip(self.page * PAGE).take(PAGE).map(|(name, city)| {
            kit::row(*name, &c)
                .aria_label(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::end(*city, c.fg_muted))
                .into_any_element()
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
        let pages = found.len().div_ceil(PAGE);
        let turn = cx.listener(|hotels, page, _, cx| {
            hotels.page = *page;
            cx.notify();
        });
        let foot = (pages > 1).then(|| {
            div()
                .flex()
                .justify_center()
                .child(Pagination::new("pages", self.page, pages).on_pick(turn))
        });
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_12)
            .child(kit::search(&self.words, &c))
            .child(div().flex().gap(tokens::SPACE_8).children(chips))
            .child(kit::group(kit::section(count, &c), list))
            .children(foot)
    }
}
```
<!-- end -->

From top to bottom: search, filters, how many there are, the rows, the pages.

### Search

It narrows the list while the user types. Say what it looks in: "Find a hotel by name". When a server answers, wait 200 ms after
the last key and keep the old rows until then.

### Filters

| How many | Component |
| --- | --- |
| up to 5 that are used often | `kit::chip` in a row |
| more, or used less | `menu::filter` beside the search field, highlighted while one is on |
| many with values, such as a price | a panel with `Modal::side` |

Filters of one kind widen the list, and different kinds narrow it.

### Nothing matches

![The search holds a z. A card says No hotel fits, with a button that clears the search and filters](images/finding-none-light.png)

### Long lists

| List | Component |
| --- | --- |
| Read from the top, such as news | `nav::load_more` |
| Looked through, where people want to come back to a place | `Pagination`, 25 rows a page |
| All of it is on the device | `in_view::LongList`, which draws only the rows in view |
| A group on a page of many | the first 5 to 7 rows, then `kit::show_all` |

If people work in the list all day, let them choose how many rows, with `menu::select`.

## Do and don't

- Do go back to the first page when the search or a filter changes.
- Do keep the search and page when the user opens a row and comes back.
- Do show the count.
- Don't load more rows by scrolling alone.
- Don't hide that a filter is on.

## Accessibility

- Bind `keys::find` to ⌘F or Ctrl+F.
- `keys::over` moves over the rows with the arrow keys.
- Name each row with `aria_label`.
