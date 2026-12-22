use gpui_kit::prelude::*;
use gpui_kit::*;
use tilework_gpui::kit::Tip;
use tilework_gpui::*;

use super::{Cx, case, flip, line, press, spot, stack};
use crate::Gallery;

// A piece of a window, for what fills one.
fn frame(h: f32, c: &Colors) -> Div {
    div()
        .relative()
        .h(px(h))
        .rounded(tokens::R_DIALOG)
        .border_1()
        .border_color(c.border)
        .bg(c.surf_bg)
        .overflow_hidden()
}

pub fn colours(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let groups = [
        (
            "Surfaces",
            vec![
                ("surf_bg", c.surf_bg),
                ("surf_sidebar", c.surf_sidebar),
                ("surf_chrome", c.surf_chrome),
                ("surf_panel", c.surf_panel),
                ("surf_overlay", c.surf_overlay),
                ("card", c.card),
                ("card_hover", c.card_hover),
                ("field", c.field),
                ("list_hover", c.list_hover),
                ("list_selected", c.list_selected),
                ("list_focus_selected", c.list_focus_selected),
                ("accent_soft", c.accent_soft),
            ],
        ),
        (
            "Lines and controls",
            vec![
                ("border", c.border),
                ("border_card", c.border_card),
                ("border_strong", c.border_strong),
                ("control", c.control),
                ("scroll_thumb", c.scroll_thumb),
                ("selection", c.selection),
                ("focus", c.focus),
            ],
        ),
        (
            "Text and states",
            vec![
                ("fg", c.fg),
                ("fg_strong", c.fg_strong),
                ("fg_muted", c.fg_muted),
                ("accent", c.accent),
                ("primary", c.primary),
                ("on_primary", c.on_primary),
                ("ok", c.ok),
                ("modified", c.modified),
                ("warn", c.warn),
                ("err", c.err),
            ],
        ),
        (
            "Hues",
            vec![
                ("hue_violet", c.hue_violet),
                ("hue_amber", c.hue_amber),
                ("hue_teal", c.hue_teal),
                ("hue_blue", c.hue_blue),
                ("hue_magenta", c.hue_magenta),
                ("hue_green", c.hue_green),
                ("hue_sky", c.hue_sky),
                ("hue_orange", c.hue_orange),
            ],
        ),
        (
            "Charts",
            vec![
                ("gain", c.gain),
                ("loss", c.loss),
                ("chart_grid", c.chart_grid),
                ("chart1", c.chart1),
                ("chart2", c.chart2),
                ("chart3", c.chart3),
                ("chart4", c.chart4),
            ],
        ),
        (
            "Code",
            vec![
                ("syn_keyword", c.syn_keyword),
                ("syn_string", c.syn_string),
                ("syn_number", c.syn_number),
                ("syn_type", c.syn_type),
                ("syn_property", c.syn_property),
                ("syn_definition", c.syn_definition),
            ],
        ),
    ];
    let swatch = |(name, color): (&'static str, Hsla)| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .w(px(200.))
            .child(
                div()
                    .flex_none()
                    .size(tokens::MARK)
                    .rounded(tokens::R_ROW)
                    .border_1()
                    .border_color(c.border_strong)
                    .bg(color),
            )
            .child(div().text_size(tokens::TEXT_SMALL).child(name))
    };
    let low = contrast::check(&c).len();
    stack()
        .gap(tokens::SPACE_24)
        .children(groups.map(|(name, colours)| case(name, line().children(colours.into_iter().map(swatch)), cx)))
        .child(kit::meta(format!("{low} pairs are hard to read"), c.fg_muted))
        .into_any_element()
}

pub fn sizes(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let texts = [
        ("TEXT_LARGE_TITLE", tokens::TEXT_LARGE_TITLE),
        ("TEXT_TITLE", tokens::TEXT_TITLE),
        ("TEXT_BODY", tokens::TEXT_BODY),
        ("TEXT_SMALL", tokens::TEXT_SMALL),
        ("TEXT_META", tokens::TEXT_META),
    ];
    let spaces = [
        ("SPACE_2", tokens::SPACE_2),
        ("SPACE_4", tokens::SPACE_4),
        ("SPACE_6", tokens::SPACE_6),
        ("SPACE_8", tokens::SPACE_8),
        ("SPACE_12", tokens::SPACE_12),
        ("SPACE_16", tokens::SPACE_16),
        ("SPACE_24", tokens::SPACE_24),
    ];
    let corners = [
        ("R_ROW", tokens::R_ROW),
        ("R_CONTROL", tokens::R_CONTROL),
        ("R_CARD", tokens::R_CARD),
    ];
    let row = |name: &'static str, sample: Div| {
        kit::still_row(name)
            .child(div().flex_1().child(sample))
            .child(kit::meta(name, c.fg_muted))
            .into_any_element()
    };
    let list = |rows: Vec<AnyElement>| kit::list(rows, kit::ROW_PAD, &c);
    let texts = texts.map(|(name, v)| row(name, div().text_size(v).text_color(c.fg_strong).child("Weekly review")));
    let spaces = spaces.map(|(name, v)| row(name, div().h(tokens::SPACE_8).w(v).bg(c.accent)));
    let corners = corners.map(|(name, v)| {
        let square = div().size(px(32.)).rounded(v).border_1().border_color(c.border_strong);
        row(name, square.bg(c.surf_panel))
    });
    let code = div()
        .font_family(tokens::FONT_CODE)
        .text_size(tokens::CODE)
        .child("let trip = 7;");
    stack()
        .gap(tokens::SPACE_24)
        .child(case("Text", list(texts.into()), cx))
        .child(case("Code", code, cx))
        .child(case("Spaces", list(spaces.into()), cx))
        .child(case("Corners", list(corners.into()), cx))
        .into_any_element()
}

pub fn icons(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let named = |icon: AnyElement, name: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_6)
            .w(px(150.))
            .child(icon)
            .child(div().text_size(tokens::TEXT_SMALL).child(name))
    };
    let files = [
        "main.rs",
        "app.ts",
        "page.tsx",
        "style.css",
        "index.html",
        "data.json",
        "notes.md",
        "README.md",
        "script.py",
        "main.go",
        "App.kt",
        "run.sh",
        "Cargo.toml",
        "package.json",
        "photo.png",
        ".env",
        "Dockerfile",
        "plain.xyz",
    ];
    let folders = ["src", "docs", "tests", "assets", "scripts", ".git"];
    let marks = [
        ("search", c.fg_muted),
        ("calendar", c.fg),
        ("check", c.ok),
        ("warning", c.warn),
        ("error", c.err),
        ("info", c.accent),
    ];
    let marks = marks.map(|(name, color)| named(kit::icon(name, tokens::ICON, color).into_any_element(), name));
    let files = files.map(|name| named(file_icon::icon(name, false, false).into_any_element(), name));
    let folders = folders
        .iter()
        .enumerate()
        .map(|(i, name)| named(file_icon::icon(name, true, i % 2 == 0).into_any_element(), name));
    stack()
        .gap(tokens::SPACE_24)
        .child(case("Codicons", line().children(marks), cx))
        .child(case(
            "On a tile, at the start of a row",
            line()
                .child(kit::tile("calendar", c.accent))
                .child(kit::tile("book", c.ok))
                .child(kit::tile("bell", c.warn)),
            cx,
        ))
        .child(case("Files", line().children(files), cx))
        .child(case("Folders, open and shut", line().children(folders), cx))
        .into_any_element()
}

pub fn page(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let head = kit::title_bar("Trips", Some("3 this month".into()), &c)
        .child(kit::primary("new-trip", "New trip", "add", &c).on_click(press("New trip", cx)));
    let sections = |from: usize| (from..from + 4).map(|n| kit::empty(format!("Section {n}"), &c));
    let held = kit::held(head, kit::page("held", kit::body().children(sections(1))));
    let heading = kit::heading("Settings", "What the app does by itself", &c)
        .child(kit::action("reset", "Reset", "discard", &c).on_click(press("Reset", cx)));
    let whole = kit::page("whole", kit::column().child(heading).children(sections(1)));
    stack()
        .gap(tokens::SPACE_24)
        .child(case("The title stays", frame(280., &c).child(held), cx))
        .child(case("The whole page scrolls", frame(240., &c).child(whole), cx))
        .into_any_element()
}

pub fn section(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let rows = ["Water the plants", "Book the train", "Call the bank"].map(|title| {
        kit::still_row(title)
            .child(kit::lines(title, None, &c))
            .into_any_element()
    });
    // A row that fills only a part of itself.
    let part = kit::round_ends(div().h(tokens::ROW_H).w(relative(0.4)).bg(c.accent_soft), true, true);
    stack()
        .gap(tokens::SPACE_24)
        .child(kit::group(
            kit::section("Today", &c).child(kit::meta("until 17:00", c.fg_muted)),
            kit::list(rows.into(), kit::ROW_PAD, &c),
        ))
        .child(kit::group(
            kit::section("A card with anything in it", &c)
                .child(kit::action("section-add", "Add", "add", &c).on_click(press("Add", cx))),
            kit::card(&c)
                .child(part)
                .child(div().p(kit::ROW_PAD).child("Forty percent of the week is planned")),
        ))
        .into_any_element()
}

pub fn rows(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let long =
        "A title that is longer than the row has room for, so it ends in three dots and shows whole in a tooltip";
    let review = kit::row("review", &c)
        .child(kit::tile("calendar", c.accent))
        .child(kit::lines("Weekly review", Some("Opens at a click".into()), &c))
        .child(kit::end("Fri 10:00", c.fg_muted))
        .on_click(press("Weekly review", cx));
    let backup = kit::still_row("backup")
        .child(kit::tile("archive", c.ok))
        .child(kit::lines("Backup", Some("Nothing to open".into()), &c))
        .child(kit::end("Done", c.ok));
    let cut = kit::row("cut", &c)
        .child(kit::tile("book", c.warn))
        .child(div().flex_1().min_w_0().child(kit::cut(long)))
        .child(kit::meta("2 min", c.fg_muted))
        .on_click(press("the long title", cx));
    let rows = vec![
        kit::stop(review, &c, cx).into_any_element(),
        backup.into_any_element(),
        kit::stop(cut, &c, cx).into_any_element(),
        kit::more_row("more-rows", "Show 4 more", &c)
            .on_click(press("Show 4 more", cx))
            .into_any_element(),
        kit::show_all("all-rows", 40, &c)
            .on_click(press("Show all 40", cx))
            .into_any_element(),
    ];
    let page = stack()
        .child(kit::list(rows, kit::LEAD_INSET, &c))
        .child(line().child(kit::more_link("more-link", "2 more in Routines", &c).on_click(press("2 more", cx))));
    keys::over(page, "Demo", None).into_any_element()
}

pub fn many(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let row = move |i: usize, _: &mut Window, _: &mut App| {
        kit::still_row(("many", i))
            .h(tokens::ROW_H)
            .child(kit::lines(format!("Row {}", i + 1), None, &c))
            .into_any_element()
    };
    let bare = in_view::rows_in_view(200, tokens::H_NAV, |i, _, _| {
        div().child(format!("Line {}", i + 1)).into_any_element()
    });
    let list = in_view::list_in_view(200, tokens::ROW_H, kit::ROW_PAD, None, &c, row);
    let under = in_view::card_rows(200, tokens::ROW_H, kit::ROW_PAD, false, &c, row);
    let under = kit::card(&c)
        .child(div().p(kit::ROW_PAD).text_color(c.fg_strong).child("Rows under a head"))
        .child(under);
    g.long.set((0..200).map(|i| (i.to_string(), None)).collect(), None);
    let long = g.long.view(move |i, _, _| {
        let text = if i % 3 == 0 {
            "A row over\ntwo lines"
        } else {
            "A row of one line"
        };
        let row = kit::still_row(("long", i)).child(text).into_any_element();
        let row = in_view::card_row(row, i == 0, i == 199, Some(kit::ROW_PAD), &c);
        in_view::in_column(row, if i == 0 { tokens::SPACE_16 } else { px(0.) }).into_any_element()
    });
    let scrolls = |id: &'static str, el: AnyElement| div().id(id).h(px(170.)).overflow_y_scroll().child(el);
    stack()
        .gap(tokens::SPACE_24)
        .child(case(
            "Rows of one height",
            scrolls("s-bare", bare.into_any_element()),
            cx,
        ))
        .child(case("In a card", scrolls("s-list", list.into_any_element()), cx))
        .child(case(
            "In a card with a head",
            scrolls("s-under", under.into_any_element()),
            cx,
        ))
        .child(case("Rows of any height", frame(200., &c).child(long), cx))
        .into_any_element()
}

pub fn sideways(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let cards = (1..=9).map(|n| {
        kit::card(&c)
            .flex_none()
            .w(px(150.))
            .p(kit::ROW_PAD)
            .child(format!("Day {n}"))
    });
    let strip = div()
        .id("strip")
        .flex()
        .gap(tokens::SPACE_12)
        .overflow_x_scroll()
        .children(cards);
    stack()
        .gap(tokens::SPACE_24)
        .child(kit::sideways(strip, &g.wide))
        .child(case(
            "At the edge of the window",
            frame(90., &c)
                .child(kit::swipe_arrow(true, &c))
                .child(kit::swipe_arrow(false, &c)),
            cx,
        ))
        .into_any_element()
}

pub fn empty(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let text = "Make one, or import the ones you have";
    stack()
        .gap(tokens::SPACE_24)
        .child(kit::empty("No trips today", &c))
        .child(kit::empty_state("calendar", "No trips yet", text, &c))
        .into_any_element()
}

pub fn failed(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let retry = kit::button("retry", "Retry", &c).on_click(press("Retry", cx));
    let raw = "Could not load trips: missing field `id` at line 1 column 80";
    stack()
        .gap(tokens::SPACE_24)
        .child(kit::loading("loading", 3))
        .child(kit::failed("Could not refresh trips: Not connected", Some(retry), &c))
        .child(spot("failed", kit::failed(raw, None, &c)))
        .into_any_element()
}

pub fn changed(_: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let two = |id: &'static str, other: &str| {
        let mine = kit::button((id, 0usize), "Keep mine", &c).on_click(press("Keep mine", cx));
        let theirs = kit::button((id, 1usize), "Use the other", &c).on_click(press("Use the other", cx));
        kit::changed(other, mine, theirs, &c)
    };
    stack()
        .child(two("changed", "Call the hotel before noon"))
        .child(two("cleared", ""))
        .into_any_element()
}

pub fn note(g: &mut Gallery, _: &mut Window, cx: &mut Cx) -> AnyElement {
    let c = Theme::of(cx).c;
    let note = |id: &'static str, text: &'static str, tone| {
        let close = kit::icon_button((id, 1usize), "Close", "close", &c).tip("Close");
        let end = vec![
            kit::action((id, 0usize), "Undo", "discard", &c).on_click(flip(cx)),
            close.on_click(flip(cx)),
        ];
        kit::note(text, tone, end, &c)
    };
    let over = g.on.then(|| note("over", "Trip copied", c.fg_strong));
    let under =
        g.on.then(|| note("under", "Not saved: Not connected to the server", c.err));
    let page = |id: &'static str| kit::page(id, kit::body().child(kit::empty("The page", &c)));
    let show = kit::button("show-note", "Show or hide", &c).on_click(flip(cx));
    stack()
        .gap(tokens::SPACE_24)
        .child(line().child(show))
        .child(case(
            "Over the page",
            frame(150., &c).child(page("over-page")).children(over),
            cx,
        ))
        .child(case(
            "On a strip under it",
            frame(150., &c).child(kit::noted(page("under-page"), under)),
            cx,
        ))
        .into_any_element()
}
