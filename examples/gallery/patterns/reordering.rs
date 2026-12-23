use std::rc::Rc;

use gpui_kit::*;
use tilework_gpui::menu::{self, Entry};
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Stops {
        names: vec!["Oslo", "Bergen", "Trondheim"],
    })
    .into()
})];

// docs: example
struct Stops {
    names: Vec<&'static str>,
}

// The row that is dragged, and what shows under the pointer meanwhile.
#[derive(Clone)]
struct Dragged {
    from: usize,
    name: &'static str,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        kit::card(&Theme::of(cx).c).p(tokens::SPACE_8).child(self.name)
    }
}

impl Stops {
    fn put(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        let name = self.names.remove(from);
        self.names.insert(to, name);
        cx.notify();
    }
}

impl Render for Stops {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let last = self.names.len() - 1;
        let rows = self.names.iter().enumerate().map(|(i, &name)| {
            // The same without a mouse.
            let step = |label: &'static str, to: usize| {
                let stops = cx.weak_entity();
                Entry::new(label, "", move |_, cx| {
                    let _ = stops.update(cx, |stops, cx| stops.put(i, to, cx));
                })
            };
            let up = (i > 0).then(|| step("Move up", i - 1));
            let down = (i < last).then(|| step("Move down", i + 1));
            let drop = cx.listener(move |stops, dragged: &Dragged, _, cx| stops.put(dragged.from, i, cx));
            kit::still_row(name)
                .cursor_grab()
                .on_drag(Dragged { from: i, name }, |dragged, _, _, cx| {
                    cx.new(|_| dragged.clone())
                })
                .drag_over::<Dragged>(move |row, _, _, _| row.bg(c.list_hover))
                .on_drop(drop)
                // As wide for each number, so that the names line up.
                .child(kit::meta(format!("{}", i + 1), c.fg_muted).w(tokens::SPACE_16))
                .child(kit::lines(name, None, &c))
                .child(menu::button_on(name, true, Rc::new(up.into_iter().chain(down).collect())).of(name))
                .into_any_element()
        });
        kit::list(rows.collect(), kit::ROW_PAD, &c)
    }
}
// docs: end
