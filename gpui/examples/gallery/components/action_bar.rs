use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    let mut picked = Selection::default();
    picked.toggle(0);
    picked.toggle(1);
    cx.new(|_| Photos { picked }).into()
})];

// docs: example
struct Photos {
    picked: Selection,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = ["Harbour", "Opera", "Museum"].into_iter().enumerate().map(|(i, name)| {
            let pick = cx.listener(move |photos: &mut Self, _: &bool, _, cx| {
                photos.picked.toggle(i);
                cx.notify();
            });
            let row = kit::still_row(name).child(Checkbox::new((name, i), name, self.picked.has(i)).on_change(pick));
            row.into_any_element()
        });
        let none = cx.listener(|photos, _, _, cx| {
            photos.picked.clear();
            cx.notify();
        });
        let bar = ActionBar::new("picked", self.picked.len(), none)
            .child(Button::new("move", "Move").quiet().icon("folder").round())
            .child(Button::new("archive", "Archive").primary().round());
        div()
            .relative()
            .h(px(220.))
            .child(kit::list(rows.collect(), kit::ROW_PAD, &c))
            .child(bar)
    }
}
// docs: end
