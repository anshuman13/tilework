---
title: Tree
group: Navigation
summary: Entries inside each other, such as folders and files.
names: [Tree, TreeNode]
related: [breadcrumbs, accordion, list-row]
since: 0.1.0
---

## When to use

- To find one thing in folders, when people know roughly where it is.

## When not to use

- For a flat list, use [`ListRow`](list-row.md).
- For more than about four levels, open each folder as a page with [`Breadcrumbs`](breadcrumbs.md).

## Example

<!-- code: TreeSample -->
```kotlin
var open by remember { mutableStateOf(setOf("trips")) }
Tree(
    nodes = listOf(
        TreeNode("trips", "Trips", listOf(TreeNode("coast", "Coast"), TreeNode("lake", "Lake"))),
        TreeNode("home", "Home", listOf(TreeNode("hall", "Hall")))
    ),
    open = open,
    onOpenChange = { open = it },
    onOpen = {}
)
```
<!-- end -->

## Variants

![A folder that is open with a chosen note and a closed folder in it](images/tree-folders-light.png)

An entry with children opens and closes. One without calls `onOpen`.

## Do and don't

- Do open the folders above the chosen entry.
- Don't load a very large tree in one go. All open entries are drawn, also those outside the screen.

## Accessibility

- TalkBack offers to expand or collapse an entry with children, and says which entry is chosen.
- Every row is at least 48dp high.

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
| `id` | `String,` | `none` | What `onOpen` gets, and what the set of open entries holds. |
| `label` | `String,` | `none` | The name that shows. |
| `children` | `List<TreeNode> = emptyList(),` | `none` | The entries inside; empty for a leaf. |
| `icon` | `String? = null` | `none` | The icon before the name; null for none. |
