---
title: Document tabs
group: Navigation
summary: Shows the open documents in tabs that can be closed.
names: [DocTabs, DocTab]
also: [editor tabs, closable tabs]
related: [tabs, sidebar, window-bar]
since: 0.2.0
---

## Example

![Three tabs, Oslo, Bergen and Tromsø. Oslo is chosen and has a close button](images/document-tabs-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Open {
    trips: Vec<&'static str>,
    at: usize,
}

impl Open {
    fn new() -> Self {
        Self {
            trips: vec!["Oslo", "Bergen", "Tromsø"],
            at: 0,
        }
    }

    fn close(&mut self, at: usize) {
        self.trips.remove(at);
        // The tab after the closed one, or the last.
        if at < self.at || self.at == self.trips.len() {
            self.at = self.at.saturating_sub(1);
        }
    }
}

impl Render for Open {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = self.trips.iter().map(|trip| DocTab::new(*trip));
        let tabs = DocTabs::new("open", "Open trips", tabs, self.at)
            .on_pick(cx.listener(|open, at, _, cx| {
                open.at = *at;
                cx.notify();
            }))
            .on_close(cx.listener(|open, at, _, cx| {
                open.close(*at);
                cx.notify();
            }));
        let page = self.trips.get(self.at).copied().unwrap_or("No trip is open");
        div()
            .flex()
            .flex_col()
            .child(tabs)
            .child(div().p(tokens::SPACE_16).child(page))
    }
}
```
<!-- end -->

</details>

## States

### Not saved

`unsaved` puts a dot where the close button is, so people know before they close it.

![Two tabs. Bergen has a dot for changes that are not saved](images/document-tabs-unsaved-light.png)

<details>
<summary>Code</summary>

<!-- code: unsaved -->
```rust
let tabs = [DocTab::new("Oslo"), DocTab::new("Bergen").unsaved(true)];
DocTabs::new("changed", "Open trips", tabs, 0)
    .on_close(|at, _, _| println!("ask before closing {at}"))
```
<!-- end -->

</details>

## When to use

- To go back and forth between open documents

## When not to use

- For the parts of one page, use [tabs](tabs.md).
- For the pages of the app, use the [sidebar](sidebar.md).

## Do and don't

- Do ask before closing a tab with changes.
- Don't open a tab for each click in a list.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the chosen tab. |
| <kbd>←</kbd>, <kbd>→</kbd> | Moves to the tab before or after, and shows a name that is cut. |
| <kbd>Delete</kbd> | Closes the one that shows. |
| <kbd>⌘</kbd> <kbd>W</kbd> | Closes it too, once you bind it. |

## Accessibility

A screen reader says that a tab is not saved.

## API

<details>
<summary>API</summary>

<!-- api -->
### DocTabs

The documents that are open, in tabs that can be closed. A middle click closes one too, and the Delete key the one that shows. More than fit scroll sideways, also with a plain wheel. For the parts of one page take `Choices::tabs`.

| Name | What it does |
| --- | --- |
| `DocTabs::new(id, label, tabs, at)` | Tabs of which the one at `at` shows. `label` is what a screen reader calls them. |
| `.on_pick(pick)` | What a press on a tab does, with its place. |
| `.on_close(close)` | Adds a close button to each tab, and the Delete key for the one that shows. Ask first when its document has changes that would be lost. |

### DocTab

A document that is open, in `DocTabs`. A name that is cut shows in full in a tooltip, under the pointer and on the focus from the keyboard.

| Name | What it does |
| --- | --- |
| `DocTab::new(label)` | A tab with the name of its document. |
| `.icon(name)` | A codicon before the name. |
| `.unsaved(unsaved)` | Whether it has changes that are not saved: a dot takes the place of its close button until the pointer is over it, and a screen reader says it. |
<!-- end -->

</details>
