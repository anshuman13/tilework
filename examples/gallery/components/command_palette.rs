use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] =
    &[Sample::view("example", |_, cx| cx.new(|_| Trips::default()).into()).after(&[Act::Click(30., 14.)], 420.)];

// docs: example
#[derive(Default)]
struct Trips {
    finds: bool,
    did: SharedString,
}

impl Trips {
    fn finds(&mut self, finds: bool, cx: &mut Context<Self>) {
        self.finds = finds;
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = Button::new("find", "Find a command").on_click(cx.listener(|trips, _, _, cx| trips.finds(true, cx)));
        let trips = cx.entity();
        let palette = self.finds.then(|| {
            let command = |label: &'static str, icon: &'static str| {
                let trips = trips.clone();
                Command::new(label, icon, move |_, cx| {
                    trips.update(cx, |trips, cx| {
                        trips.did = label.into();
                        cx.notify();
                    });
                })
            };
            let close = trips.clone();
            CommandPalette::new("commands", move |_, cx| {
                close.update(cx, |trips, cx| trips.finds(false, cx))
            })
            .command(command("New trip", "add").group("Trips").keys("secondary-n"))
            .command(command("Export as PDF", "file").group("Trips").words(["print", "save"]))
            .command(command("Go to Map", "globe").group("Go to").keys("secondary-2"))
            .command(command("Go to Bills", "credit-card").group("Go to").keys("secondary-3"))
            .command(command("Settings", "settings-gear").group("App").keys("secondary-,"))
        });
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_12)
            .child(open)
            .child(self.did.clone())
            .children(palette)
    }
}
// docs: end
