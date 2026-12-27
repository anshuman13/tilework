# Tilework for GPUI

[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue)](LICENSE)
[![Rust 1.100 or later](https://img.shields.io/badge/rust-1.100%2B-orange)](Cargo.toml)
[![gpui-kit 1.1](https://img.shields.io/badge/gpui--kit-1.1-green)](https://crates.io/crates/gpui-kit)

Calm, dense desktop components for [GPUI](https://www.gpui.rs) in Rust: buttons, forms, lists, tables, menus, dialogs and
charts, in light and dark.

![The gallery: a window with the components in a list at the left and the page of the button at the right](docs/gallery.png)

## Start

It is not on crates.io yet. Add it from GitHub, with gpui-kit beside it:

```toml
[dependencies]
gpui-kit = "1.1"
tilework-gpui = { git = "https://github.com/anshuman13/tilework" }
```

This is a whole app. On macOS it needs Xcode, and the first build takes a few minutes.

```rust,no_run
use gpui_kit::*;
use tilework_gpui::prelude::*;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let button = Button::new("greet", "Say hello").primary().on_click(|_, _, _| println!("Hello"));
        // In a row of its own, or the column makes the button as wide as the page.
        let row = div().flex().child(button);
        let column = kit::column().child(kit::title_bar("Hello", None, &c)).child(row);
        kit::root(&c).child(kit::page("page", column))
    }
}

fn main() {
    gpui_kit::application().with_assets(tilework_gpui::Assets).run(|cx| {
        gpui_kit::init(cx);
        tilework_gpui::init(cx);
        open_window(WindowOptions::default(), cx, |window, cx| {
            Theme::follow_system(window, cx);
            cx.new(|_| Hello)
        })
        .detach_and_log_err(cx);
    });
}
```

In a copy of this repository, `cargo run --example gallery` shows every component and `cargo run --example notes` a small app
with a list, a form, a question and a chart. `cargo doc --open` has an example for each component.
[docs/foundations](https://github.com/anshuman13/tilework/tree/main/gpui/docs/foundations) starts with the design principles
and goes on with colour, type, layout, writing, the keyboard and accessibility.
[docs/components](https://github.com/anshuman13/tilework/tree/main/gpui/docs/components) has a page for each component: an
example, its variants, when to use it and its API.
[docs/patterns](https://github.com/anshuman13/tilework/tree/main/gpui/docs/patterns) shows how they work together, such as in a
form, with an example and three rules on each page. [docs/components.md](https://github.com/anshuman13/tilework/blob/main/gpui/docs/components.md) says which
to take for a whole page, and [docs/coverage.md](https://github.com/anshuman13/tilework/blob/main/gpui/docs/coverage.md) lists what is there and what is
left out.

## Themes

There are seven, each with every colour for light and dark: Violet, Rose, Blue, Teal, Orange, Linear and Ink, which is black
and white. List `themes::ALL` by name where people pick one, and keep its id. Call this after `tilework_gpui::init`.

```rust,no_run
use gpui_kit::App;
use tilework_gpui::themes;

fn pick(id: &str, cx: &mut App) {
    themes::by_id(id).unwrap_or(themes::VIOLET).apply(cx);
}
```

`Palettes::accents` makes a theme from an accent of your own. To change more, fill in a `Colors`, such as
`Colors { card: rgb(0x202830).into(), ..dark() }`. `contrast::check(&colors)` lists the pairs that are hard to read; call it in a test of your app.

A theme also has a `Shape`, the sizes and looks of its parts. `Theme::set_shape` gives your own.

## Icons

Components take the name of a codicon: `Button::new("delete", "Delete").icon("trash")`, or `kit::icon` for the icon alone.
The names are the files in [assets/codicons](https://github.com/anshuman13/tilework/tree/main/gpui/assets/codicons), and a
wrong name draws nothing. `Assets` also has the Lucide icons of gpui-kit, for `svg().path("icons/plus.svg")`.

An app with icons of its own passes its own `AssetSource` to `with_assets` and calls `Assets.load(path)` for every path it
does not know.

## Accessibility

Buttons, links, switches, choices, rows and dialogs tell a screen reader their role, and an icon button cannot be made
without a label. These parts fall short:

- On a Mac titles are headings without a level, and lists don't tell their number of rows. AccessKit does not pass these on.
- A row of a `nav::tree` does not say its level, because gpui-kit makes the row and does not tell it.
- An `in_view::list_in_view` is no list for a screen reader, which finds only the rows in view. It has no id to be known by.
- The group of a `kit::segmented` has no name, because the call takes none. `Choices::segments` has one.
- The open list of a `Field::select` or `Field::combobox` has no name, and the name of a combobox or a time is on a group
  around it, because gpui-kit takes none for them.
- A `Field::new` does not tell its label, help or error with the control in it. The error is read out as it comes.
- A `kit::row` whose title is an element of your own has no name: add `aria_label`.

## Working on Tilework and an app at once

In the app, put this in `.cargo/config.toml` and add that file to `.gitignore`. The app then builds with your copy, and its
`Cargo.toml` stays as it is.

```toml
[patch."https://github.com/anshuman13/tilework"]
tilework-gpui = { path = "../tilework/gpui" }
```

The version in your copy has to fit the one the app asks for. Cargo changes the app's `Cargo.lock` while the patch is there, so
do not commit that change.

## Features

All are on by default.

| Feature | What it adds |
| --- | --- |
| `charts` | the line chart, the small line of a table row, bars and the heat map |
| `fonts` | Inter, built into the app (3 MB) |
| `file-icons` | coloured icons for files and folders |

## Versions and support

- Versions are `0.x`. A breaking change raises the middle number and has a line starting with "Breaking:" in the
  [changelog](CHANGELOG.md).
- Only the latest version gets fixes.
- It needs Rust 1.100. A later version of Rust can become the least one with a new middle number.
- It is built and tested on macOS. GPUI runs on Windows and Linux too, but Tilework has not been tried there.

[CONTRIBUTING.md](CONTRIBUTING.md) says how to help, and [SECURITY.md](SECURITY.md) how to report a security problem.

## Licence

[MIT](LICENSE). The fonts, icons and colours it ships from others keep their own licences, which are in [NOTICES](NOTICES).
