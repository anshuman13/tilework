//! Every component on a page of its own: `cargo run --example gallery`.
//! With `-- --docs` it writes the pictures, the code and the API of the pages in `docs/components` instead, and shows no
//! window.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui_kit::base::ElementExt;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::*;

#[path = "gallery/components/mod.rs"]
mod components;
#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "gallery/patterns/mod.rs"]
mod patterns;
#[path = "gallery/reader.rs"]
mod reader;
#[path = "gallery/shots.rs"]
mod shots;
#[path = "gallery/theme.rs"]
mod theme;

use components::{Draw, Part, Sample};
use theme::EXTRAS;

// The list of the page's headings, and the window that has room for it.
const TOC_W: Pixels = px(200.);
const WIDE: Pixels = px(1160.);
// The room of the window buttons, which stand over the list on a Mac.
const BAR_H: Pixels = px(36.);
const MODES: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];
const ACCENTS: [&str; 3] = ["Blue", "Gold", "Violet"];

actions!(gallery, [Quit]);

/// The colours of the library with another accent.
fn palettes(accent: usize) -> Palettes {
    let with = |c: Colors| {
        let accent = match accent {
            1 => c.accent_2,
            2 => c.hue_violet,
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
    // First the components of `docs`, then `EXTRAS`.
    at: usize,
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
    // Where each heading of the page was drawn.
    tops: Rc<RefCell<HashMap<String, Pixels>>>,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |g, window, cx| g.dress(window, cx))
            .detach();
        let words = cx.new(|cx| InputState::new(window, cx).placeholder("Find a component"));
        cx.subscribe(&words, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self {
            at: 0,
            docs: components::Page::all(),
            views: HashMap::new(),
            mode: 0,
            accent: 0,
            words,
            bar: false,
            scroll: ScrollHandle::new(),
            codes: HashSet::new(),
            tops: Rc::default(),
        }
    }

    fn dress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Theme::follow(MODES[self.mode], window.appearance(), cx);
        Theme::set(palettes(self.accent), cx);
        Theme::sync_components(window, cx);
    }

    fn open(&mut self, at: usize, cx: &mut Context<Self>) {
        self.at = at;
        self.tops.borrow_mut().clear();
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn side(&self, cx: &mut Context<Self>) -> Sidebar {
        let c = Theme::of(cx).c;
        let words = self.words.read(cx).value().trim().to_lowercase();
        let docs = self
            .docs
            .iter()
            .map(|p| (p.group.clone().into(), p.title.clone().into()));
        let more = EXTRAS.iter().map(|p| (theme::GROUP.into(), p.name.into()));
        let all: Vec<(SharedString, SharedString)> = docs.chain(more).collect();
        let mut groups: Vec<(SharedString, Vec<SideItem>)> = vec![];
        for (i, (group, name)) in all.into_iter().enumerate() {
            if !name.to_lowercase().contains(&words) {
                continue;
            }
            let item = SideItem::new(("page", i), name)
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
        let mode = cx.listener(|g, i: &usize, window, cx| {
            g.mode = *i;
            g.dress(window, cx);
        });
        let modes = Choices::segments("mode", "Colours", ["System", "Light", "Dark"], self.mode).on_pick(mode);
        // What is found shows at once, so its groups do not fold.
        let side = if words.is_empty() {
            Sidebar::new("pages", "Pages").folds()
        } else {
            Sidebar::new("found", "Found pages")
        };
        let side = side
            .head(name)
            .head(kit::search(&self.words, &c).h(tokens::H_CONTROL + tokens::SPACE_4));
        let side = if groups.is_empty() {
            side.group("Nothing has that name", [])
        } else {
            groups
                .into_iter()
                .fold(side, |side, (title, items)| side.group(title, items))
        };
        side.foot(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(tokens::SPACE_12)
                .child(modes)
                .child(self.accents(cx)),
        )
    }

    // The accents, each as a dot in its colour.
    fn accents(&self, cx: &mut Context<Self>) -> Div {
        let Theme { dark, c, .. } = *Theme::of(cx);
        let dots = (0..ACCENTS.len()).map(|i| {
            let of = palettes(i);
            let color = if dark { of.dark.accent } else { of.light.accent };
            let line = if i == self.accent { color } else { transparent_black() };
            div()
                .id(("accent", i))
                .role(Role::RadioButton)
                .aria_label(ACCENTS[i])
                .aria_toggled((i == self.accent).into())
                .tab_index(0)
                .key_context(keys::CONTROL)
                .cursor_pointer()
                .p(tokens::SPACE_2)
                .rounded_full()
                .border_1()
                .border_color(line)
                .focus_visible(move |d| d.border_color(c.focus))
                .child(div().size(tokens::ICON).rounded_full().bg(color))
                .on_click(cx.listener(move |g, _, window, cx| {
                    g.accent = i;
                    g.dress(window, cx);
                }))
        });
        div().flex().gap(tokens::SPACE_8).children(dots)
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

    // The page that shows: its title, what it is about, its body and its headings.
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> (SharedString, String, Div, Vec<String>) {
        Theme::sync_menus(window, cx);
        let Some(page) = self.docs.get(self.at).cloned() else {
            let page = &EXTRAS[self.at - self.docs.len()];
            return (
                page.name.into(),
                page.summary.into(),
                div().child((page.draw)(cx)),
                vec![],
            );
        };
        let mut body = div().flex().flex_col().gap(tokens::SPACE_16);
        let mut heads = vec![];
        for (i, part) in page.parts.iter().enumerate() {
            body = body.child(match part {
                Part::Heading(title) => {
                    heads.push(title.clone());
                    self.heading(title, i == 0, cx)
                }
                Part::Text(text) => reader::text(&page, i, text),
                Part::Advice(lines) => reader::advice(&page, i, lines, cx),
                Part::Code(code) => reader::code(&page, i, code, cx),
                Part::Api(rows) => reader::api(&page, rows, cx),
                Part::Sample(name, code) => {
                    let sample = page.samples.iter().find(|s| s.name == name);
                    let sample = sample.unwrap_or_else(|| panic!("{} has no sample {name}", page.slug));
                    let drawn = self.sample(page.slug, sample, window, cx);
                    self.framed((page.slug, sample.name), drawn, code.as_deref(), cx)
                }
            });
        }
        let also = page.related.iter().filter_map(|slug| {
            let at = self.docs.iter().position(|p| p.slug == slug)?;
            let name = self.docs[at].title.clone();
            Some(Link::new(("related", at), name).on_click(cx.listener(move |g, _, _, cx| g.open(at, cx))))
        });
        let also = div().flex().flex_wrap().gap(tokens::SPACE_16).children(also);
        let body = body.child(self.heading("See also", false, cx)).child(also);
        heads.push("See also".into());
        (page.title.clone().into(), page.summary.clone(), body, heads)
    }

    // A heading that tells where it is, for the list at the right.
    fn heading(&self, title: &str, first: bool, cx: &App) -> AnyElement {
        let (tops, name) = (self.tops.clone(), title.to_owned());
        reader::heading(title, first, &Theme::of(cx).c)
            .on_prepaint(move |b, _, _| {
                tops.borrow_mut().insert(name.clone(), b.top());
            })
            .into_any_element()
    }

    // A sample that works, over its code.
    fn framed(
        &self,
        of: (&'static str, &'static str),
        drawn: AnyElement,
        code: Option<&str>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = Theme::of(cx).c;
        let shown = self.codes.contains(&of);
        let foot = code.map(|code| {
            let label = if shown { "Hide code" } else { "Show code" };
            let show = Link::new("show-code", label).on_click(cx.listener(move |g, _, _, cx| {
                if !g.codes.remove(&of) {
                    g.codes.insert(of);
                }
                cx.notify();
            }));
            let id = format!("{}-{}-code", of.0, of.1);
            div()
                .border_t_1()
                .border_color(c.border)
                .child(
                    div()
                        .flex()
                        .px(tokens::SPACE_16)
                        .py(tokens::SPACE_8)
                        .text_size(tokens::TEXT_SMALL)
                        .child(show),
                )
                .when(shown, |d| {
                    d.child(div().px(tokens::SPACE_12).pb(tokens::SPACE_12).child(code_block(
                        id,
                        code.to_owned(),
                        "rust",
                        &c,
                    )))
                })
        });
        div()
            .id(of.1)
            .rounded(tokens::R_CARD)
            .border_1()
            .border_color(c.border_card)
            .child(div().p(tokens::SPACE_24).child(drawn))
            .children(foot)
            .into_any_element()
    }

    // The headings of the page, of which the one that is read stands out.
    fn on_this_page(&self, heads: Vec<String>, cx: &mut Context<Self>) -> Div {
        let c = Theme::of(cx).c;
        let top = self.scroll.bounds().top();
        let tops = self.tops.borrow();
        let end = self.scroll.offset().y <= -self.scroll.max_offset().y + px(1.) && self.scroll.offset().y < px(0.);
        let read = if end {
            heads.len().saturating_sub(1)
        } else {
            let seen = |head: &String| tops.get(head).is_some_and(|y| *y <= top + tokens::SPACE_48);
            heads.iter().rposition(seen).unwrap_or(0)
        };
        let rows = heads.into_iter().enumerate().map(|(i, head)| {
            let on = i == read;
            let to = head.clone();
            div()
                .id(("head", i))
                .pl(tokens::SPACE_12)
                .py(tokens::SPACE_4)
                .border_l_2()
                .border_color(if on { c.accent } else { c.border })
                .cursor_pointer()
                .text_color(if on { c.accent } else { c.fg_muted })
                .hover(|d| d.text_color(c.fg_strong))
                .child(head)
                .on_click(cx.listener(move |g, _, _, cx| {
                    if let Some(y) = g.tops.borrow().get(&to) {
                        let mut offset = g.scroll.offset();
                        offset.y += g.scroll.bounds().top() - *y;
                        offset.y = offset.y.max(-g.scroll.max_offset().y).min(px(0.));
                        g.scroll.set_offset(offset);
                    }
                    cx.notify();
                }))
        });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(TOC_W)
            .pt(tokens::SPACE_32)
            .pr(tokens::SPACE_24)
            .text_size(tokens::TEXT_SMALL)
            .child(
                div()
                    .pb(tokens::SPACE_8)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c.fg_strong)
                    .child("On this page"),
            )
            .children(rows)
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (title, summary, content, heads) = self.content(window, cx);
        let head = kit::title_bar(title, Some(summary), &c);
        let shown = kit::page("shown", kit::body().child(content)).track_scroll(&self.scroll);
        let wide = window.viewport_size().width >= WIDE && !heads.is_empty();
        kit::root(&c)
            .child(self.side(cx))
            .child(div().flex_1().min_w_0().h_full().child(kit::held(head, shown)))
            .when(wide, |d| d.child(self.on_this_page(heads, cx)))
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => run(),
        ["--docs"] => {
            components::write();
            shots::write(&[]);
            shots::write_window("text-field");
        }
        // Only the pictures of these pages.
        ["--docs", ..] => {
            components::write();
            shots::write(&args[1..]);
        }
        _ => {
            eprintln!("gallery [--docs [<page>...]]");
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
        let bounds = Bounds::centered(None, size(px(1280.), px(860.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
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

    use super::*;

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
