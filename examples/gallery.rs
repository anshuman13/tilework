//! Every component on a page of its own: `cargo run --example gallery`.
//! With `-- --docs` it writes the pictures, the code and the API of the pages in `docs/components` instead, and shows no
//! window.

use std::collections::HashMap;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::in_view::Reveal;
use tilework_gpui::*;

#[path = "gallery/components/mod.rs"]
mod components;
#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "gallery/patterns/mod.rs"]
mod patterns;
#[path = "gallery/shots.rs"]
mod shots;
#[path = "gallery/theme.rs"]
mod theme;

use components::{Draw, Sample};
use theme::EXTRAS;

const NAV_W: Pixels = px(240.);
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

/// "in-rows" as "In rows".
fn title(name: &str) -> String {
    let (first, rest) = name.split_at(1);
    first.to_uppercase() + &rest.replace('-', " ")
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
    nav: Reveal,
    scroll: ScrollHandle,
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
            nav: Reveal::default(),
            scroll: ScrollHandle::new(),
        }
    }

    fn dress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Theme::follow(MODES[self.mode], window.appearance(), cx);
        Theme::set(palettes(self.accent), cx);
        Theme::sync_components(window, cx);
    }

    fn open(&mut self, at: usize, cx: &mut Context<Self>) {
        self.at = at;
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn nav_row(&self, i: usize, name: SharedString, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = Theme::of(cx).c;
        let on = i == self.at;
        let row = div()
            .id(("page", i))
            .role(Role::Button)
            .aria_label(name.clone())
            .flex()
            .flex_none()
            .items_center()
            .h(tokens::H_NAV)
            .px(tokens::SPACE_8)
            .rounded(tokens::R_CONTROL)
            .cursor_pointer()
            .text_size(tokens::TEXT_SMALL)
            .when(on, |d| {
                d.bg(c.list_selected)
                    .text_color(c.accent)
                    .font_weight(FontWeight::MEDIUM)
            })
            .when(!on, |d| {
                d.text_color(c.fg_muted)
                    .hover(|d| d.bg(c.list_hover).text_color(c.fg_strong))
            })
            .child(name)
            .on_click(cx.listener(move |g, _, _, cx| g.open(i, cx)));
        kit::stop(row, &c, cx)
    }

    fn side(&self, cx: &mut Context<Self>) -> Div {
        let c = Theme::of(cx).c;
        let mut rows = div()
            .id("pages")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.nav.scroll)
            .px(tokens::SPACE_12)
            .pb(tokens::SPACE_12);
        let words = self.words.read(cx).value().trim().to_lowercase();
        let mut last = SharedString::default();
        let docs = self
            .docs
            .iter()
            .map(|p| (p.group.clone().into(), p.title.clone().into()));
        let more = EXTRAS.iter().map(|p| (theme::GROUP.into(), p.name.into()));
        let all: Vec<(SharedString, SharedString)> = docs.chain(more).collect();
        let found = all
            .into_iter()
            .enumerate()
            .filter(|(_, (_, name))| name.to_lowercase().contains(&words));
        for (i, (group, name)) in found {
            if group != last {
                rows = rows.child(
                    kit::section(group.clone(), &c)
                        .text_size(tokens::TEXT_META)
                        .text_color(c.fg_strong)
                        .flex_none()
                        .px(tokens::SPACE_8)
                        .when(!last.is_empty(), |d| d.mt(tokens::SPACE_16)),
                );
                last = group;
            }
            rows = rows.child(self.nav_row(i, name, cx));
        }
        if last.is_empty() {
            rows = rows.child(kit::meta("Nothing has that name", c.fg_muted).px(tokens::SPACE_8));
        }
        let head = div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(tokens::SPACE_12)
            .p(tokens::SPACE_12)
            .when(self.bar, |d| d.pt(BAR_H))
            .child(
                div()
                    .px(tokens::SPACE_8)
                    .text_size(tokens::TEXT_TITLE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c.fg_strong)
                    .child("Tilework"),
            )
            .child(kit::search(&self.words, &c).h(tokens::H_CONTROL + tokens::SPACE_4));
        let mode = cx.listener(|g, i: &usize, window, cx| {
            g.mode = *i;
            g.dress(window, cx);
        });
        let switches = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(tokens::SPACE_12)
            .p(tokens::SPACE_12)
            .border_t_1()
            .border_color(c.border)
            .child(Choices::segments("mode", "Colours", ["System", "Light", "Dark"], self.mode).on_pick(mode))
            .child(self.accents(cx));
        kit::side(NAV_W, &c).child(head).child(rows).child(switches)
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

    // The title of the page that shows, what it is about, its body and the names it stands for.
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> (SharedString, SharedString, Div) {
        Theme::sync_menus(window, cx);
        let c = Theme::of(cx).c;
        let (title, summary, body, names) = if let Some(page) = self.docs.get(self.at).cloned() {
            let parts: Vec<_> = page
                .samples
                .iter()
                .map(|sample| {
                    let drawn = self.sample(page.slug, sample, window, cx);
                    let label = title(sample.name);
                    kit::group(kit::section(label, &c), div().id(sample.name).child(drawn))
                })
                .collect();
            let body = div().flex().flex_col().gap(tokens::SPACE_24).children(parts);
            let names = page.names.join(", ");
            (page.title.into(), page.summary.into(), body.into_any_element(), names)
        } else {
            let page = &EXTRAS[self.at - self.docs.len()];
            (page.name.into(), page.summary.into(), (page.draw)(cx), String::new())
        };
        let code = (!names.is_empty()).then(|| {
            let names = div()
                .font_family(tokens::FONT_CODE)
                .text_size(tokens::TEXT_META)
                .text_color(c.fg_muted)
                .child(names);
            kit::group(kit::section("In code", &c), names)
        });
        let content = div().flex().flex_col().gap(tokens::SPACE_24).child(body).children(code);
        (title, summary, content)
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let (title, summary, content) = self.content(window, cx);
        let head = kit::title_bar(title, Some(summary.to_string()), &c);
        let shown = kit::page("shown", kit::body().child(content)).track_scroll(&self.scroll);
        let side = keys::over(self.side(cx), "Pages", Some(&self.nav.scroll));
        kit::root(&c)
            .child(side)
            .child(div().flex_1().min_w_0().h_full().child(kit::held(head, shown)))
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
        let bounds = Bounds::centered(None, size(px(1100.), px(800.)), cx);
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
