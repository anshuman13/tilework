//! A small notes app with another accent: a list, a form, a question and a chart. `cargo run --example notes`.
//! With `-- --shots <folder>` it writes pictures of it instead, and shows no window.

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::chart::Series;
use tilework_gpui::*;

#[path = "shared/offscreen.rs"]
mod offscreen;
#[path = "notes/shots.rs"]
mod shots;

const WINDOW: Size<Pixels> = size(px(960.), px(720.));
const BOOKS: [&str; 3] = ["Home", "Garden", "Trips"];
const WORDS: [i32; 14] = [120, 180, 90, 240, 310, 280, 150, 200, 340, 410, 380, 290, 420, 460];

struct Note {
    title: SharedString,
    text: SharedString,
    book: usize,
}

fn note(title: &'static str, text: &'static str, book: usize) -> Note {
    let (title, text) = (title.into(), text.into());
    Note { title, text, book }
}

struct Notes {
    notes: Vec<Note>,
    at: usize,
    title: Entity<InputState>,
    text: Entity<TextareaState>,
    no_title: bool,
    asks: bool,
    scroll: ScrollHandle,
    words: Entity<chart::Cursor>,
}

impl Notes {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut notes = Self {
            notes: vec![
                note("Plant the beans", "After the last frost, 5 cm deep.", 1),
                note("Packing list", "Rain jacket, charger, the blue bag.", 2),
                note("Paint for the hallway", "Two litres, matt white.", 0),
            ],
            at: 0,
            title: cx.new(|cx| InputState::new(window, cx).placeholder("Name of the note")),
            text: cx.new(|cx| TextareaState::new(window, cx).rows(4)),
            no_title: false,
            asks: false,
            scroll: ScrollHandle::new(),
            words: chart::cursor(cx),
        };
        notes.open(0, window, cx);
        notes
    }

    // One past the last is a new note.
    fn open(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        if at == self.notes.len() {
            self.notes.push(note("New note", "", 0));
        }
        (self.at, self.no_title, self.asks) = (at, false, false);
        let (title, text) = (self.notes[at].title.clone(), self.notes[at].text.clone());
        self.title.update(cx, |i, cx| i.set_value(title, window, cx));
        self.text.update(cx, |i, cx| i.set_value(text, window, cx));
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value();
        self.no_title = title.trim().is_empty();
        if !self.no_title {
            self.notes[self.at].title = title;
            self.notes[self.at].text = self.text.read(cx).value();
        }
        cx.notify();
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let rows = self.notes.iter().enumerate().map(|(i, note)| {
            let row = kit::row(("note", i), &c)
                .aria_label(note.title.clone())
                .aria_selected(i == self.at)
                .when(i == self.at, |d| d.bg(c.list_selected))
                .child(kit::lines(note.title.clone(), Some(BOOKS[note.book].into()), &c))
                .on_click(cx.listener(move |n, _, window, cx| n.open(i, window, cx)));
            kit::stop_on(row, i == self.at, &c, cx).into_any_element()
        });
        let rows = kit::list(rows.collect(), kit::ROW_PAD, &c);
        let new = IconButton::new("new", "New note", "add")
            .on_click(cx.listener(|n, _, window, cx| n.open(n.notes.len(), window, cx)));
        let list = kit::side(px(300.), &c)
            .id("notes")
            .p(tokens::SPACE_12)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(kit::group(kit::section("Notes", &c).child(new), rows));
        keys::over(list, "Notes", Some(&self.scroll))
    }

    fn form(&self, cx: &mut Context<Self>) -> Div {
        let error = self.no_title.then_some("Give the note a name");
        let pick = cx.listener(|n, book: &usize, _, cx| {
            n.notes[n.at].book = *book;
            cx.notify();
        });
        let book = Choices::segments("book", "Notebook", BOOKS, self.notes[self.at].book).on_pick(pick);
        let save = Button::new("save", "Save").primary();
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(Field::text("Name", &self.title).required().error(error))
            .child(Field::area("Text", &self.text))
            .child(Field::new("Notebook", div().flex().child(book)))
            .child(div().flex().child(save.on_click(cx.listener(|n, _, _, cx| n.save(cx)))))
    }

    fn chart(&self, cx: &App) -> Div {
        let c = Theme::of(cx).c;
        let points = (9..)
            .zip(WORDS)
            .map(|(day, n)| (format!("2026-12-{day:02}"), f64::from(n)));
        let line = Series::new("Words", c.accent, points);
        let head = chart::head_of(&line, &self.words, "words a day", chart::number_text, cx);
        let chart = chart::chart("words", &self.words, vec![line], chart::number_text);
        kit::group(kit::section("Written", &c), div().children(head).child(chart))
    }
}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let title = self.notes[self.at].title.clone();
        let ask = |asks| {
            cx.listener(move |n: &mut Self, _: &ClickEvent, _, cx| {
                n.asks = asks;
                cx.notify();
            })
        };
        let question = self.asks.then(|| {
            let yes = cx.listener(|n, _: &ClickEvent, window, cx| {
                n.notes.remove(n.at);
                n.open(0, window, cx);
            });
            let title = format!("Delete \"{title}\"?");
            kit::dialog("ask", title, "This cannot be undone.", "Delete", yes, ask(false)).deletes()
        });
        let delete = Button::new("delete", "Delete").icon("trash").on_click(ask(true));
        let head = kit::title_bar(title, None, &c).child(delete);
        let body = kit::body().child(self.form(cx)).child(self.chart(cx));
        let page = kit::held(head, kit::page("page", body));
        kit::root(&c)
            .child(self.list(cx))
            .child(div().flex_1().min_w_0().child(page))
            .children(question)
    }
}

fn palettes() -> Palettes {
    // The light teal alone is too pale for small text.
    let deep = light().hue_teal.blend(light().fg_strong.opacity(0.35));
    Palettes::accents(dark().hue_teal, deep)
}

fn main() {
    if let Some(dir) = std::env::args().skip_while(|a| a != "--shots").nth(1) {
        return shots::write(dir.as_ref());
    }
    gpui_kit::application().with_assets(Assets).run(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
        Theme::set(palettes(), cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::centered(None, WINDOW, cx)),
            ..Default::default()
        };
        open_window(options, cx, |window, cx| {
            Theme::follow_system(window, cx);
            cx.new(|cx| Notes::new(window, cx))
        })
        .detach_and_log_err(cx);
    });
}

#[core::prelude::v1::test]
fn the_accent_can_be_read() {
    assert_eq!(contrast::check(&palettes().dark), []);
    assert_eq!(contrast::check(&palettes().light), []);
}
