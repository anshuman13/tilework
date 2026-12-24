use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trips { finds: false }).into())
        .after(&[Act::Click(30., 14.)], 440.)
        .centred(),
    Sample::view("typed", |_, cx| cx.new(|_| Trips { finds: false }).into())
        .after(
            &[Act::Click(30., 14.), Act::Key("p"), Act::Key("r"), Act::Key("i")],
            290.,
        )
        .centred(),
    Sample::view("nothing", |_, cx| cx.new(|_| Trips { finds: false }).into())
        .after(
            &[
                Act::Click(30., 14.),
                Act::Key("f"),
                Act::Key("e"),
                Act::Key("r"),
                Act::Key("r"),
                Act::Key("y"),
            ],
            290.,
        )
        .centred(),
];

// docs: example
struct Trips {
    finds: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.listener(|trips, _, _, cx| {
            trips.finds = true;
            cx.notify();
        });
        let trips = cx.entity();
        let palette = self.finds.then(|| {
            CommandPalette::new("commands", move |_, cx| {
                trips.update(cx, |trips, cx| {
                    trips.finds = false;
                    cx.notify();
                })
            })
            .command(
                Command::new("New trip", "add", |_, _| println!("new"))
                    .group("Trips")
                    .keys("secondary-n"),
            )
            .command(
                Command::new("Export as PDF", "file", |_, _| println!("export"))
                    .group("Trips")
                    .words(["print"]),
            )
            .command(Command::new("Map", "globe", |_, _| println!("map")).group("Go to"))
        });
        div()
            .child(Button::new("find", "Find a command").on_click(open))
            .children(palette)
    }
}
// docs: end
