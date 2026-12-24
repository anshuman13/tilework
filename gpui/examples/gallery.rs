//! The foundations, every component and the patterns, each on a page of its own: `cargo run --example gallery`.
//! With `-- --docs` it writes the pictures, the code and the API of the pages in `docs` instead, and shows no window.
//! With `-- --window button shots` it draws each tab of that page into a folder, and with `--narrow` as wide as in the
//! smallest window.

use std::collections::{HashMap, HashSet};

use gpui_kit::component::button::{Button as Plain, ButtonVariants};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

#[path = "gallery/components/mod.rs"]
mod components;
#[path = "gallery/foundations/mod.rs"]
mod foundations;
#[cfg(test)]
#[path = "gallery/narrow.rs"]
mod narrow;
#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "gallery/patterns/mod.rs"]
mod patterns;
#[cfg(test)]
#[path = "gallery/presses.rs"]
mod presses;
#[path = "gallery/reader.rs"]
mod reader;
#[cfg(test)]
#[path = "gallery/rings.rs"]
mod rings;
#[path = "gallery/shots.rs"]
mod shots;

use components::{Draw, Part, Sample, Tab};

const WINDOW: Size<Pixels> = size(px(1280.), px(860.));
// Every page holds up in it.
const SMALLEST: Size<Pixels> = size(px(620.), px(480.));
// The column of a page, with its sides.
const COLUMN_W: Pixels = px(704.);
const TOP: Pixels = px(64.);
// The least heights of the first sample of a page, of the ones after it, and of two side by side.
const FIRST_H: Pixels = px(200.);
const LATER_H: Pixels = px(136.);
const PAIR_H: Pixels = px(120.);
const HALF_W: Pixels = px(240.);
// The room of the window buttons, which stand over the list on a Mac.
const BAR_H: Pixels = px(36.);
const MODES: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];
const MODE_NAMES: [&str; 3] = ["System", "Light", "Dark"];
const NOTHING: &str = "Nothing has that name";
const ACCENTS: [&str; 3] = ["Violet", "Gold", "Teal"];

actions!(gallery, [Quit]);

/// The colours of the library with another accent.
fn palettes(accent: usize) -> Palettes {
    let with = |c: Colors| {
        let accent = match accent {
            1 => c.hue_amber,
            2 => c.hue_teal,
            _ => return c,
        };
        Colors { accent, ..c }
    };
    Palettes {
        dark: with(dark()),
        light: with(light()),
    }
}

struct Gallery {
    at: usize,
    // Which part of the page shows.
    tab: usize,
    docs: Vec<components::Page>,
    // The samples that hold what the user did, by their page and name.
    views: HashMap<(&'static str, &'static str), AnyView>,
    mode: usize,
    accent: usize,
    // What the list of pages is narrowed to.
    words: Entity<InputState>,
    // Whether the window buttons stand over the list.
    bar: bool,
    scroll: ScrollHandle,
    // The samples whose code shows.
    codes: HashSet<(&'static str, &'static str)>,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |g, window, cx| g.dress(window, cx))
            .detach();
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a page").clean_on_escape());
        cx.subscribe(&words, |g, words, event, cx| match event {
            InputEvent::Change => cx.notify(),
            InputEvent::PressEnter { .. } => {
                let words = words.read(cx).value();
                let found = components::find(&g.docs, &words);
                if let Some(first) = found.first().filter(|_| !words.trim().is_empty()) {
                    g.open(*first, cx);
                }
            }
            _ => {}
        })
        .detach();
        cx.observe_global::<reader::Asked>(|g, cx| {
            let slug = &cx.global::<reader::Asked>().0;
            if let Some(at) = g.docs.iter().position(|p| p.slug == slug) {
                g.open(at, cx);
            }
        })
        .detach();
        Self {
            at: 0,
            tab: 0,
            docs: components::Page::all(),
            views: HashMap::new(),
            mode: 0,
            accent: 0,
            words,
            bar: false,
            scroll: ScrollHandle::new(),
            codes: HashSet::new(),
        }
    }

    fn dress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Theme::follow(MODES[self.mode], window.appearance(), cx);
        Theme::set(palettes(self.accent), cx);
        Theme::sync_components(window, cx);
    }

    fn open(&mut self, at: usize, cx: &mut Context<Self>) {
        self.at = at;
        self.tab = 0;
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn side(&self, cx: &mut Context<Self>) -> Sidebar {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value();
        let words = words.trim();
        let mut groups: Vec<(SharedString, Vec<SideItem>)> = vec![];
        let found = components::find(&self.docs, words);
        let count = match found.len() {
            0 => NOTHING.to_owned(),
            1 => "1 page".to_owned(),
            n => format!("{n} pages"),
        };
        for i in found {
            let page = &self.docs[i];
            // What is found stands in the order of how well it fits, without groups.
            let group = if words.is_empty() {
                SharedString::from(page.group.clone())
            } else {
                SharedString::default()
            };
            let item = SideItem::new(("page", i), page.title.clone())
                .on(i == self.at)
                .on_click(cx.listener(move |g, _, _, cx| g.open(i, cx)));
            match groups.last_mut() {
                Some((last, items)) if *last == group => items.push(item),
                _ => groups.push((group, vec![item])),
            }
        }
        let name = div()
            .px(tokens::SPACE_8)
            .when(self.bar, |d| d.pt(BAR_H - tokens::SPACE_12))
            .text_size(tokens::TEXT_TITLE)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c.fg_strong)
            .child("Tilework");
        let side = if words.is_empty() {
            Sidebar::new("pages", "Pages").folds()
        } else {
            Sidebar::new("found", "Found pages")
        };
        let side = side.head(name).head(
            kit::search(&self.words, &c)
                .h(tokens::H_CONTROL)
                .px(tokens::SPACE_8)
                .border_color(transparent_black())
                .bg(c.card)
                .child(kit::tell("found", count)),
        );
        let side = if groups.is_empty() {
            side.group(NOTHING, [])
        } else {
            groups
                .into_iter()
                .fold(side, |side, (title, items)| side.group(title, items))
        };
        side.foot(self.appearance(cx))
    }

    // Light or dark and the accent, behind one button.
    fn appearance(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let c = Theme::of(cx).c;
        let gallery = cx.weak_entity();
        let (mode, accent) = (self.mode, self.accent);
        Plain::new("appearance")
            .ghost()
            .w_full()
            .h(tokens::H_NAV)
            .px(tokens::SPACE_8)
            .text_color(c.fg_muted)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .text_size(tokens::TEXT_SMALL)
                    .child(kit::icon("color-mode", tokens::ICON, c.fg_muted))
                    .child("Appearance"),
            )
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |menu, _, _| {
                let item = |name: &'static str, on: bool, set: fn(&mut Self, usize), i: usize| {
                    let gallery = gallery.clone();
                    PopupMenuItem::new(name).checked(on).on_click(move |_, window, cx| {
                        // The window can be gone by now.
                        let _ = gallery.update(cx, |g, cx| {
                            set(g, i);
                            g.dress(window, cx);
                            cx.notify();
                        });
                    })
                };
                let menu = (0..MODES.len()).fold(menu, |menu, i| {
                    menu.item(item(MODE_NAMES[i], i == mode, |g, i| g.mode = i, i))
                });
                (0..ACCENTS.len()).fold(menu.separator(), |menu, i| {
                    menu.item(item(ACCENTS[i], i == accent, |g, i| g.accent = i, i))
                })
            })
    }

    fn sample(
        &mut self,
        slug: &'static str,
        sample: &Sample,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match sample.draw {
            Draw::Still(draw) => draw(window, cx),
            Draw::View(view) => {
                let view = self
                    .views
                    .entry((slug, sample.name))
                    .or_insert_with(|| view(window, cx));
                view.clone().into_any_element()
            }
        }
    }

    // The page that shows: its title, what it is about, its tabs and the one that is open.
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        Theme::sync_menus(window, cx);
        let c = Theme::of(cx).c;
        let page = self.docs[self.at].clone();
        let names = page.tabs.iter().map(|t| t.name.clone());
        let tabs = Choices::tabs("tabs", "Parts of the page", names, self.tab).on_pick(cx.listener(|g, at, _, cx| {
            g.tab = *at;
            g.scroll.set_offset(Point::default());
            cx.notify();
        }));
        let tabs = div().pt(tokens::SPACE_24).pb(tokens::SPACE_32).child(tabs);
        div()
            .flex()
            .flex_col()
            .child(kit::title_bar(page.title.clone(), Some(page.summary.clone()), &c))
            .child(if page.tabs.len() > 1 {
                tabs
            } else {
                div().h(tokens::SPACE_32)
            })
            .child(self.tab(&page, &page.tabs[self.tab], window, cx))
    }

    // The headings of a tab, each over its parts.
    fn tab(&mut self, page: &components::Page, tab: &Tab, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let c = Theme::of(cx).c;
        let mut out = div().flex().flex_col().gap(tokens::SPACE_48);
        let is_head = |p: &Part| matches!(p, Part::Heading(_));
        let mut sections: Vec<_> = tab.parts.chunk_by(|_, next| !is_head(next)).collect();
        // When to use it stands beside what to use instead.
        let list = |parts: &[Part], name: &str| matches!(parts, [Part::Heading(h), Part::List(_)] if h == name);
        if let [when, not, ..] = sections[..]
            && list(when, "When to use")
            && list(not, "When not to use")
        {
            let halves = [when, not].map(|parts| self.section(page, parts, false, window, cx).flex_1().min_w_0());
            out = out.child(div().flex().gap(tokens::SPACE_40).children(halves));
            sections.drain(..2);
        }
        for (i, parts) in sections.into_iter().enumerate() {
            let first = i == 0 && tab.name == page.tabs[0].name;
            out = out.child(self.section(page, parts, first, window, cx));
        }
        out = out.child(self.turn(cx));
        out.text_color(c.fg)
    }

    // The pages before and after this one, in the order of the list.
    fn turn(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let c = Theme::of(cx).c;
        let card = |back: bool, at: Option<usize>| {
            let half = div().flex_1().min_w_0();
            let Some((at, page)) = at.and_then(|at| Some((at, self.docs.get(at)?))) else {
                return half;
            };
            let (id, word, arrow) = if back {
                ("previous-page", "Previous", "chevron-left")
            } else {
                ("next-page", "Next", "chevron-right")
            };
            let link = Link::new((id, at), page.title.clone()).on_click(cx.listener(move |g, _, _, cx| g.open(at, cx)));
            let arrow = kit::icon(arrow, tokens::ICON_SMALL, c.accent);
            let line = div().flex().max_w_full().items_center().gap(tokens::SPACE_4);
            let line = if back {
                line.child(arrow).child(div().min_w_0().child(link))
            } else {
                line.child(div().min_w_0().child(link)).child(arrow)
            };
            half.child(
                kit::card(&c)
                    .id(id)
                    .gap(tokens::SPACE_4)
                    .p(tokens::SPACE_16)
                    .when(!back, |d| d.items_end())
                    .cursor_pointer()
                    .hover(|d| d.bg(c.list_hover))
                    .on_click(cx.listener(move |g, _, _, cx| g.open(at, cx)))
                    .child(div().text_size(tokens::TEXT_SMALL).text_color(c.fg_muted).child(word))
                    .child(line.font_weight(FontWeight::SEMIBOLD)),
            )
        };
        div()
            .id("turn")
            .role(Role::Navigation)
            .aria_label("Previous and next page")
            .flex()
            .gap(tokens::SPACE_16)
            .child(card(true, self.at.checked_sub(1)))
            .child(card(false, Some(self.at + 1)))
    }

    fn section(
        &mut self,
        page: &components::Page,
        parts: &[Part],
        first: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let c = Theme::of(cx).c;
        let mut out = div().flex().flex_col().gap(tokens::SPACE_12);
        let mut least = if first { FIRST_H } else { LATER_H };
        let mut rest = parts;
        while let [part, others @ ..] = rest {
            // What to do beside what not to do, each under its picture.
            if let [
                Part::Sample(good, None),
                Part::Advice(does),
                Part::Sample(bad, None),
                Part::Advice(donts),
                after @ ..,
            ] = rest
            {
                let halves = [(good, does), (bad, donts)].map(|(name, lines)| {
                    // Under each other when there is no room for both.
                    div()
                        .flex()
                        .flex_col()
                        .flex_grow_1()
                        .flex_basis(HALF_W)
                        .min_w_0()
                        .gap(tokens::SPACE_8)
                        .child(self.stage(page, name, None, PAIR_H, window, cx))
                        .child(reader::advice(page, name, lines, cx))
                });
                out = out.child(div().flex().flex_wrap().gap(tokens::SPACE_16).children(halves));
                rest = after;
                continue;
            }
            rest = others;
            // Its own among the tabs, headings and parts.
            let id = format!("{}-{:p}", self.tab, part);
            out = out.child(match part {
                Part::Heading(title) => reader::heading(title, &c).into_any_element(),
                Part::Text(text) => reader::text(page, &id, text, &c),
                Part::List(lines) => reader::list(page, &id, lines),
                Part::Advice(lines) => reader::advice(page, &id, lines, cx),
                Part::Code(code) => reader::code(page, &id, code, cx),
                Part::Api(rows) => reader::api(page, &id, rows, cx),
                Part::Sample(name, code) => {
                    let stage = self.stage(page, name, code.as_deref(), least, window, cx);
                    least = LATER_H;
                    stage
                }
            });
        }
        out
    }

    // A sample that works, on a quiet ground, and its code under it when asked for.
    fn stage(
        &mut self,
        page: &components::Page,
        name: &str,
        code: Option<&str>,
        least: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let sample = page.samples.iter().find(|s| s.name == name);
        let sample = sample.unwrap_or_else(|| panic!("{} has no sample {name}", page.slug));
        let of = (page.slug, sample.name);
        let drawn = self.sample(page.slug, sample, window, cx);
        if sample.bare {
            return div().id(of.1).child(drawn).into_any_element();
        }
        let c = Theme::of(cx).c;
        let shown = self.codes.contains(&of);
        let show = code.map(|_| {
            let label = if shown { "Hide code" } else { "Code" };
            let show = Plain::new("code")
                .ghost()
                .text_color(c.fg_muted)
                .child(div().text_size(tokens::TEXT_SMALL).child(label))
                .on_click(cx.listener(move |g, _, _, cx| {
                    if !g.codes.remove(&of) {
                        g.codes.insert(of);
                    }
                    cx.notify();
                }));
            div()
                .absolute()
                .right(tokens::SPACE_4)
                .bottom(tokens::SPACE_4)
                .child(show)
        });
        let ground = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .min_h(least)
            .px(tokens::SPACE_24)
            .py(if code.is_some() {
                tokens::SPACE_40
            } else {
                tokens::SPACE_24
            })
            .rounded(tokens::R_CARD)
            .bg(c.surf_sidebar)
            .child(sample.sized(drawn))
            .children(show);
        let code = code.filter(|_| shown).map(|code| {
            let id = format!("{}-{}-code", of.0, of.1);
            code_block(id, code.to_owned(), "rust", &c)
        });
        div()
            .id(of.1)
            .flex()
            .flex_col()
            .gap(tokens::SPACE_8)
            .child(ground)
            .children(code)
            .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let column = div()
            .w_full()
            .max_w(COLUMN_W)
            .mx_auto()
            .px(tokens::SPACE_32)
            .pt(TOP)
            .pb(tokens::SPACE_48)
            .child(self.content(window, cx));
        let shown = kit::page("shown", column).track_scroll(&self.scroll);
        kit::root(&c)
            .child(self.side(cx))
            .child(div().flex_1().min_w_0().h_full().child(shown))
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => run(),
        ["--docs"] => {
            components::write();
            shots::write(&[]);
            shots::write_window("button");
        }
        ["--window", page, dir] => shots::write_tabs(page, dir),
        ["--narrow", page, dir] => shots::write_narrow(page, dir),
        // Only the pictures of these pages.
        ["--docs", ..] => {
            components::write();
            shots::write(&args[1..]);
        }
        _ => {
            eprintln!("gallery [--docs [<page>...] | --window <page> <folder> | --narrow <page> <folder>]");
            std::process::exit(2);
        }
    }
}

fn run() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
        // Only `load` knows which key "secondary" is on this system.
        cx.bind_keys(KeyBinding::load("secondary-q", Box::new(Quit), None, false, None, cx));
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, WINDOW, cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(SMALLEST),
            titlebar: Some(TitlebarOptions {
                title: Some("Tilework".into()),
                appears_transparent: cfg!(target_os = "macos"),
                ..Default::default()
            }),
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            Theme::sync_components(window, cx);
            cx.new(|cx| Gallery {
                bar: cfg!(target_os = "macos"),
                ..Gallery::new(window, cx)
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use core::prelude::v1::test;

    use gpui_kit::test::TestWindowExt;

    use super::*;

    fn open(cx: &mut TestAppContext) -> (Entity<Gallery>, &mut VisualTestContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            tilework_gpui::init(cx);
        });
        let window = cx.update(|cx| {
            open_window(Default::default(), cx, |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            })
        });
        let (handle, gallery) = cx.foreground_executor().block_test(window).unwrap();
        let cx = VisualTestContext::from_window(handle, cx).into_mut();
        cx.run_until_parked();
        (gallery, cx)
    }

    fn shown(gallery: &Entity<Gallery>, cx: &mut VisualTestContext) -> &'static str {
        gallery.read_with(cx, |g, _| g.docs[g.at].slug)
    }

    #[gpui_kit::test]
    fn enter_opens_the_first_page_found_and_escape_clears(cx: &mut TestAppContext) {
        let (gallery, cx) = open(cx);
        let words = gallery.read_with(cx, |g, _| g.words.clone());
        cx.update(|window, cx| {
            window.activate_window();
            words.update(cx, |words, cx| words.focus(window, cx));
        });
        let first = shown(&gallery, cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(shown(&gallery, cx), first);
        cx.simulate_input("modal");
        cx.simulate_keystrokes("enter");
        assert_eq!(shown(&gallery, cx), "dialog");
        cx.simulate_keystrokes("escape");
        assert_eq!(words.read_with(cx, |words, _| words.value()), "");
        assert_eq!(shown(&gallery, cx), "dialog");
    }

    #[gpui_kit::test]
    fn the_search_says_how_many_pages_it_found(cx: &mut TestAppContext) {
        let (gallery, cx) = open(cx);
        let words = gallery.read_with(cx, |g, _| g.words.clone());
        cx.update(|window, cx| {
            window.activate_window();
            words.update(cx, |words, cx| words.focus(window, cx));
        });
        cx.simulate_accessibility_activation();
        let mut news = |typed: &str| -> Vec<String> {
            cx.simulate_input(typed);
            cx.executor().advance_clock(std::time::Duration::from_secs(1));
            cx.run_until_parked();
            let tree = cx.update(|window, cx| {
                window.render_frame(cx);
                window.debug_a11y_tree_json().unwrap()
            });
            let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
            let nodes = tree["nodes"].as_object().unwrap().values();
            nodes
                .filter(|n| n["aria"]["role"] == "Status")
                .map(|n| n["aria"]["label"].as_str().unwrap().to_owned())
                .collect()
        };
        assert!(news("").is_empty());
        assert_eq!(news("wcag"), ["1 page"]);
        assert_eq!(news("x"), [NOTHING]);
    }

    #[gpui_kit::test]
    fn the_next_page_opens_from_its_link(cx: &mut TestAppContext) {
        let (gallery, cx) = open(cx);
        let (slug, title) = gallery.update(cx, |g, cx| {
            g.at = g.docs.iter().position(|p| p.slug == "dialog").unwrap();
            g.tab = 1;
            cx.notify();
            let next = &g.docs[g.at + 1];
            (next.slug, next.title.clone())
        });
        cx.run_until_parked();
        cx.update(|window, _| window.activate_window());
        cx.simulate_accessibility_activation();
        // Tab goes on to the link, wherever it stands among the stops of the window.
        let on_link = (0..60).any(|_| {
            let tree = cx.update(|window, cx| {
                window.focus_next(cx);
                window.render_frame(cx);
                window.debug_a11y_tree_json().unwrap()
            });
            let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
            let node = &tree["nodes"][tree["gpui_focus"].as_str().unwrap_or_default()]["aria"];
            node["role"] == "Link" && node["label"] == title.as_str()
        });
        assert!(on_link, "no link to {title}");
        cx.simulate_keystrokes("enter");
        // A press is done when the key is let go.
        let keystroke = Keystroke::parse("enter").unwrap();
        cx.simulate_event(KeyUpEvent { keystroke });
        assert_eq!(shown(&gallery, cx), slug);
        assert_eq!(gallery.read_with(cx, |g, _| g.tab), 0);
    }

    #[gpui_kit::test]
    fn a_link_in_a_text_opens_its_page(cx: &mut TestAppContext) {
        let (gallery, cx) = open(cx);
        cx.update(|_, cx| cx.set_global(reader::Asked("sheet".to_owned())));
        cx.run_until_parked();
        assert_eq!(shown(&gallery, cx), "sheet");
    }

    #[gpui_kit::test]
    fn tab_brings_the_next_page_into_view(cx: &mut TestAppContext) {
        let (gallery, cx) = open(cx);
        cx.simulate_resize(size(px(1280.), px(600.)));
        let last = gallery.update(cx, |g, cx| {
            g.at = g.docs.iter().position(|p| p.slug == "table").unwrap();
            g.tab = 1;
            cx.notify();
            g.docs[g.at + 1].title.clone()
        });
        cx.run_until_parked();
        cx.update(|window, _| window.activate_window());
        cx.simulate_accessibility_activation();
        let scroll = gallery.read_with(cx, |g, _| g.scroll.clone());
        // How far the foot of the page is below the window.
        let below = || scroll.max_offset().y + scroll.offset().y;
        assert!(below() > tokens::SPACE_48, "the page is not longer than the window");
        let on_link = (0..60).any(|_| {
            cx.simulate_keystrokes("tab");
            let tree = cx.update(|window, cx| {
                window.render_frame(cx);
                window.debug_a11y_tree_json().unwrap()
            });
            let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
            let node = &tree["nodes"][tree["gpui_focus"].as_str().unwrap_or_default()]["aria"];
            node["role"] == "Link" && node["label"] == last.as_str()
        });
        assert!(on_link, "no link to {last}");
        // The link stands over the padding of its card and of the page.
        assert!(
            below() <= tokens::SPACE_48 + tokens::SPACE_16 + tokens::LINE,
            "{} below",
            below()
        );
    }

    #[test]
    fn every_accent_can_be_read() {
        for i in 0..ACCENTS.len() {
            let p = palettes(i);
            for c in [p.dark, p.light] {
                let low: Vec<_> = contrast::check(&c).iter().map(ToString::to_string).collect();
                assert!(low.is_empty(), "accent {i}: {low:?}");
            }
        }
    }
}
