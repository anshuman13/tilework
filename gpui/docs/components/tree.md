---
title: Tree
group: Navigation
summary: Shows folders and what is in them.
names: [nav::tree, nav::Tree]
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
        let tree = nav::tree(&self.tree, icon).label("Files");
        div().h(px(120.)).w(px(280.)).child(tree)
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

- Do give the tree a height and a `label`.
- Do remember which folders are open.

## Keyboard

Tab stops at the tree once. The up and down arrows, Home and End move, and typed letters find a name. Right opens a folder and left closes it.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `nav::tree(state, icon_of)` | A tree of rows with an icon each. The state is gpui-kit's, and it tells the app what is chosen. Tab stops at it once. ↑ and ↓ move in it, → and ← open and close a folder, Home and End go to the ends, and letters go to the next row whose name starts with them. A name that is cut shows in full in a tooltip, under the pointer and on the row the keys are on. `icon_of` gives the codicon of an item, with whether it is open. Give it a height. |
| `nav::Tree` | Folders and what is in them, made with `tree`. |
| `.label(label)` | What a screen reader calls the tree, such as "Files". |
| `.context_menu(build)` | A menu for a right click on a row, as gpui-kit's tree has it. |
| `.scroll_bounce(on)` | Whether it bounces at its ends, as gpui-kit's tree has it. |
<!-- end -->

</details>
