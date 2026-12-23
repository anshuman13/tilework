---
title: Toolbar
group: Controls
summary: Shows a row of tools above the content they work on.
names: [toolbar]
related: [icon-button, divider, window-bar]
since: 0.2.0
---

## When to use

- Over a map or a document, for tools people use again and again.

## When not to use

- For the main action, use `kit::primary` in the title bar.
- For filters, use chips.

## Example

![Undo and redo, a line, three tools for the map with Show pins on, and Share at the right](images/toolbar-example-light.png)

<!-- code: example -->
```rust
struct Map {
    pins: bool,
}

impl Render for Map {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let pins = cx.listener(|map, _, _, cx| {
            map.pins = !map.pins;
            cx.notify();
        });
        toolbar("tools", "Map tools", &c)
            .child(IconButton::new("undo", "Undo", "discard"))
            .child(IconButton::new("refresh", "Reload", "refresh"))
            .child(Divider::new().upright())
            .child(
                IconButton::new("pins", "Show pins", "pinned")
                    .on(self.pins)
                    .on_click(pins),
            )
            .child(IconButton::new("zoom-in", "Zoom in", "add"))
            .child(IconButton::new("zoom-out", "Zoom out", "remove"))
            .child(div().flex_1())
            .child(Button::new("share", "Share"))
    }
}
```
<!-- end -->

## Do and don't

- Do separate the groups with an upright `Divider`.
- Do keep every tool in its place. Turn it off, don't remove it.
- Don't fill the row. The rest go in `menu::more`.

## Accessibility

- Each tool has a name, also its tooltip, and Tab goes from tool to tool.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `toolbar(id, label, c)` | A row of tools over what they work on. Part them with `Divider::upright`, and push the last ones to the right with `div().flex_1()`. `label` is what a screen reader calls it. |
<!-- end -->
