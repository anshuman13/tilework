//! The list of pages. A test below fails when a public component is on none of them.

use std::cell::RefCell;
use std::collections::HashMap;

use gpui_kit::component::ElementExt;
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

use super::Gallery;

mod controls;
mod data;
mod layout;
mod over;

pub use data::CHARTS;

type Cx<'a> = Context<'a, Gallery>;

thread_local! {
    static SPOTS: RefCell<HashMap<&'static str, Bounds<Pixels>>> = RefCell::default();
}

/// `el`, which a picture finds by `name` to click or point at it.
fn spot(name: &'static str, el: impl IntoElement) -> Div {
    div().child(el).on_prepaint(move |b, _, _| {
        SPOTS.with_borrow_mut(|s| s.insert(name, b));
    })
}

/// Where the last frame drew a spot.
pub fn spot_bounds(name: &str) -> Bounds<Pixels> {
    SPOTS.with_borrow(|s| s[name])
}

/// What opens a menu, a dialog or a tooltip on a page, by the name of its spot: each gets a picture of its own.
pub enum Act {
    Click(&'static str),
    /// The button at the right end.
    ClickEnd(&'static str),
    RightClick(&'static str),
    Hover(&'static str),
}

pub struct Page {
    pub group: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    /// The public names the page shows.
    pub pieces: &'static [&'static str],
    pub draw: fn(&mut Gallery, &mut Window, &mut Cx) -> AnyElement,
    pub opens: &'static [Act],
}

const fn page(
    group: &'static str,
    name: &'static str,
    summary: &'static str,
    pieces: &'static [&'static str],
    draw: fn(&mut Gallery, &mut Window, &mut Cx) -> AnyElement,
) -> Page {
    Page {
        group,
        name,
        summary,
        pieces,
        draw,
        opens: &[],
    }
}

impl Page {
    const fn opens(mut self, opens: &'static [Act]) -> Self {
        self.opens = opens;
        self
    }
}

#[rustfmt::skip]
pub const PAGES: &[Page] = &[
    page("Basics", "Colours", "The colours of the theme in use", &["Colors", "dark", "light", "contrast::check"], layout::colours),
    page("Basics", "Type and sizes", "Text sizes, spaces and corners from the tokens", &[], layout::sizes),
    page("Basics", "Icons", "Codicons by name, and the icon of a file or folder", &["kit::icon", "kit::tile", "file_icon::icon"], layout::icons),

    page("Controls", "Button", "One primary button at most; the others are plain or quiet", &["Button"], controls::button),
    page("Controls", "Icon button", "Always with a label, which is its tooltip", &["IconButton"], controls::icon_button)
        .opens(&[Act::Hover("pin")]),
    page("Controls", "Link", "Text that goes somewhere", &["Link"], controls::link),
    page("Controls", "Page actions", "The capsules of page headers and rows", &["kit::primary", "kit::primary_off", "kit::action", "kit::button", "kit::icon_button", "kit::icon_button_off", "kit::hover_button"], controls::actions)
        .opens(&[Act::Hover("hover-row")]),
    page("Controls", "Checkbox", "On, off, or some of them", &["Checkbox", "kit::check"], controls::checkbox),
    page("Controls", "Switch", "A setting that works at once", &["Switch", "kit::toggle"], controls::switch),
    page("Controls", "Choices", "One of a few: radio buttons, segments or tabs", &["Choices", "Choice", "kit::segmented", "kit::seg_item", "kit::chip"], controls::choices),

    page("Fields", "Text", "A label, a control, and help or an error under it", &["Field", "kit::field", "kit::search"], controls::text),
    page("Fields", "Choose a value", "From a list, a calendar or a line", &["Field", "select_state"], controls::pick)
        .opens(&[Act::Click("city-box"), Act::Click("cities-box"), Act::Click("from-box")]),

    page("Marks", "Badge, tag and pill", "Counts and states in one or two words", &["Badge", "Tag", "kit::pill"], controls::badges),
    page("Marks", "Avatar", "A picture, or the first letters of a name", &["Avatar", "avatars"], controls::avatar),
    page("Marks", "Progress and waiting", "How far it is, or that it is not done", &["Progress", "Spinner", "Skeleton"], controls::progress),
    page("Marks", "Divider, keys and facts", "Small parts between and beside text", &["Divider", "kbd", "facts"], controls::small),

    page("Layout", "Page", "A title that stays over a column that scrolls", &["kit::held", "kit::page", "kit::body", "kit::column", "kit::title_bar", "kit::heading", "kit::root", "kit::side"], layout::page),
    page("Layout", "Section and card", "A label over a card, with something at its right", &["kit::section", "kit::group", "kit::card", "kit::list", "kit::round_ends"], layout::section),
    page("Layout", "Row", "A title over a muted line, with meta at the end", &["kit::row", "kit::still_row", "kit::lines", "kit::cut", "kit::meta", "kit::end", "kit::more_row", "kit::show_all", "kit::more_link", "keys::over", "keys::stop"], layout::rows),
    page("Layout", "Many rows", "Only the rows in view are built", &["in_view::rows_in_view", "in_view::list_in_view", "in_view::card_rows", "in_view::RowsInView", "in_view::LongList", "in_view::in_column", "in_view::card_row"], layout::many),
    page("Layout", "Sideways", "What scrolls sideways, and the arrow of a swipe back", &["kit::sideways", "kit::swipe_arrow"], layout::sideways),

    page("States", "Nothing here", "A group or a whole page without rows", &["kit::empty", "kit::empty_state"], layout::empty),
    page("States", "Loading and failed", "Bars after 300 ms, and one line on what went wrong", &["kit::loading", "kit::failed"], layout::failed)
        .opens(&[Act::ClickEnd("failed")]),
    page("States", "Changed twice", "Another device changed the text being typed", &["kit::changed"], layout::changed),
    page("States", "Note", "What an action did, at the foot of the page", &["kit::note", "kit::noted"], layout::note),
    page("States", "Banner", "Something to know about the whole page", &["Banner", "Tone"], over::banner),
    page("States", "Toasts", "What was done, for a few seconds", &["Toasts", "Toast"], over::toasts)
        .opens(&[Act::Click("toast-all")]),

    page("Navigation", "Breadcrumbs", "The way to this page", &["nav::Breadcrumbs"], over::breadcrumbs),
    page("Navigation", "Pagination", "A long list in parts", &["nav::Pagination", "nav::load_more"], over::pagination),
    page("Navigation", "Accordion", "Parts that open under their titles", &["nav::Accordion"], over::accordion),
    page("Navigation", "Tree", "Folders and files, with the arrow keys", &["nav::tree"], over::tree),

    page("Over the page", "Modal", "A dialog or a panel at the side, with your own content", &["Modal"], over::modal)
        .opens(&[Act::Click("ask-modal"), Act::Click("ask-side")]),
    page("Over the page", "Question", "Asks before something is done", &["dialog::dialog", "dialog::Dialog"], over::question)
        .opens(&[Act::Click("ask-move"), Act::Click("ask-delete")]),
    page("Over the page", "Menu", "The actions of a row or page, and filters", &["menu::button", "menu::button_on", "menu::select", "menu::count", "menu::more", "menu::filter", "menu::on_right_click", "menu::Entry", "kit::menu_item"], over::menus)
        .opens(&[Act::Click("menu-more"), Act::Click("menu-filter"), Act::Click("menu-keys"), Act::Hover("oslo"), Act::RightClick("oslo")]),
    page("Over the page", "Popover and tooltip", "More, at a click or while the pointer rests", &["popover", "hover_card", "kit::Tip"], over::popovers)
        .opens(&[Act::Click("popover"), Act::Hover("hover-card"), Act::Hover("tip")]),

    page("Data", "Line chart", "Values over real dates; the pointer or the arrow keys read a day", &["chart::chart", "chart::Chart", "chart::Cursor", "chart::cursor", "chart::head", "chart::head_of", "chart::spark", "chart::Series", "chart::Reading", "chart::day_text", "chart::number_text", "chart::percent_text"], data::charts)
        .opens(&[Act::Hover("two")]),
    page("Data", "Table", "Headings that sort, with the rows in view built", &["table::table", "table::Table", "table::Column", "table::Row", "table::Sort", "table::number"], data::table),
];

fn stack() -> Div {
    div().flex().flex_col().gap(tokens::SPACE_12)
}

fn line() -> Div {
    div().flex().flex_wrap().items_center().gap(tokens::SPACE_12)
}

/// One case of a page, under its name.
fn case(name: &'static str, body: impl IntoElement, cx: &App) -> Div {
    kit::group(kit::section(name, &Theme::of(cx).c), body)
}

/// Changes the gallery and draws it again. The closures of `cx.listener` would hold on to `cx`.
fn change<F: Fn(&mut Gallery) + 'static>(cx: &Cx, change: F) -> impl Fn(&mut App) + 'static + use<F> {
    let me = cx.entity().downgrade();
    move |cx| {
        let _ = me.update(cx, |g, cx| {
            change(g);
            cx.notify();
        });
    }
}

/// `change` at a click.
fn click<F: Fn(&mut Gallery) + 'static>(
    cx: &Cx,
    act: F,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F> {
    let act = change(cx, act);
    move |_, _, cx| act(cx)
}

/// Says under the page what was pressed.
fn press(name: &'static str, cx: &Cx) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<> {
    click(cx, move |g| g.pressed = Some(format!("Pressed {name}").into()))
}

/// Turns the one switch that the pages share.
fn flip(cx: &Cx) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<> {
    click(cx, |g| g.on = !g.on)
}

/// Takes the one choice that the pages share.
fn choose(cx: &Cx) -> impl Fn(&usize, &mut Window, &mut App) + Clone + 'static + use<> {
    let me = cx.entity().downgrade();
    move |i, _, cx| {
        let _ = me.update(cx, |g, cx| {
            g.chosen = *i;
            cx.notify();
        });
    }
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;

    // Public, but with nothing of their own to look at.
    const NOT_DRAWN: &[&str] = &[
        "init",
        "init_with",
        "Assets",
        "DateForm",
        "Hooks",
        "Mode",
        "Palettes",
        "Strings",
        "Theme",
        "contrast::Low",
        "file_icon::Kind",
        "file_icon::folder_color",
        "file_icon::kind_of",
        "in_view::Reveal",
        "in_view::Top",
        "in_view::into_view",
        "keys::find",
        "kit::Title",
        "swipe::Swipe",
        "swipe::watch_editor",
    ];

    fn files(dir: &Path) -> Vec<PathBuf> {
        fs::read_dir(dir)
            .unwrap()
            .map(|f| f.unwrap().path())
            .flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] })
            .collect()
    }

    // The names a file gives away with `pub use`, such as `button::{Button, Link}`: what a private module shows.
    fn given(text: &str, module: &str) -> Vec<String> {
        text.split("pub use ")
            .skip(1)
            .filter_map(|s| s.split(';').next()?.trim_start_matches("crate::").strip_prefix(module))
            .filter_map(|s| s.strip_prefix("::"))
            .flat_map(|s| s.trim_matches(['{', '}']).split(','))
            .map(|name| name.trim().to_owned())
            .collect()
    }

    // Every public function and type, by the path an app writes.
    fn public() -> BTreeSet<String> {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let read = |file: &str| fs::read_to_string(src.join(file)).unwrap();
        let (lib, in_view) = (read("lib.rs"), read("in_view.rs"));
        let mut found = BTreeSet::new();
        for file in files(&src) {
            let text = fs::read_to_string(&file).unwrap();
            let path = file.strip_prefix(&src).unwrap().with_extension("");
            let module = path.iter().next().unwrap().to_str().unwrap();
            let own = text.lines().take_while(|l| *l != "#[cfg(test)]");
            let names = own.filter_map(|l| {
                let rest = ["fn ", "struct ", "enum ", "trait "]
                    .iter()
                    .find_map(|kind| l.strip_prefix("pub ")?.strip_prefix(kind))?;
                rest.split(|c: char| !c.is_alphanumeric() && c != '_').next()
            });
            for name in names {
                if module == "lib" {
                    found.insert(name.to_owned());
                } else if lib.contains(&format!("\npub mod {module};")) {
                    found.insert(format!("{module}::{name}"));
                } else if given(&lib, module).iter().any(|n| n == name) {
                    found.insert(name.to_owned());
                } else if given(&in_view, module).iter().any(|n| n == name) {
                    found.insert(format!("in_view::{name}"));
                }
            }
        }
        found
    }

    #[test]
    fn every_public_component_has_a_page() {
        let public = public();
        assert!(public.len() > 100, "{public:?}");
        let shown: BTreeSet<_> = PAGES.iter().flat_map(|p| p.pieces).copied().collect();
        let missing: Vec<_> = public
            .iter()
            .map(String::as_str)
            .filter(|name| !shown.contains(name) && !NOT_DRAWN.contains(name))
            .collect();
        assert!(missing.is_empty(), "on no page of the gallery: {missing:?}");
        let gone: Vec<_> = shown
            .iter()
            .chain(NOT_DRAWN)
            .filter(|n| !public.contains(**n))
            .collect();
        assert!(gone.is_empty(), "named here but not public: {gone:?}");
    }

    #[test]
    fn every_accent_can_be_read() {
        for i in 0..super::super::ACCENTS.len() {
            let p = super::super::palettes(i);
            for c in [p.dark, p.light] {
                let low: Vec<_> = contrast::check(&c).iter().map(ToString::to_string).collect();
                assert!(low.is_empty(), "accent {i}: {low:?}");
            }
        }
    }
}
