use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("undo", |_, cx| cx.new(Trips::new).into()).after(&[Act::Click(555., 22.)], 0.),
    Sample::view("ask", |_, cx| cx.new(|_| Trip { asks: false }).into())
        .after(&[Act::Click(30., 14.)], 280.)
        .centred(),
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

    fn archive(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.names.remove(at);
        if at == self.names.len() {
            // No row takes the place of the last one, so the focus goes to the row before it.
            window.focus_prev(cx);
        }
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
            let archive = cx.listener(move |trips, _, window, cx| trips.archive(at, window, cx));
            // Named by its place, so the focus goes on to the next row when this one goes.
            kit::still_row(at)
                .child(kit::lines(*name, None, &c))
                .child(Button::new(("archive", at), "Archive").on_click(archive))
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

// docs: ask
struct Trip {
    asks: bool,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ask = |asks: bool| {
            cx.listener(move |trip, _: &ClickEvent, _, cx| {
                trip.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            let text = "Its plan, 12 photos and 3 bookings go with it. You cannot get them back.";
            let title = "Delete this trip?";
            kit::dialog("delete", title, text, "Delete trip", ask(false), ask(false)).deletes()
        });
        div()
            .flex()
            .child(Button::new("ask", "Delete trip").on_click(ask(true)))
            .children(question)
    }
}
// docs: end
