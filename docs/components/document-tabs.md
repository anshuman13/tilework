---
title: Document tabs
group: Navigation
summary: The documents that are open, in tabs that can be closed.
names: [DocTabs, DocTab]
related: [tabs, sidebar, window-bar]
since: 0.2.0
---

## When to use

- When people work on several documents and go back and forth between them.

## When not to use

- For the parts of one page. Those are `Choices::tabs`, which can't be closed.
- When only one document can be open. Its name is the title of the window.

## Example

![Three tabs with files, Oslo chosen, Bergen with a dot for changes that are not saved](images/document-tabs-example-light.png)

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
        let tabs = self
            .trips
            .iter()
            .map(|trip| DocTab::new(*trip).icon("file").unsaved(*trip == "Bergen"));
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

## Variants

`unsaved` puts a dot where the close button is. The button comes back under the pointer.

![The pointer over Bergen, where the close button took the place of the dot](images/document-tabs-unsaved-light.png)

## Do and don't

- Do ask before you close a tab with changes that would be lost.
- Do open the tab beside the closed one, so the page is not empty.
- Do bind ⌘W to close the tab and ⌃Tab to go to the next. The library binds no keys of the app.
- Don't open a tab for each click in a list. Show the document in the same tab until people change it.

## Accessibility

- The tabs are read as a list of tabs, with the place of each.
- Tab enters them, the arrow keys go to the next tab, and Home and End go to the first and last.
- The close button is for the pointer. Give people a key for it too.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `DocTabs` | The documents that are open, in tabs that can be closed. A middle click closes one too. For the parts of one page take `Choices::tabs`. |
| `DocTabs::new(id, label, tabs, at)` | Tabs of which the one at `at` shows. `label` is what a screen reader calls them. |
| `.on_pick(pick)` | What a press on a tab does, with its place. |
| `.on_close(close)` | Adds a close button to each tab. Ask first when its document has changes that would be lost. |
| `DocTab` | A document that is open, in `DocTabs`. |
| `DocTab::new(label)` | A tab with the name of its document. |
| `.icon(name)` | A codicon before the name. |
| `.unsaved(unsaved)` | Whether it has changes that are not saved: a dot stands where its close button is until the pointer comes. |
<!-- end -->
