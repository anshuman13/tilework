---
title: Toolbar
group: Controls
summary: A row of tools over what they work on.
names: [toolbar]
related: [icon-button, divider, window-bar]
since: 0.2.0
---

## When to use

- Over a map, a drawing or a document, for actions people use again and again.
- For three tools or more. One or two buttons stand in the title of the page.

## When not to use

- For the main action of a page. That is a `kit::primary` in its title bar.
- For filters of a list. They are chips over the list.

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

- Do put tools that belong together side by side, with an upright `Divider` between groups.
- Do keep every tool in its place. One that can't be used now is off, not gone.
- Don't fill the row. Put what people need less often behind `menu::more` at the right.

## Accessibility

- The row has the role of a toolbar and the name you give it.
- Each tool has its own name, which is also its tooltip. Tab goes from tool to tool.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `toolbar(id, label, c)` | A row of tools over what they work on. Part them with `Divider::upright`, and push the last ones to the right with `div().flex_1()`. `label` is what a screen reader calls it. |
<!-- end -->
