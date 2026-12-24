use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::prelude::*;

use super::{Act, Sample};
pub const SAMPLES: &[Sample] = &[Sample::view("example", |_, cx| cx.new(Photos::new).into()).after(
    &[Act::Click(80., 60.), Act::ShiftClick(80., 140.), Act::Hover(300., 0.)],
    0.,
)];

const PHOTOS: [&str; 4] = ["Harbour", "Opera", "Museum", "Forest"];

// docs: example
struct Photos {
    picked: Selection,
    focus: FocusHandle,
}

impl Photos {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            picked: Selection::default(),
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }
}

impl Render for Photos {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let keys = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let rows = PHOTOS.iter().enumerate().map(|(at, name)| {
            let on = self.picked.has(at);
            let (first, last) = (at == 0, at + 1 == PHOTOS.len());
            let here = at == self.picked.at();
            let row = kit::still_row(("photo", at))
                .role(Role::ListBoxOption)
                .aria_label(*name)
                .aria_selected(on)
                .when(here, |d| d.aria_active_descendant())
                .cursor_pointer()
                .when(here && keys, |d| kit::at(d, None, &c).bg(c.list_hover))
                .map(|d| {
                    if on {
                        d.bg(c.list_selected)
                    } else {
                        d.hover(|d| d.bg(c.list_hover))
                    }
                })
                .child(kit::lines(*name, None, &c))
                .on_click(cx.listener(move |photos, e: &ClickEvent, _, cx| {
                    photos.picked.click(at, e.modifiers());
                    cx.notify();
                }));
            kit::round_ends(row, first, last).into_any_element()
        });
        let count = format!("{} picked", self.picked.len());
        let list = kit::list(rows.collect(), px(0.), &c)
            .id("photos")
            .role(Role::ListBox)
            .aria_label("Photos")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|photos, e: &KeyDownEvent, _, cx| {
                if photos.picked.key_down(e, PHOTOS.len()) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }));
        let head = kit::section(count, &c).when(!self.picked.is_empty(), |head| {
            head.child(kit::action("share", "Share", "send", &c).on_click(|_, _, _| println!("shared")))
        });
        kit::group(head, list)
    }
}
// docs: end
