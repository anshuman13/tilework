---
title: Sidebar
group: Navigation
summary: The pages of an app in a list at the left of its window.
names: [Sidebar, SideItem]
related: [document-tabs, tree, split, page]
since: 0.2.0
---

## When to use

- For the main pages of an app, when there are more than three.
- In every window that is wide enough. It shows where you are and what else there is.

## When not to use

- For the parts of one page. Those are tabs.
- For folders in folders. That is a tree, which can stand in the sidebar.

## Example

![A sidebar with Trips chosen, Map, a group Money with Bills and Budget, and Settings at the foot](images/sidebar-example-light.png)

<!-- code: example -->
```rust
struct Pages {
    at: &'static str,
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let item = |id: &'static str, label, icon| {
            SideItem::new(id, label)
                .icon(icon)
                .on(self.at == id)
                .on_click(cx.listener(move |pages, _, _, cx| {
                    pages.at = id;
                    cx.notify();
                }))
        };
        let side = Sidebar::new("pages", "Pages")
            .head(kit::section("Travel", &c).px(tokens::SPACE_8))
            .group("", [item("trips", "Trips", "calendar"), item("map", "Map", "globe")])
            .group(
                "Money",
                [
                    item("bills", "Bills", "credit-card").count(3),
                    item("budget", "Budget", "graph"),
                ],
            )
            .foot(
                SideItem::new("settings", "Settings")
                    .icon("settings-gear")
                    .on_click(|_, _, _| println!("settings")),
            );
        div()
            .flex()
            .h(px(340.))
            .child(side)
            .child(div().p(tokens::SPACE_24).child(format!("The page {}", self.at)))
    }
}
```
<!-- end -->

## Variants

With more than about 20 rows, `folds` lets people open and close a group at its heading. At first only
the group with the chosen page is open.

![Three countries, of which Norway is open with Bergen chosen](images/sidebar-folds-light.png)

<!-- code: folds -->
```rust
let items = |names: [&'static str; 3], on: &str| names.map(|name| SideItem::new(name, name).on(name == on));
let side = Sidebar::new("places", "Places")
    .folds()
    .group("Norway", items(["Oslo", "Bergen", "Tromsø"], "Bergen"))
    .group("Sweden", items(["Stockholm", "Gothenburg", "Malmö"], ""))
    .group("Denmark", items(["Copenhagen", "Aarhus", "Odense"], ""));
```
<!-- end -->

`narrow` leaves only the icons, each with its name in a tooltip. Use it when the window gets small, or
when the user asks for more room.

![Three icons under each other, the first chosen](images/sidebar-narrow-light.png)

<!-- code: narrow -->
```rust
let side = Sidebar::new("slim", "Pages")
    .narrow(true)
    .group(
        "Plan",
        [
            SideItem::new("slim-trips", "Trips").icon("calendar").on(true),
            SideItem::new("slim-map", "Map").icon("globe"),
        ],
    )
    .group("Money", [SideItem::new("slim-bills", "Bills").icon("credit-card")]);
```
<!-- end -->

## Do and don't

- Do name a page with one or two words, the same as its title.
- Do put the pages people use most at the top, and Settings at the foot.
- Do show a count only for things that wait for the user.
- Don't put actions between the pages. A button for something new goes in the head.
- Don't change the order of the rows by yourself. People find a page by its place.

## Accessibility

- It is read as navigation with the name you give it, and each row says whether it is chosen.
- Tab enters the list. The arrow keys move over the rows and Enter opens one.
- In a narrow sidebar the name of each row is still read out.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Sidebar` | The pages of an app in a list at the left of its window, in groups. The arrow keys move over the rows and Enter opens one. |
| `Sidebar::new(id, label)` | An empty list. `label` is what a screen reader calls it. |
| `.group(title, items)` | Rows under a heading. Rows with an empty heading stand without one. |
| `.head(el)` | What stays over the rows, such as the app's name and a search field. |
| `.foot(el)` | What stays under the rows, such as the account and Settings. |
| `.folds()` | The groups open and close at their heading, and start closed but for the one with the page that shows. For more than about 20 rows. |
| `.narrow(narrow)` | Only the icons, with the text in a tooltip. Head and foot are left out. |
| `.width(width)` | Wider or narrower than 240px. In a `split` it is `relative(1.)`. |
| `.track_scroll(scroll)` | The scroll of its rows, for an app that moves it. |
| `SideItem` | A row of a `Sidebar`, which also stands alone in its foot. |
| `SideItem::new(id, label)` | A row with this text. Its id is its own in the whole window. |
| `.icon(name)` | A codicon before the text. Give all rows of a group one, or none. |
| `.count(n)` | How many things wait there. 0 shows nothing. |
| `.on(on)` | Whether this is the page that shows. |
| `.on_click(click)` | What a press does: open the page. |
<!-- end -->
