use gpui_kit::*;
use tilework_gpui::prelude::*;
use tilework_gpui::swipe::Swipe;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(|_| Root { said: "" }).into())];

// docs: example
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
// docs: end
