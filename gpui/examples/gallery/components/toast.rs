use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(Trip::new).into()).after(&[Act::Click(296., 14.)], 120.),
    Sample::still("kinds", kinds).after(&[], 150.),
];

// docs: example
struct Trip {
    toasts: Entity<Toasts>,
}

impl Trip {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            toasts: cx.new(|_| Toasts::default()),
        }
    }

    fn archive(&mut self, cx: &mut Context<Self>) {
        let toast = Toast::new("Trip archived").action("Undo", |_, _| println!("back again"));
        self.toasts.update(cx, |toasts, cx| toasts.push(toast, cx));
    }
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let archive = cx.listener(|trip, _, _, cx| trip.archive(cx));
        div()
            .relative()
            .h(px(120.))
            .child(
                div()
                    .flex()
                    .justify_center()
                    .child(Button::new("archive", "Archive").on_click(archive)),
            )
            .child(self.toasts.clone())
    }
}
// docs: end

fn kinds(window: &mut Window, cx: &mut App) -> AnyElement {
    let toasts = window.use_keyed_state("toasts", cx, |_, cx| {
        let mut toasts = Toasts::default();
        // docs: kinds
        toasts.push(Toast::new("Link copied").tone(Tone::Ok), cx);
        toasts.push(Toast::new("Could not save the trip: Not connected").tone(Tone::Err), cx);
        // docs: end
        toasts
    });
    div().relative().h(px(100.)).child(toasts).into_any_element()
}
