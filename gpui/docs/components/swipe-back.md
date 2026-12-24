---
title: Swipe back
group: Navigation
summary: Goes back or forward with two fingers on the trackpad.
names: [swipe::Swipe, swipe::watch_editor, kit::swipe_arrow, kit::sideways]
also: [gesture, back button]
related: [breadcrumbs, page]
since: 0.1.0
---

## Example

![An arrow in a circle at the left side of an empty page](images/swipe-back-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Root {
    said: &'static str,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let root = cx.entity().downgrade();
        let listen = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, _, cx| {
                    let swipe = cx.default_global::<Swipe>();
                    let went = if phase == DispatchPhase::Capture {
                        swipe.feed(event.delta, event.touch_phase);
                        None
                    } else {
                        swipe.finish()
                    };
                    let _ = root.update(cx, |root, cx| {
                        if let Some(back) = went {
                            root.said = if back { "Went back" } else { "Went forward" };
                        }
                        // Also for the arrow, which follows the fingers.
                        cx.notify();
                    });
                });
            },
        );
        let edge = cx.try_global::<Swipe>().and_then(Swipe::edge);
        // Before the first swipe, for the picture, one arrow shows.
        let arrow = edge.or(self.said.is_empty().then_some(true));
        div()
            .relative()
            .h(px(120.))
            // Before the page, so that it hears a scroll first.
            .child(listen.absolute().inset_0())
            .child(div().py(tokens::SPACE_24).text_center().child(self.said))
            .children(arrow.map(|back| kit::swipe_arrow(back, &c)))
    }
}
```
<!-- end -->

</details>

Feed every scroll of the window to `Swipe`, which says where to go when the fingers lift.

## When to use

- In an app with pages that lead to each other

## When not to use

- Breadcrumbs, to show the pages above

## Do and don't

- Do go back to where the user was on the page.
- Do put `kit::sideways` around what scrolls sideways, and `swipe::watch_editor` around a code editor.
- Do put what listens before the page, or a code block keeps every swipe.
- Don't make it the only way back.

## Keyboard

Bind keys such as ⌘[ and ⌘] to the same steps.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `swipe::Swipe` | The gesture under way, a global of the app: `cx.default_global::<Swipe>()`. |
| `.feed(delta, phase)` | Takes a scroll event of the window. Call it in the capture phase, before the page sees the event. |
| `.way()` | The way it goes if the fingers lift now: true for back. |
| `.edge()` | The way while the fingers are down, for the arrow. |
| `.finish()` | The way to go once the fingers have lifted. |
| `.is_spent(delta)` | Momentum of a gesture that already went somewhere. |
| `.over(scroll)` | What lies under the pointer can scroll sideways this far: only at its end does a swipe leave the page. |
| `swipe::watch_editor(view)` | Watches a code editor, which scrolls a long line sideways by itself. |
| `kit::swipe_arrow(back, c)` | The arrow a swipe shows at the window's edge once it is far enough to go back or forward. |
| `kit::sideways(el, scroll)` | Marks what scrolls sideways, so a swipe over it moves it and goes back or forward only from its end. |
<!-- end -->

</details>
