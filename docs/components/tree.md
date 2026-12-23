---
title: Tree
group: Navigation
summary: Shows folders and what is in them.
names: [nav::tree]
related: [accordion, list-row, icon]
since: 0.1.0
---

## When to use

- For files, or other things that lie in each other over more than two levels.

## When not to use

- For two levels, use sections with rows. They need no clicks to open.

## Example

![Trips holds Oslo with two files, and Bergen. Old trips is faded](images/tree-example-light.png)

The state is gpui-kit's `TreeState`. Give the tree a height, since it scrolls by itself.

<!-- code: example -->
```rust
struct Files {
    tree: Entity<TreeState>,
}

impl Files {
    fn new(cx: &mut Context<Self>) -> Self {
        let oslo = TreeItem::new("oslo", "Oslo")
            .expanded(true)
            .child(TreeItem::new("list", "Packing list.md"))
            .child(TreeItem::new("map", "Map.pdf"));
        let trips = TreeItem::new("trips", "Trips")
            .expanded(true)
            .child(oslo)
            .child(TreeItem::new("bergen", "Bergen").folder(true));
        let old = TreeItem::new("old", "Old trips").folder(true).disabled(true);
        Self {
            tree: cx.new(|cx| TreeState::new(cx).items(vec![trips, old])),
        }
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let icon = |item: &TreeItem, open| match (item.is_folder(), open) {
            (true, true) => "folder-opened",
            (true, false) => "folder",
            _ => "file",
        };
        div().h(px(150.)).w(px(280.)).child(nav::tree(&self.tree, icon))
    }
}
```
<!-- end -->

## Do and don't

- Do keep which folders are open for the next time.
- Do put folders before files, or sort all of them by name.
- Don't go deeper than about five levels. The names run out of room.

## Accessibility

- The up and down arrows move. The right arrow opens a folder and the left one closes it.
- A screen reader says the name of each row.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `nav::tree(state, icon_of)` | A tree of rows with an icon each. The state is gpui-kit's: ↑ and ↓ move in it, ← and → close and open, and it tells the app what is chosen. `icon_of` gives the codicon of an item, with whether it is open. Give it a height. |
<!-- end -->
