use gpui_kit::*;
use tilework_gpui::menu::Entry;
use tilework_gpui::prelude::*;

use super::{Act, Sample};

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Search {
            not: false,
            trips: vec!["Lofoten", "Visby"],
        })
        .into()
    }),
    Sample::still("values", values).after(&[Act::Click(90., 14.)], 230.),
    Sample::still("framed", framed),
];

// docs: example
struct Search {
    not: bool,
    trips: Vec<&'static str>,
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let search = cx.weak_entity();
        let change = |change: fn(&mut Self, &'static str), with: &'static str| {
            let search = search.clone();
            move |_: &mut Window, cx: &mut App| {
                let _ = search.update(cx, |search, cx| {
                    change(search, with);
                    cx.notify();
                });
            }
        };
        let how = [("is", false), ("is not", true)].map(|(name, not)| {
            Entry::new(name, "", change(|s, with| s.not = with == "is not", name)).on(self.not == not)
        });
        let trips = ["Lofoten", "Copenhagen", "Visby"]
            .map(|trip| Entry::new(trip, "", change(Self::turn, trip)).on(self.trips.contains(&trip)));
        let none = change(|s, _| s.trips.clear(), "");
        let filter = Filter::new("by-trip", "Trip")
            .icon("hexagon")
            .how(if self.not { "is not" } else { "is" }, how.into())
            .values(self.trips.join(", "), trips.into())
            .on_remove(move |_, window, cx| none(window, cx));
        let all = change(|s, _| s.trips.clear(), "");
        let bar = FilterBar::new("filters", "Filters")
            .offer(vec![Entry::new("Trip", "hexagon", change(Self::turn, "Lofoten"))])
            .on_clear(move |_, window, cx| all(window, cx));
        if self.trips.is_empty() { bar } else { bar.filter(filter) }
    }
}

impl Search {
    fn turn(&mut self, trip: &'static str) {
        let n = self.trips.len();
        self.trips.retain(|other| *other != trip);
        if self.trips.len() == n {
            self.trips.push(trip);
        }
    }
}
// docs: end

fn values(_: &mut Window, _: &mut App) -> AnyElement {
    // docs: values
    let trips = ["Lofoten", "Copenhagen", "Visby"]
        .map(|trip| Entry::new(trip, "", move |_, _| println!("{trip}")).on(trip == "Lofoten"));
    FilterBar::new("bar", "Filters")
        .filter(Filter::new("trip", "Trip").values("Lofoten", trips.into()))
        // docs: end
        .into_any_element()
}

fn framed(_: &mut Window, _: &mut App) -> AnyElement {
    let entries = |names: &[&'static str]| -> Vec<Entry> {
        let entry = |(i, name): (usize, &&'static str)| Entry::new(*name, "", |_, _| ()).on(i == 0);
        names.iter().enumerate().map(entry).collect()
    };
    let how = || entries(&["is", "is not"]);
    let (trips, states) = (entries(&["Lofoten", "Visby"]), entries(&["Booked", "Paid"]));
    // docs: framed
    let trip = Filter::new("a-trip", "Trip").icon("hexagon").how("is", how());
    let state = Filter::new("a-state", "Status").icon("mark-half").how("is", how());
    FilterBar::new("framed", "Filters")
        .framed()
        .filter(trip.values("Lofoten", trips).on_remove(|_, _, _| println!("trip")))
        .filter(state.values("Booked", states).on_remove(|_, _, _| println!("status")))
        .on_clear(|_, _, _| println!("cleared"))
        // docs: end
        .into_any_element()
}
