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

Feed every scroll of the window to `Swipe`. It says where to go when the fingers lift.

![The page of a trip to Oslo with an arrow in a circle at its left side](images/swipe-back-example-light.png)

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
        let plan = [("Friday", "Night train at 23:03"), ("Saturday", "Opera at 18:00")].map(|(day, what)| {
            kit::still_row(day)
                .child(kit::lines(day, Some(what.into()), &c))
                .into_any_element()
        });
        let trip = kit::group(
            kit::heading("Oslo", Some(self.said.into()).filter(|s: &String| !s.is_empty()), &c),
            kit::list(plan.into(), kit::ROW_PAD, &c),
        );
        div()
            .relative()
            .h(px(200.))
            .border_1()
            .border_color(c.border)
            // Before the page, so that it hears a scroll first.
            .child(listen.absolute().inset_0())
            .child(div().p(tokens::SPACE_24).pl(px(64.)).child(trip))
            .children(arrow.map(|back| kit::swipe_arrow(back, &c)))
    }
}
```
<!-- end -->

</details>

## When to use

- In an app with pages that lead to each other

## When not to use

- To show the pages above this one, use [breadcrumbs](breadcrumbs.md).

## Do and don't

- Do go back to where the user was on the page.
- Do put `kit::sideways` around what scrolls sideways, and `swipe::watch_editor` around a code editor.
- Do put what listens before the page, or a code block keeps every swipe.
- Don't make it the only way back.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>⌘</kbd> <kbd>[</kbd> | Goes back, once you bind it to the same step. |
| <kbd>⌘</kbd> <kbd>]</kbd> | Goes forward, once you bind it. |

## Accessibility

Many people cannot swipe, so show a button or a link back too.

## API

<details>
<summary>API</summary>

<!-- api -->
### swipe::Swipe

The gesture under way, a global of the app: `cx.default_global::<Swipe>()`.

| Name | What it does |
| --- | --- |
| `.feed(delta, phase)` | Takes a scroll event of the window. Call it in the capture phase, before the page sees the event. |
| `.way()` | The way it goes if the fingers lift now: true for back. |
| `.edge()` | The way while the fingers are down, for the arrow. |
| `.finish()` | The way to go once the fingers have lifted. |
| `.is_spent(delta)` | Momentum of a gesture that already went somewhere. |
| `.over(scroll)` | What lies under the pointer can scroll sideways this far: only at its end does a swipe leave the page. |

### Functions

| Name | What it does |
| --- | --- |
| `swipe::watch_editor(view)` | Watches a code editor, which scrolls a long line sideways by itself. |
| `kit::swipe_arrow(back, c)` | The arrow a swipe shows at the window's edge once it is far enough to go back or forward. |
| `kit::sideways(el, scroll)` | Marks what scrolls sideways, so a swipe over it moves it and goes back or forward only from its end. |
<!-- end -->

</details>
