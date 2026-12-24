use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[
    Sample::view("example", |_, cx| cx.new(|_| Settings { start: 1 }).into()),
    Sample::view("switch", |_, cx| cx.new(|_| Mail { on: true }).into()),
];

// docs: example
struct Settings {
    start: usize,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let start = Choices::segments("start", "Start with", ["Day", "Week"], self.start).on_pick(cx.listener(
            |s, at, _, cx| {
                s.start = *at;
                cx.notify();
            },
        ));
        let clean = Button::new("clean", "Delete").on_click(|_, _, _| println!("ask first"));
        let rows = vec![
            kit::setting("Start with", None, start, &c).into_any_element(),
            kit::setting("Old trips", Some("12 trips take 40 MB".into()), clean, &c).into_any_element(),
        ];
        kit::list(rows, kit::ROW_PAD, &c)
    }
}
// docs: end

struct Mail {
    on: bool,
}

impl Render for Mail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        // docs: switch
        let mail = Switch::new("mail", "Mail before a trip", self.on).on_change(cx.listener(|s, on, _, cx| {
            s.on = *on;
            cx.notify();
        }));
        let row = div().px(kit::ROW_PAD - tokens::SPACE_4).py(tokens::SPACE_8).child(mail);
        kit::list(vec![row.into_any_element()], kit::ROW_PAD, &c)
        // docs: end
    }
}
