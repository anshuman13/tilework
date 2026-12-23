---
title: Swipe back
group: Navigation
summary: Goes back or forward with two fingers on the trackpad.
names: [swipe::Swipe, swipe::watch_editor, kit::swipe_arrow, kit::sideways]
related: [breadcrumbs, page]
since: 0.1.0
---

## When to use

- In an app with pages that lead to each other, on a computer with a trackpad.

## When not to use

- As the only way back. Keep a button or breadcrumbs too.

## Example

![An arrow in a circle at each side of an empty page](images/swipe-back-example-light.png)

Feed every scroll of the window to `Swipe`. It tells a swipe from a scroll, and says which way to go when the fingers lift. The picture
shows both arrows. In use only one shows, once the swipe is long enough.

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
                    if phase == DispatchPhase::Capture {
                        // Before what is under the pointer sees it.
                        swipe.feed(event.delta, event.touch_phase);
                        return;
                    }
                    let went = swipe.finish();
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
        // Before the first swipe, for the picture, both arrows show.
        let arrows = match (edge, self.said) {
            (Some(back), _) => vec![back],
            (None, "") => vec![true, false],
            _ => vec![],
        };
        div()
            .relative()
            .h(px(120.))
            .child(div().py(tokens::SPACE_24).text_center().child(self.said))
            .child(listen.absolute().inset_0())
            .children(arrows.into_iter().map(|back| kit::swipe_arrow(back, &c)))
    }
}
```
<!-- end -->

## Variants

Put `kit::sideways` around anything that scrolls sideways. The swipe then moves that first, and leaves the page only from its end.
`swipe::watch_editor` does the same for a code editor.

## Do and don't

- Do go back to where the user was on the page, also in a long list.
- Don't slide the pages. They change at once.

## Accessibility

- A swipe has no counterpart on the keyboard, so bind keys such as ⌘[ and ⌘] to the same steps.

## API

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
