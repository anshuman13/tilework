use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::still("same", same),
    Sample::still("quiet", quiet),
    Sample::still("loud", loud),
];

// The same three tasks as rows and as cards.
fn same(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: same
    let tasks = [("Buy a map", 0), ("Pay for the cabin", 0), ("Find a ferry", 1)];
    let lanes = [("Planned", "mark-empty"), ("Started", "mark-half")];
    let list = lanes.iter().enumerate().flat_map(|(at, (name, mark))| {
        let rows = tasks.iter().filter(move |(_, lane)| *lane == at).map(|&(task, _)| {
            kit::row(task, &c)
                .min_h(tokens::H_LIST)
                .child(kit::lines(task, None, &c))
                .into_any_element()
        });
        let head = GroupHeader::new(*name, *name).mark(*mark, c.fg_muted);
        std::iter::once(head.into_any_element()).chain(rows).collect::<Vec<_>>()
    });
    let board = lanes
        .iter()
        .enumerate()
        .fold(Board::new("board", "Tasks"), |board, (at, (name, mark))| {
            let cards = tasks.iter().filter(|(_, lane)| *lane == at);
            let cards = cards.map(|&(task, _)| BoardCard::new(task, task));
            board.lane(Lane::new(*name, *name).mark(*mark, c.fg_muted).cards(cards))
        });
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_24)
        .child(div().flex().flex_col().children(list))
        .child(div().h(px(190.)).child(board))
        // docs: end
        .into_any_element()
}

fn quiet(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    // docs: quiet
    let row = |name: &'static str, mark: &str, color, state: &'static str| {
        kit::row(name, &c)
            .child(kit::icon(mark, tokens::ICON_ROW, color))
            .child(kit::lines(name, None, &c))
            .child(kit::end(state, color))
            .into_any_element()
    };
    let rows = vec![
        row("Night train to Bodø", "mark-failed", c.err, "Cancelled"),
        row("Cabin in Reine", "mark-half", c.fg_muted, "Asked"),
        row("Ferry to Moskenes", "mark-empty", c.fg_muted, "Planned"),
    ];
    kit::list(rows, kit::ROW_PAD, &c)
        // docs: end
        .into_any_element()
}

fn loud(_: &mut Window, cx: &mut App) -> AnyElement {
    let c = Theme::of(cx).c;
    let row = |name: &'static str, tone, state: &'static str| {
        kit::row(name, &c)
            .child(kit::lines(name, None, &c))
            .child(Tag::new(state, state).tone(tone))
            .child(Button::new(SharedString::from(format!("{name} open")), "Open").primary())
            .into_any_element()
    };
    let rows = vec![
        row("Night train to Bodø", Tone::Err, "Cancelled"),
        row("Cabin in Reine", Tone::Info, "Asked"),
        row("Ferry to Moskenes", Tone::Warn, "Planned"),
    ];
    kit::list(rows, kit::ROW_PAD, &c).into_any_element()
}
