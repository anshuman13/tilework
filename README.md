# Tilework for GPUI

[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue)](LICENSE)
[![Rust 1.100 or later](https://img.shields.io/badge/rust-1.100%2B-orange)](Cargo.toml)
[![gpui-kit 1.1](https://img.shields.io/badge/gpui--kit-1.1-green)](https://crates.io/crates/gpui-kit)

Calm, dense desktop components for [GPUI](https://www.gpui.rs) in Rust: buttons, forms, lists, tables, menus, dialogs and
charts, in light and dark.

## Start

It is not on crates.io yet. Add it from GitHub, with gpui-kit beside it:

```toml
[dependencies]
gpui-kit = "1.1"
tilework-gpui = { git = "https://github.com/anshuman13/tilework-gpui" }
```

```rust,no_run
use gpui_kit::*;
use tilework_gpui::prelude::*;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let button = Button::new("greet", "Say hello").primary().on_click(|_, _, _| println!("Hello"));
        let column = kit::column().child(kit::title_bar("Hello", None, &c)).child(button);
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

`cargo run --example gallery` shows every component. `cargo doc --open` has an example for each, and
[docs/coverage.md](https://github.com/anshuman13/tilework-gpui/blob/main/docs/coverage.md) lists what is there and what is
left out.

## Features

All are on by default.

| Feature | What it adds |
| --- | --- |
| `charts` | the line chart and the small line of a table row |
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
