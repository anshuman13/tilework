---
title: Sidebar
group: Navigation
summary: Lists the pages of an app at the left of its window.
names: [Sidebar, SideItem]
also: [nested nav, side nav, nav list, navigation drawer, navigation rail, navigation menu]
related: [document-tabs, tree, split, page]
since: 0.2.0
---

## Example

![A sidebar with Trips chosen, Map, a group Money with Bills and Budget, and Settings at the foot](images/sidebar-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Pages {
    at: &'static str,
}

impl Render for Pages {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let item = |name: &'static str, icon| {
            SideItem::new(name, name)
                .icon(icon)
                .on(self.at == name)
                .on_click(cx.listener(move |pages, _, _, cx| {
                    pages.at = name;
                    cx.notify();
                }))
        };
        let side = Sidebar::new("pages", "Pages")
            .width(px(160.))
            .group("", [item("Trips", "calendar"), item("Map", "globe")])
            .group("Money", [item("Bills", "credit-card"), item("Budget", "graph")])
            .foot(
                SideItem::new("settings", "Settings")
                    .icon("settings-gear")
                    .on_click(|_, _, _| println!("settings")),
            );
        div()
            .flex()
            .h(px(280.))
            .border_1()
            .border_color(c.border)
            .bg(c.surf_bg)
            .child(side)
            .child(div().p(tokens::SPACE_24).child(self.at))
    }
}
```
<!-- end -->

</details>

## Variants

### Pages inside a page

Use `within` for one level more, such as the projects of a board. Give them to the open page only when the list gets long.

![Trips with Lofoten and Visby under it, beside a line. Visby is chosen](images/sidebar-within-light.png)

<details>
<summary>Code</summary>

<!-- code: within -->
```rust
let trips = ["Lofoten", "Visby"].map(|name| SideItem::new(name, name).icon("hexagon").on(name == "Visby"));
let side = Sidebar::new("deep", "Pages").group(
    "",
    [
        SideItem::new("deep-trips", "Trips").icon("calendar").within(trips),
        SideItem::new("deep-map", "Map").icon("globe"),
    ],
);
```
<!-- end -->

</details>

### Groups that close

With more than about 20 rows, `folds` closes the groups except the one in use.

![Two countries, of which Norway is open with Bergen chosen](images/sidebar-folds-light.png)

<details>
<summary>Code</summary>

<!-- code: folds -->
```rust
let items = |names: [&'static str; 3], on: &str| names.map(|name| SideItem::new(name, name).on(name == on));
let side = Sidebar::new("places", "Places")
    .folds()
    .group("Norway", items(["Oslo", "Bergen", "Tromsø"], "Bergen"))
    .group("Sweden", items(["Stockholm", "Gothenburg", "Malmö"], ""));
```
<!-- end -->

</details>

### Icons only

When the page needs the room, `narrow` leaves only the icons and shows each name in a tooltip.

![Three icons under each other, the first chosen](images/sidebar-narrow-light.png)

<details>
<summary>Code</summary>

<!-- code: narrow -->
```rust
let side = Sidebar::new("slim", "Pages").narrow(true).group(
    "",
    [
        SideItem::new("slim-trips", "Trips").icon("calendar").on(true),
        SideItem::new("slim-map", "Map").icon("globe"),
        SideItem::new("slim-bills", "Bills").icon("credit-card"),
    ],
);
```
<!-- end -->

</details>

## When to use

- For the main pages of an app, when there are more than three

## When not to use

- For the parts of one page, use [tabs](tabs.md).
- For folders inside each other, use a [tree](tree.md).

## Do and don't

- Do name a page as its title does.
- Do count only what waits for the user.
- Don't put actions between the pages.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the open page in the list. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves over the rows, and shows a name that is cut. |
| <kbd>Enter</kbd> | Opens the page or the group. |

## Accessibility

Give the list a name, such as "Pages". A screen reader finds it by that.

## API

<details>
<summary>API</summary>

<!-- api -->
### Sidebar

The pages of an app in a list at the left of its window, in groups. Tab enters it at the page that shows, the arrow keys move over the rows and Enter opens one. When another page shows, its group opens and its row scrolls into view.

| Name | What it does |
| --- | --- |
| `Sidebar::new(id, label)` | An empty list. `label` is what a screen reader calls it. |
| `.group(title, items)` | Rows under a heading. An empty title leaves the heading out. |
| `.head(el)` | What stays over the rows, such as the app's name and a search field. |
| `.foot(el)` | What stays under the rows, such as the account and Settings. |
| `.folds()` | The groups open and close at their heading, and start closed but for the one with the page that shows. For more than about 20 rows. |
| `.narrow(narrow)` | Only the icons, with the text in a tooltip under the pointer and on the focus from the keyboard. Head and foot are left out. |
| `.width(width)` | Wider or narrower than 240px. In a `split` it is `relative(1.)`. |
| `.track_scroll(scroll)` | The scroll of its rows, for an app that moves it. |

### SideItem

A row of a `Sidebar`, which can also be used alone in its foot. A name that is cut shows in full in a tooltip, under the pointer and on the focus from the keyboard.

| Name | What it does |
| --- | --- |
| `SideItem::new(id, label)` | A row with this text. Its id is its own in the whole window. |
| `.icon(name)` | A codicon before the text. Give all rows of a group one, or none. |
| `.count(n)` | How many things wait there. 0 shows nothing. A screen reader says it after the text. |
| `.on(on)` | Whether this is the page that shows. |
| `.within(items)` | The pages inside this one, in a list under it with a line at their left. Leave them out of a page that does not show, if the list gets long. They have no pages of their own. |
| `.on_click(click)` | What a press does: open the page. |
<!-- end -->

</details>
