use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

const OPEN: &[Act] = &[Act::Click(30., 14.)];

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Trip { at: "Lofoten" }).into())
        .after(OPEN, 260.)
        .centred(),
    Sample::view("several", |_, cx| {
        cx.new(|_| Trips {
            on: [true, false, true],
        })
        .into()
    })
    .after(OPEN, 230.)
    .centred(),
];

// docs: example
struct Trip {
    at: &'static str,
}

impl Render for Trip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = ["Lofoten", "Copenhagen", "Visby", "Tallinn"].map(|name| {
            let trip = cx.weak_entity();
            let pick = move |_: &mut Window, cx: &mut App| {
                let _ = trip.update(cx, |trip, _| trip.at = name);
            };
            Entry::new(name, "hexagon", pick).on(self.at == name)
        });
        SearchMenu::new("trip", Button::new("open", self.at), entries.into()).placeholder("Find a trip")
    }
}
// docs: end

// docs: several
struct Trips {
    on: [bool; 3],
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names = ["Lofoten", "Copenhagen", "Visby"].into_iter().enumerate();
        let entries = names.map(|(i, name)| {
            let trips = cx.weak_entity();
            let turn = move |_: &mut Window, cx: &mut App| {
                let _ = trips.update(cx, |trips, cx| {
                    trips.on[i] = !trips.on[i];
                    cx.notify();
                });
            };
            Entry::new(name, "", turn).on(self.on[i])
        });
        SearchMenu::new("trips", Button::new("open", "Trips"), entries.collect()).several()
    }
}
// docs: end
