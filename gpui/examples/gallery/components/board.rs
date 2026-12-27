use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| {
        cx.new(|_| Tasks {
            at: [
                ("Book the cabin", 0),
                ("Buy a map", 0),
                ("Find a ferry", 1),
                ("Night train", 2),
            ],
        })
        .into()
    }),
    Sample::still("open", open).centred(),
];

// docs: example
struct Tasks {
    // Each task and its column.
    at: [(&'static str, usize); 4],
}

const LANES: [(&str, &str); 3] = [
    ("Planned", "mark-empty"),
    ("Started", "mark-half"),
    ("Done", "mark-done"),
];

impl Render for Tasks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let tasks = cx.weak_entity();
        let mut board = Board::new("trip", "The trip").on_move(move |card, lane, _, cx| {
            let _ = tasks.update(cx, |tasks, cx| tasks.put(card, lane, cx));
        });
        for (i, (name, mark)) in LANES.into_iter().enumerate() {
            let tasks = self.at.iter().filter(|(_, lane)| *lane == i);
            let cards = tasks.map(|&(task, _)| {
                BoardCard::new(task, task)
                    .meta("Before 3 May")
                    .prop(Prop::new(SharedString::from(format!("{task} trip")), "Lofoten").icon("hexagon"))
                    .on_click(move |_, _, _| println!("{task}"))
            });
            let color = [c.fg_muted, c.warn, c.ok][i];
            let lane = Lane::new(name, name).mark(mark, color).cards(cards);
            board = board.lane(lane.on_add("New task", |_, _, _| println!("new")));
        }
        div().h(px(300.)).child(board)
    }
}

impl Tasks {
    fn put(&mut self, card: &str, lane: &str, cx: &mut Context<Self>) {
        let to = LANES.iter().position(|(name, _)| *name == lane);
        let task = self.at.iter_mut().find(|(task, _)| *task == card);
        if let Some((task, to)) = task.zip(to) {
            task.1 = to;
            cx.notify();
        }
    }
}
// docs: end

fn open(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: open
    let card = |name: &'static str| BoardCard::new(name, name).on_click(|_, _, _| println!("open"));
    let lane = Lane::new("started", "Started")
        .mark("mark-half", c.warn)
        .count(2)
        .cards([card("Find a ferry").on(true), card("Rent a car")]);
    let board = Board::new("open", "The trip").lane(lane);
    // docs: end
    div().w(px(240.)).h(px(170.)).child(board).into_any_element()
}
