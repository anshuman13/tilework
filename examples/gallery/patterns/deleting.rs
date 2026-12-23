use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("undo", |_, cx| cx.new(Trips::new).into()).after(&[Act::Click(555., 22.)], 0.),
    Sample::still("ask", ask).after(&[], 240.),
];

// docs: undo
struct Trips {
    names: Vec<&'static str>,
    toasts: Entity<Toasts>,
}

impl Trips {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            names: vec!["Oslo", "Bergen", "Trondheim"],
            toasts: cx.new(|_| Toasts::default()),
        }
    }

    fn archive(&mut self, at: usize, cx: &mut Context<Self>) {
        let name = self.names.remove(at);
        let trips = cx.weak_entity();
        let undo = move |_: &mut Window, cx: &mut App| {
            // The page can be gone by now.
            let _ = trips.update(cx, |trips, cx| {
                trips.names.insert(at.min(trips.names.len()), name);
                cx.notify();
            });
        };
        let toast = Toast::new(format!("{name} archived")).action("Undo", undo);
        self.toasts.update(cx, |toasts, cx| toasts.push(toast, cx));
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = self.names.iter().enumerate().map(|(at, name)| {
            let archive = cx.listener(move |trips, _, _, cx| trips.archive(at, cx));
            kit::still_row(*name)
                .child(kit::lines(*name, None, &c))
                .child(kit::button(("archive", at), "Archive", &c).on_click(archive))
                .into_any_element()
        });
        div()
            .relative()
            .h(px(210.))
            .child(kit::list(rows.collect(), kit::ROW_PAD, &c))
            .child(self.toasts.clone())
    }
}
// docs: end

fn ask(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: ask
    let text = "The plan, 12 photos and 3 bookings go with it. You cannot get them back.";
    kit::dialog(
        "delete",
        "Delete this trip?",
        text,
        "Delete trip",
        |_, _, _| println!("deleted"),
        |_, _, _| println!("kept"),
    )
    .deletes()
    // docs: end
    .into_any_element()
}
