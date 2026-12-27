//! The components as `docs/components` tells of them: a page for each file there, with its samples. The code in the
//! pages and the pictures come from the same samples. The foundations and the
//! patterns work the same way.

use gpui_kit::prelude::*;
use gpui_kit::*;

mod docs;

mod accordion;
mod action_bar;
mod avatar;
mod badge;
mod banner;
mod bars;
mod board;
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
mod filter_bar;
mod group_header;
mod heat_map;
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
mod page_layout;
mod pagination;
mod popover;
mod progress;
mod property_chip;
mod radio_group;
mod search_field;
mod search_menu;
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
    ("filter-bar", filter_bar::SAMPLES),
    ("toolbar", toolbar::SAMPLES),
    ("action-bar", action_bar::SAMPLES),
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
    ("search-menu", search_menu::SAMPLES),
    ("command-palette", command_palette::SAMPLES),
    ("toast", toast::SAMPLES),
    ("note", note::SAMPLES),
    ("banner", banner::SAMPLES),
    ("badge", badge::SAMPLES),
    ("tag", tag::SAMPLES),
    ("property-chip", property_chip::SAMPLES),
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
    ("board", board::SAMPLES),
    ("charts", charts::SAMPLES),
    ("bars", bars::SAMPLES),
    ("heat-map", heat_map::SAMPLES),
    ("text", text::SAMPLES),
    ("page-layout", page_layout::SAMPLES),
    ("page", page::SAMPLES),
    ("window-bar", window_bar::SAMPLES),
    ("status-bar", status_bar::SAMPLES),
    ("split", split::SAMPLES),
    ("section", section::SAMPLES),
    ("group-header", group_header::SAMPLES),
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
            .min_w_0()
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
    use std::time::Duration;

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
        for page in Page::all() {
            for sample in page.samples {
                // The last one is where it stopped.
                println!("{} {}", page.slug, sample.name);
                let cx = stage(*sample, cx);
                for _ in 0..2 {
                    cx.update(|window, cx| window.render_frame(cx));
                }
            }
        }
    }

    fn stage(sample: Sample, cx: &mut TestAppContext) -> &mut VisualTestContext {
        cx.update(|cx| {
            gpui_kit::init(cx);
            tilework_gpui::init(cx);
        });
        let window =
            cx.update(|cx| gpui_kit::open_window(Default::default(), cx, move |_, cx| cx.new(|_| One(sample, None))));
        let (handle, _) = cx.foreground_executor().block_test(window).unwrap();
        let cx = VisualTestContext::from_window(handle, cx).into_mut();
        cx.run_until_parked();
        cx.update(|window, _| window.activate_window());
        cx.simulate_accessibility_activation();
        cx
    }

    fn tree(cx: &mut VisualTestContext) -> serde_json::Value {
        let tree = cx.update(|window, cx| {
            window.render_frame(cx);
            window.debug_a11y_tree_json().unwrap()
        });
        serde_json::from_str(&tree).unwrap()
    }

    // The id and the name of what has the focus.
    fn focused(cx: &mut VisualTestContext) -> (String, String) {
        let tree = tree(cx);
        let id = tree["gpui_focus"].as_str().unwrap_or_default();
        let name = tree["nodes"][id]["aria"]["label"].as_str().unwrap_or_default();
        (id.to_owned(), name.to_owned())
    }

    fn press(key: &'static str, cx: &mut VisualTestContext) {
        cx.simulate_keystrokes(key);
        // Enter and Space click when they are let go.
        let keystroke = Keystroke::parse(key).unwrap();
        cx.simulate_event(KeyUpEvent { keystroke });
        cx.run_until_parked();
    }

    #[gpui_kit::test]
    fn tab_reaches_every_button_of_the_foundations_and_patterns(cx: &mut TestAppContext) {
        for page in Page::all().into_iter().filter(|p| p.kind != "components") {
            for sample in page.samples {
                let cx = stage(*sample, cx);
                // One that repeats is where Tab came round.
                let mut stops = vec![];
                loop {
                    cx.update(|window, cx| window.focus_next(cx));
                    let (id, _) = focused(cx);
                    if stops.contains(&id) {
                        break;
                    }
                    stops.push(id);
                }
                let tree = tree(cx);
                let missed: Vec<_> = tree["nodes"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .filter(|(id, node)| node["aria"]["role"] == "Button" && !stops.contains(id))
                    // Escape does the same as the cross of a search field.
                    .filter(|(_, node)| node["aria"]["label"] != "Clear")
                    .collect();
                assert!(missed.is_empty(), "{} {}: {missed:?}", page.slug, sample.name);
            }
        }
    }

    #[gpui_kit::test]
    fn finding_says_how_many_hotels_fit(cx: &mut TestAppContext) {
        let page = Page::all().into_iter().find(|p| p.slug == "finding").unwrap();
        let cx = stage(page.samples[0], cx);
        let news = |cx: &mut VisualTestContext| -> Vec<String> {
            let tree = tree(cx);
            let nodes = tree["nodes"].as_object().unwrap().values();
            nodes
                .filter(|n| n["aria"]["role"] == "Status")
                .map(|n| n["aria"]["label"].as_str().unwrap().to_owned())
                .collect()
        };
        let wait = |ms: u64, cx: &mut VisualTestContext| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.run_until_parked();
        };
        wait(2000, cx);
        assert!(news(cx).is_empty());
        press("tab", cx);
        for letter in ["s", "t", "a"] {
            cx.simulate_input(letter);
            wait(200, cx);
            assert!(news(cx).is_empty(), "said at {letter}");
        }
        wait(1000, cx);
        assert_eq!(news(cx), ["1 hotel"]);
        cx.simulate_input("x");
        wait(1000, cx);
        assert_eq!(news(cx), ["0 hotels"]);
    }

    #[gpui_kit::test]
    fn the_photos_are_picked_with_the_keys(cx: &mut TestAppContext) {
        let page = Page::all().into_iter().find(|p| p.slug == "selection").unwrap();
        let cx = stage(page.samples[0], cx);
        let all = if cfg!(target_os = "macos") { "cmd-a" } else { "ctrl-a" };
        press("tab", cx);
        for (key, n) in [(all, 4), ("escape", 0), ("end", 0), ("space", 1), ("shift-home", 4)] {
            press(key, cx);
            let tree = tree(cx).to_string();
            assert!(tree.contains(&format!("{n} picked")), "{key}: {tree}");
        }
    }

    #[gpui_kit::test]
    fn the_focus_has_a_place_when_what_had_it_goes(cx: &mut TestAppContext) {
        let runs: [(_, _, &[&'static str], _); 9] = [
            ("deleting", "undo", &["tab", "enter"], "Archive"),
            // The last row, and then Undo.
            ("deleting", "undo", &["tab", "tab", "tab", "enter"], "Archive"),
            (
                "deleting",
                "undo",
                &["tab", "tab", "tab", "enter", "tab", "enter"],
                "Archive",
            ),
            // The first row goes down, and then up again.
            (
                "reordering",
                "example",
                &["tab", "enter", "down", "enter", "enter", "down", "enter"],
                "More for Oslo",
            ),
            ("saving", "form", &["tab", "a", "tab", "enter"], "Name"),
            ("saving", "form", &["tab", "a", "tab", "tab", "enter"], "Name"),
            ("load-more", "example", &["tab", "enter"], "Tromsø"),
            ("tag", "example", &["tab", "enter"], "Remove Winter"),
            ("tag", "example", &["tab", "tab", "enter"], "Remove Family"),
        ];
        for (slug, name, keys, to) in runs {
            let page = Page::all().into_iter().find(|p| p.slug == slug).unwrap();
            let sample = page.samples.iter().find(|s| s.name == name).unwrap();
            let cx = stage(*sample, cx);
            for key in keys {
                press(key, cx);
            }
            assert_eq!(focused(cx).1, to, "{slug} {keys:?}");
        }
    }
}
