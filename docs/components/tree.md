---
title: Tree
group: Navigation
summary: Shows folders and what is in them.
names: [nav::tree]
also: [tree view, file tree, outline]
related: [accordion, list-row, icon]
since: 0.1.0
---

## Example

![Trips holds Oslo with two files, and Bergen](images/tree-example-light.png)

<details>
<summary>Code</summary>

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
        Self {
            tree: cx.new(|cx| TreeState::new(cx).items(vec![trips])),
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
        div().h(px(120.)).w(px(280.)).child(nav::tree(&self.tree, icon))
    }
}
```
<!-- end -->

</details>

## States

![A folder called Trips, and a faded one called Old trips](images/tree-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
let trips = TreeItem::new("trips", "Trips").folder(true);
let old = TreeItem::new("old", "Old trips").folder(true).disabled(true);
TreeState::new(cx).items(vec![trips, old])
```
<!-- end -->

</details>

## When to use

- For folders and files over more than two levels

## When not to use

- Sections with rows, for two levels

## Do and don't

- Do give the tree a height.
- Do remember which folders are open.

## Keyboard

The up and down arrows move. Right opens a folder and left closes it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `nav::tree(state, icon_of)` | A tree of rows with an icon each. The state is gpui-kit's: ↑ and ↓ move in it, ← and → close and open, and it tells the app what is chosen. `icon_of` gives the codicon of an item, with whether it is open. Give it a height. |
<!-- end -->

</details>
