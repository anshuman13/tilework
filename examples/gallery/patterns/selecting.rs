use std::collections::BTreeSet;

use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;

pub const SAMPLES: &[Sample] = &[
    Sample::view("none", |_, cx| cx.new(|_| Photos::default()).into()),
    Sample::view("some", |_, cx| {
        let picked = BTreeSet::from([0, 2]);
        cx.new(|_| Photos { picked }).into()
    }),
];

// docs: some
const PHOTOS: [(&str, &str); 3] = [
    ("Harbour", "3 May"),
    ("Mountain railway", "4 May"),
    ("Fish market", "4 May"),
];

#[derive(Default)]
struct Photos {
    picked: BTreeSet<usize>,
}

impl Render for Photos {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let n = self.picked.len();
        // Half on while some are picked and some are not.
        let all = match n {
            0 => Some(false),
            n if n == PHOTOS.len() => Some(true),
            _ => None,
        };
        let label = if n == 0 {
            format!("{} photos", PHOTOS.len())
        } else {
            format!("{n} of {} selected", PHOTOS.len())
        };
        let pick_all = cx.listener(|photos, on, _, cx| {
            photos.picked = if *on {
                (0..PHOTOS.len()).collect()
            } else {
                BTreeSet::new()
            };
            cx.notify();
        });
        // The actions show only when there is something to do them to.
        let actions = (n > 0).then(|| {
            div()
                .flex()
                .gap(tokens::SPACE_8)
                .child(Button::new("move", "Move").quiet())
                .child(Button::new("delete", format!("Delete {n}")).quiet())
        });
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .min_h(tokens::H_CONTROL)
            .px(kit::ROW_PAD)
            .child(Checkbox::new("all", label, all).on_change(pick_all))
            .children(actions);
        let rows = PHOTOS.iter().enumerate().map(|(i, (name, day))| {
            let pick = cx.listener(move |photos, on, _, cx| {
                if *on {
                    photos.picked.insert(i);
                } else {
                    photos.picked.remove(&i);
                }
                cx.notify();
            });
            kit::still_row(*name)
                .child(Checkbox::new(*name, *name, self.picked.contains(&i)).on_change(pick))
                .child(div().flex_1())
                .child(kit::end(*day, c.fg_muted))
                .into_any_element()
        });
        kit::group(head, kit::list(rows.collect(), kit::ROW_PAD, &c))
    }
}
// docs: end
