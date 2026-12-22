//! Every component on a page of its own: `cargo run --example gallery`.
//! With `-- --shots <folder>` it writes a light and a dark picture of each group instead, and shows no window.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::base::ElementExt;
use gpui_kit::component::combobox::ComboboxState;
use gpui_kit::component::date_picker::DatePickerState;
use gpui_kit::component::input::{InputState, OtpState, TextareaState};
use gpui_kit::component::select::{SearchableVec, SelectState};
use gpui_kit::component::slider::SliderState;
use gpui_kit::component::tree::{TreeItem, TreeState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::in_view::{LongList, Reveal};
use tilework_gpui::table::Sort;
use tilework_gpui::*;

#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "gallery/pages.rs"]
mod pages;
#[path = "gallery/shots.rs"]
mod shots;

use pages::{PAGES, Page};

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
        Colors {
            accent,
            focus: accent,
            selection: c.surf_bg.blend(accent.opacity(0.25)),
            accent_soft: c.surf_bg.blend(accent.opacity(0.08)),
            ..c
        }
    };
    Palettes {
        dark: with(dark()),
        light: with(light()),
    }
}

type Cities = SearchableVec<SharedString>;

/// What the text fields of the pages hold.
struct Inputs {
    name: Entity<InputState>,
    email: Entity<InputState>,
    fixed: Entity<InputState>,
    nights: Entity<InputState>,
    find: Entity<InputState>,
    notes: Entity<TextareaState>,
    code: Entity<OtpState>,
    city: Entity<SelectState<Cities>>,
    no_city: Entity<SelectState<Cities>>,
    cities: Entity<ComboboxState<Cities>>,
    from: Entity<DatePickerState>,
    volume: Entity<SliderState>,
}

impl Inputs {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let names = ["Oslo", "Bergen", "Trondheim"];
        let list = SearchableVec::new(names.map(SharedString::from).to_vec());
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Name of the trip")),
            email: cx.new(|cx| InputState::new(window, cx).default_value("kim@")),
            fixed: cx.new(|cx| InputState::new(window, cx).default_value("Fixed")),
            nights: cx.new(|cx| InputState::new(window, cx).default_value("12")),
            find: cx.new(|cx| InputState::new(window, cx).placeholder("Search trips")),
            notes: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .rows(3)
                    .default_value("Two lines\nof notes")
            }),
            code: cx.new(|cx| OtpState::new(6, window, cx).default_value("123")),
            city: select_state(names, Some(1), window, cx),
            no_city: select_state(names, None, window, cx),
            cities: cx.new(|cx| ComboboxState::new(list, vec![], window, cx)),
            from: cx.new(|cx| DatePickerState::new(window, cx)),
            volume: cx.new(|_| SliderState::new().min(0.).max(100.).default_value(40.)),
        }
    }
}

struct Gallery {
    at: usize,
    mode: usize,
    accent: usize,
    // For a picture: the page alone, without the side list and without a scroll.
    bare: bool,
    // Where the page ends, for the height of its picture.
    end: Rc<Cell<Pixels>>,
    nav: Reveal,
    scroll: ScrollHandle,
    // The state of the pages.
    pressed: Option<SharedString>,
    on: bool,
    chosen: usize,
    // The dialog that is open.
    asked: Option<&'static str>,
    inputs: Inputs,
    tree: Entity<TreeState>,
    toasts: Entity<Toasts>,
    charts: Vec<Entity<chart::Cursor>>,
    sort: Sort,
    long: LongList,
    wide: ScrollHandle,
    face: Arc<RenderImage>,
}

impl Gallery {
    fn new(at: usize, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |g, window, cx| g.dress(window, cx))
            .detach();
        let oslo = TreeItem::new("oslo", "Oslo")
            .expanded(true)
            .child(TreeItem::new("list", "Packing list.md"))
            .child(TreeItem::new(
                "long",
                "A very long file name that does not fit beside the others in the tree and is cut at the end.md",
            ));
        let trips = TreeItem::new("trips", "Trips")
            .expanded(true)
            .child(oslo)
            .child(TreeItem::new("bergen", "Bergen").folder(true));
        let old = TreeItem::new("old", "Old").folder(true).disabled(true);
        let tree = cx.new(|cx| {
            let mut tree = TreeState::new(cx).items(vec![trips, old]);
            tree.set_selected_index(Some(1), cx);
            tree
        });
        let face = image::RgbaImage::from_fn(64, 64, |x, y| image::Rgba([(x * 3) as u8, 120, (y * 3) as u8, 255]));
        Self {
            at,
            mode: 0,
            accent: 0,
            bare: false,
            end: Rc::default(),
            nav: Reveal::default(),
            scroll: ScrollHandle::new(),
            pressed: None,
            on: true,
            chosen: 0,
            asked: None,
            inputs: Inputs::new(window, cx),
            tree,
            toasts: cx.new(|_| Toasts::default()),
            charts: (0..pages::CHARTS).map(|_| chart::cursor(cx)).collect(),
            sort: Sort::down("price"),
            long: LongList::default(),
            wide: ScrollHandle::new(),
            face: Arc::new(RenderImage::new([image::Frame::new(face)])),
        }
    }

    fn dress(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Theme::follow(MODES[self.mode], window.appearance(), cx);
        Theme::set(palettes(self.accent), cx);
        Theme::sync_components(window, cx);
    }

    fn open(&mut self, at: usize, cx: &mut Context<Self>) {
        self.at = at;
        self.pressed = None;
        self.asked = None;
        self.scroll.set_offset(Point::default());
        cx.notify();
    }

    fn nav_row(&self, i: usize, page: &Page, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = Theme::of(cx).c;
        let on = i == self.at;
        let row = div()
            .id(("page", i))
            .role(Role::Button)
            .aria_label(page.name)
            .flex()
            .flex_none()
            .items_center()
            .h(tokens::H_NAV)
            .px(tokens::SPACE_8)
            .rounded(tokens::R_ROW)
            .cursor_pointer()
            .when(on, |d| d.bg(c.list_selected).text_color(c.fg_strong))
            .when(!on, |d| d.hover(|d| d.bg(c.list_hover)))
            .child(page.name)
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
        let mut group = "";
        for (i, page) in PAGES.iter().enumerate() {
            if page.group != group {
                rows = rows.child(
                    kit::section(page.group, &c)
                        .flex_none()
                        .px(tokens::SPACE_8)
                        .when(i > 0, |d| d.mt(tokens::SPACE_12)),
                );
                group = page.group;
            }
            rows = rows.child(self.nav_row(i, page, cx));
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
            .child(
                Choices::segments("mode", "Colours", ["System", "Light", "Dark"], self.mode)
                    .on_pick(move |i, window, cx| mode(&i, window, cx)),
            )
            .child(
                Choices::segments("accent", "Accent", ACCENTS, self.accent)
                    .on_pick(move |i, window, cx| accent(&i, window, cx)),
            );
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(NAV_W)
            .h_full()
            .bg(c.surf_sidebar)
            .border_r_1()
            .border_color(c.border)
            .child(rows)
            .child(switches)
    }

    // What the page shows and the names it stands for.
    fn content(&mut self, page: &Page, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let c = Theme::of(cx).c;
        let pressed = self.pressed.clone().map(|p| kit::meta(p, c.fg_muted));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_24)
            .child((page.draw)(self, window, cx))
            .children(pressed)
            .child(
                div()
                    .font_family(tokens::FONT_CODE)
                    .text_size(tokens::TEXT_META)
                    .text_color(c.fg_muted)
                    .child(page.pieces.join(", ")),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let page = &PAGES[self.at];
        let content = self.content(page, window, cx);
        let root = div()
            .relative()
            .flex()
            .size_full()
            .bg(c.surf_bg)
            .text_color(c.fg)
            .font_family(tokens::FONT_UI)
            .text_size(tokens::TEXT_BODY);
        if self.bare {
            let end = self.end.clone();
            let page = div()
                .flex()
                .flex_col()
                .w_full()
                .gap(tokens::SPACE_16)
                .p(tokens::SPACE_24)
                .child(kit::heading(page.name, page.summary, &c))
                .child(content)
                .on_prepaint(move |b, _, _| end.set(b.bottom()));
            return root.items_start().child(page).child(self.toasts.clone());
        }
        let head = kit::title_bar(page.name, Some(page.summary.into()), &c);
        let shown = kit::page("shown", kit::body().child(content)).track_scroll(&self.scroll);
        let side = keys::over(self.side(cx), "Pages", Some(&self.nav.scroll));
        root.child(side)
            .child(div().flex_1().min_w_0().h_full().child(kit::held(head, shown)))
            .child(self.toasts.clone())
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => run(),
        ["--shots", dir] => shots::write(dir.as_ref()),
        _ => {
            eprintln!("gallery [--shots <folder>]");
            std::process::exit(2);
        }
    }
}

fn run() {
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
        cx.bind_keys([KeyBinding::new("secondary-q", Quit, None)]);
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(1100.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            Theme::sync_components(window, cx);
            cx.new(|cx| Gallery::new(0, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
