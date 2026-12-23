use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::Sample;
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| {
    cx.new(|_| Settings { start: 1, mail: true }).into()
})];

// docs: example
struct Settings {
    start: usize,
    mail: bool,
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
        let mail = Switch::new("mail", "Mail before a trip", self.mail)
            .help("The evening before you leave")
            .on_change(cx.listener(|s, on, _, cx| {
                s.mail = *on;
                cx.notify();
            }));
        let mail = div().px(kit::ROW_PAD - tokens::SPACE_4).py(tokens::SPACE_8).child(mail);
        let clean = Button::new("clean", "Delete").on_click(|_, _, _| println!("ask first"));
        let rows = vec![
            kit::setting("Start with", None, start, &c).into_any_element(),
            mail.into_any_element(),
            kit::setting("Old trips", Some("12 trips take 40 MB".into()), clean, &c).into_any_element(),
        ];
        kit::group(kit::section("Trips", &c), kit::list(rows, kit::ROW_PAD, &c))
    }
}
// docs: end
