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
// docs: end
