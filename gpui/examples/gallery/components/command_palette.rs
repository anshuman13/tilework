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
    Sample::view("about", |_, cx| cx.new(|_| Picked { acts: false, trips: 2 }).into())
        .after(&[Act::Click(30., 14.)], 400.)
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

// docs: about
struct Picked {
    acts: bool,
    trips: usize,
}

impl Render for Picked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let open = cx.listener(|picked, _, _, cx| {
            picked.acts = true;
            cx.notify();
        });
        let (close, none) = (cx.entity(), cx.entity());
        let palette = self.acts.then(|| {
            let palette = CommandPalette::new("actions", move |_, cx| {
                close.update(cx, |picked, cx| {
                    picked.acts = false;
                    cx.notify();
                })
            })
            .command(
                Command::new("Change state", "mark-half", |_, _| println!("state"))
                    .mark(c.mark_going)
                    .keys("s"),
            )
            .command(Command::new("Move to a folder", "folder", |_, _| println!("move")).keys("shift-m"))
            .command(Command::new("Delete", "trash", |_, _| println!("delete")).keys("secondary-backspace"));
            if self.trips == 0 {
                return palette;
            }
            palette.about(format!("{} trips", self.trips), move |_, cx| {
                none.update(cx, |picked, cx| {
                    picked.trips = 0;
                    cx.notify();
                })
            })
        });
        div()
            .child(Button::new("actions", "Actions").on_click(open))
            .children(palette)
    }
}
// docs: end
