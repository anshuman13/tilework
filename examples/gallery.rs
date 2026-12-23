//! Every component on a page of its own: `cargo run --example gallery`.
//! With `-- --docs` it writes the pictures, the code and the API of the pages in `docs/components` instead, and shows no
//! window.

use std::collections::HashMap;

use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::in_view::Reveal;
use tilework_gpui::*;

#[path = "gallery/components/mod.rs"]
mod components;
#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "gallery/shots.rs"]
mod shots;
#[path = "gallery/theme.rs"]
mod theme;

use components::{Draw, Sample};
use theme::EXTRAS;

const NAV_W: Pixels = px(220.);
const MODES: [Mode; 3] = [Mode::System, Mode::Light, Mode::Dark];
const ACCENTS: [&str; 3] = ["Pink", "Blue", "Orange"];

actions!(gallery, [Quit]);

/// The colours of the library with another accent.
fn palettes(accent: usize) -> Palettes {
    let with = |c: Colors| {
        let accent = match accent {
            // The blue alone is a little too light for small text on a card.
            1 => c.hue_blue.blend(c.fg_strong.opacity(0.15)),
            2 => c.hue_orange,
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
    nav: Reveal,
    scroll: ScrollHandle,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |g, window, cx| g.dress(window, cx))
            .detach();
        Self {
            at: 0,
            docs: components::Page::all(),
            views: HashMap::new(),
            mode: 0,
            accent: 0,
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
            .rounded(tokens::R_ROW)
            .cursor_pointer()
            .when(on, |d| d.bg(c.list_selected).text_color(c.fg_strong))
            .when(!on, |d| d.hover(|d| d.bg(c.list_hover)))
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
            .p(tokens::SPACE_12);
        let mut last = SharedString::default();
        let docs = self
            .docs
            .iter()
            .map(|p| (p.group.clone().into(), p.title.clone().into()));
        let more = EXTRAS.iter().map(|p| (theme::GROUP.into(), p.name.into()));
        let all: Vec<(SharedString, SharedString)> = docs.chain(more).collect();
        for (i, (group, name)) in all.into_iter().enumerate() {
            if group != last {
                rows = rows.child(
                    kit::section(group.clone(), &c)
                        .flex_none()
                        .px(tokens::SPACE_8)
                        .when(i > 0, |d| d.mt(tokens::SPACE_12)),
                );
                last = group;
            }
            rows = rows.child(self.nav_row(i, name, cx));
        }
        let mode = cx.listener(|g, i: &usize, window, cx| {
            g.mode = *i;
            g.dress(window, cx);
        });
        let accent = cx.listener(|g, i: &usize, window, cx| {
            g.accent = *i;
            g.dress(window, cx);
        });
        let switches = div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_8)
            .p(tokens::SPACE_12)
            .border_t_1()
            .border_color(c.border)
            .child(Choices::segments("mode", "Colours", ["System", "Light", "Dark"], self.mode).on_pick(mode))
            .child(Choices::segments("accent", "Accent", ACCENTS, self.accent).on_pick(accent));
        kit::side(NAV_W, &c).child(rows).child(switches)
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
        let content = div().flex().flex_col().gap(tokens::SPACE_24).child(body).child(
            div()
                .font_family(tokens::FONT_CODE)
                .text_size(tokens::TEXT_META)
                .text_color(c.fg_muted)
                .child(names),
        );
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
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            Theme::sync_components(window, cx);
            cx.new(|cx| Gallery::new(window, cx))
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
