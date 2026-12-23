//! The components as `docs/components` tells of them: a page for each file there, with its samples. The code in the
//! pages and the pictures come from the same samples. The foundations and the
//! patterns work the same way.

use gpui_kit::prelude::*;
use gpui_kit::*;

mod docs;

mod accordion;
mod avatar;
mod badge;
mod banner;
mod breadcrumbs;
mod button;
mod card;
mod changed_elsewhere;
mod charts;
mod checkbox;
mod chip;
mod code_block;
mod combobox;
mod command_palette;
mod confirm_dialog;
mod date_field;
mod description_list;
mod dialog;
mod divider;
mod document_tabs;
mod empty_state;
mod error_state;
mod file_picker;
mod hover_card;
mod icon;
mod icon_button;
mod keyboard_hint;
mod link;
mod list_row;
mod load_more;
mod long_list;
mod menu;
mod note;
mod number_field;
mod one_time_code;
mod page;
mod pagination;
mod popover;
mod progress;
mod radio_group;
mod search_field;
mod section;
mod segmented_control;
mod select;
mod selection;
mod setting_row;
mod sheet;
mod sidebar;
mod skeleton;
mod slider;
mod spinner;
mod split;
mod stat;
mod status_bar;
mod swipe_back;
mod switch;
mod table;
mod tabs;
mod tag;
mod text;
mod text_area;
mod text_field;
mod time_field;
mod timeline;
mod toast;
mod toolbar;
mod tooltip;
mod tree;
mod window_bar;

pub use docs::{Page, Part, Tab, find, write};

/// The pages and their samples. The order is that of `docs/components/index.json`.
const SAMPLES: &[(&str, &[Sample])] = &[
    ("button", button::SAMPLES),
    ("icon-button", icon_button::SAMPLES),
    ("link", link::SAMPLES),
    ("checkbox", checkbox::SAMPLES),
    ("radio-group", radio_group::SAMPLES),
    ("switch", switch::SAMPLES),
    ("segmented-control", segmented_control::SAMPLES),
    ("chip", chip::SAMPLES),
    ("toolbar", toolbar::SAMPLES),
    ("text-field", text_field::SAMPLES),
    ("text-area", text_area::SAMPLES),
    ("number-field", number_field::SAMPLES),
    ("search-field", search_field::SAMPLES),
    ("one-time-code", one_time_code::SAMPLES),
    ("select", select::SAMPLES),
    ("combobox", combobox::SAMPLES),
    ("date-field", date_field::SAMPLES),
    ("time-field", time_field::SAMPLES),
    ("slider", slider::SAMPLES),
    ("file-picker", file_picker::SAMPLES),
    ("tabs", tabs::SAMPLES),
    ("sidebar", sidebar::SAMPLES),
    ("document-tabs", document_tabs::SAMPLES),
    ("breadcrumbs", breadcrumbs::SAMPLES),
    ("pagination", pagination::SAMPLES),
    ("load-more", load_more::SAMPLES),
    ("accordion", accordion::SAMPLES),
    ("tree", tree::SAMPLES),
    ("swipe-back", swipe_back::SAMPLES),
    ("dialog", dialog::SAMPLES),
    ("confirm-dialog", confirm_dialog::SAMPLES),
    ("sheet", sheet::SAMPLES),
    ("popover", popover::SAMPLES),
    ("hover-card", hover_card::SAMPLES),
    ("tooltip", tooltip::SAMPLES),
    ("menu", menu::SAMPLES),
    ("command-palette", command_palette::SAMPLES),
    ("toast", toast::SAMPLES),
    ("note", note::SAMPLES),
    ("banner", banner::SAMPLES),
    ("badge", badge::SAMPLES),
    ("tag", tag::SAMPLES),
    ("avatar", avatar::SAMPLES),
    ("icon", icon::SAMPLES),
    ("divider", divider::SAMPLES),
    ("progress", progress::SAMPLES),
    ("spinner", spinner::SAMPLES),
    ("skeleton", skeleton::SAMPLES),
    ("empty-state", empty_state::SAMPLES),
    ("error-state", error_state::SAMPLES),
    ("changed-elsewhere", changed_elsewhere::SAMPLES),
    ("keyboard-hint", keyboard_hint::SAMPLES),
    ("code-block", code_block::SAMPLES),
    ("description-list", description_list::SAMPLES),
    ("stat", stat::SAMPLES),
    ("timeline", timeline::SAMPLES),
    ("table", table::SAMPLES),
    ("charts", charts::SAMPLES),
    ("text", text::SAMPLES),
    ("page", page::SAMPLES),
    ("window-bar", window_bar::SAMPLES),
    ("status-bar", status_bar::SAMPLES),
    ("split", split::SAMPLES),
    ("section", section::SAMPLES),
    ("card", card::SAMPLES),
    ("setting-row", setting_row::SAMPLES),
    ("list-row", list_row::SAMPLES),
    ("long-list", long_list::SAMPLES),
    ("selection", selection::SAMPLES),
];

/// How a sample is drawn: anew each time, or by a view that holds what the user did.
#[derive(Clone, Copy)]
pub enum Draw {
    Still(fn(&mut Window, &mut App) -> AnyElement),
    View(fn(&mut Window, &mut App) -> AnyView),
}

/// What is done to a sample before its picture: at a point from its corner, or with a key.
#[derive(Clone, Copy)]
pub enum Act {
    Click(f32, f32),
    RightClick(f32, f32),
    ShiftClick(f32, f32),
    Hover(f32, f32),
    Key(&'static str),
}

const NARROW_W: Pixels = px(320.);

#[derive(Clone, Copy)]
pub struct Sample {
    /// The end of the name of its pictures.
    pub name: &'static str,
    pub draw: Draw,
    pub acts: &'static [Act],
    /// The least height of its picture, for what opens over it.
    pub room: f32,
    /// As wide as it needs and in the middle, instead of over the whole width.
    pub centred: bool,
    /// In the middle, as wide as a field in a form.
    pub narrow: bool,
    /// On the page itself, without the quiet ground of a component.
    pub bare: bool,
}

impl Sample {
    pub const fn new(name: &'static str, draw: Draw) -> Self {
        Self {
            name,
            draw,
            acts: &[],
            room: 0.,
            centred: false,
            narrow: false,
            bare: false,
        }
    }

    pub const fn still(name: &'static str, draw: fn(&mut Window, &mut App) -> AnyElement) -> Self {
        Self::new(name, Draw::Still(draw))
    }

    pub const fn view(name: &'static str, draw: fn(&mut Window, &mut App) -> AnyView) -> Self {
        Self::new(name, Draw::View(draw))
    }

    pub const fn after(mut self, acts: &'static [Act], room: f32) -> Self {
        self.acts = acts;
        self.room = room;
        self
    }

    pub const fn centred(mut self) -> Self {
        self.centred = true;
        self
    }

    pub const fn narrow(mut self) -> Self {
        self.narrow = true;
        self
    }

    /// The sample at its width.
    pub fn sized(&self, drawn: AnyElement) -> Div {
        div()
            .when(self.narrow, |d| d.w(NARROW_W))
            .when(!self.narrow && !self.centred, |d| d.w_full())
            .child(drawn)
    }

    pub const fn bare(mut self) -> Self {
        self.bare = true;
        self
    }
}

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;

    use gpui_kit::test::TestWindowExt;

    use super::*;

    struct One(Sample, Option<AnyView>);

    impl Render for One {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(match self.0.draw {
                Draw::Still(draw) => draw(window, cx),
                Draw::View(view) => {
                    let view = self.1.get_or_insert_with(|| view(window, cx));
                    view.clone().into_any_element()
                }
            })
        }
    }

    // gpui panics when two parts have the same id in the accessibility tree.
    #[gpui_kit::test]
    fn a_screen_reader_can_go_through_every_sample(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            tilework_gpui::init(cx);
        });
        for page in Page::all() {
            for sample in page.samples {
                // The last one is where it stopped.
                println!("{} {}", page.slug, sample.name);
                let window = cx
                    .update(|cx| gpui_kit::open_window(Default::default(), cx, |_, cx| cx.new(|_| One(*sample, None))));
                let (handle, _) = cx.foreground_executor().block_test(window).unwrap();
                let cx = VisualTestContext::from_window(handle, cx).into_mut();
                cx.run_until_parked();
                cx.simulate_accessibility_activation();
                for _ in 0..2 {
                    cx.update(|window, cx| window.render_frame(cx));
                }
            }
        }
    }
}
