---
title: Tree
group: Content
summary: Entries inside each other, such as folders and files.
names: [Tree, TreeNode]
related: [breadcrumbs, accordion, list-row]
since: 0.1.0
---

## When to use

- To find one thing in folders, when people know roughly where it is.

## When not to use

- For a flat list, use a [list row](list-row.md).
- For more than about four levels, open each folder as a page with [breadcrumbs](breadcrumbs.md).

## Example

An entry with children opens and closes. One without calls `onOpen`.

![Trips is open with Coast chosen, and Home is closed](images/tree-example-light.png)

<!-- code: TreeSample -->
```kotlin
var open by remember { mutableStateOf(setOf("trips")) }
var chosen by remember { mutableStateOf("coast") }
val trips = listOf("Coast", "Lake").map { TreeNode(it.lowercase(), it, icon = "note") }
val rooms = listOf("Hall", "Kitchen").map { TreeNode(it.lowercase(), it, icon = "note") }
Tree(
    nodes = listOf(
        TreeNode("trips", "Trips", trips, icon = "folder"),
        TreeNode("home", "Home", rooms, icon = "folder")
    ),
    open = open,
    onOpenChange = { open = it },
    onOpen = { chosen = it },
    selected = chosen
)
```
<!-- end -->

## Variants

### Several levels

Each level stands a little further in. Keep to about four of them.

![A folder with a chosen note and another open folder in it](images/tree-folders-light.png)

## Do and don't

- Do open the folders above the chosen entry.
- Don't load a very large tree in one go. All open entries are drawn, also those outside the screen.

## Accessibility

- TalkBack offers to expand or collapse an entry with children, and says which entry is chosen.
- Every row is at least 48dp high.
- It does not say how deep an entry is, so give each one a name that is clear by itself.
- Long names wrap.

## API

### Tree

Nested entries, such as folders and files; `open` holds the open ones, and `onOpen` gets a tapped leaf.

| Name | Type | Default | What it does |
|---|---|---|---|
| `nodes` | `List<TreeNode>` | required | The entries at the top level. |
| `open` | `Set<String>` | required | The `id` of every open entry. |
| `onOpenChange` | `(Set<String>) -> Unit` | required | Gets the new set after an entry opens or closes. |
| `onOpen` | `(String) -> Unit` | required | Gets the `id` of a tapped entry without children. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `selected` | `String?` | `null` | The `id` of the entry that shows as chosen. |

### TreeNode

One entry of a `Tree`; an entry with `children` opens and closes.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What `onOpen` gets, and what the set of open entries holds. |
| `label` | `String` | required | The name that shows. |
| `children` | `List<TreeNode>` | `emptyList()` | The entries inside; empty for a leaf. |
| `icon` | `String?` | `null` | The icon before the name; null for none. |
