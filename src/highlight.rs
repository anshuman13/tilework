// The colours of code: the `syn_*` colours on the tree-sitter capture names gpui-kit's queries use.
use std::sync::Arc;

use gpui_kit::component::highlighter::HighlightTheme;
use gpui_kit::{Hsla, Rgba};
use serde_json::{Value, json};

use crate::colours::Colors;

fn theme_json(c: &Colors, dark: bool) -> Value {
    let color = |h: Hsla| json!({ "color": hex(h) });
    let italic = |h: Hsla| json!({ "color": hex(h), "font_style": "italic" });
    json!({
        "name": if dark { "Tilework Dark" } else { "Tilework Light" },
        "appearance": if dark { "dark" } else { "light" },
        "style": {
            "editor.background": hex(c.surf_bg),
            "editor.foreground": hex(c.fg),
            "editor.gutter.background": hex(c.surf_bg),
            "editor.active_line.background": hex(c.list_hover),
            "editor.line_number": hex(c.fg_muted),
            "editor.active_line_number": hex(c.fg),
            "editor.invisible": hex(c.fg_muted),
            "syntax": {
                "keyword": color(c.syn_keyword),
                "string": color(c.syn_string),
                "string.special": color(c.syn_string),
                "string.special.symbol": color(c.syn_string),
                "string.escape": color(c.fg_muted),
                "string.regex": color(c.fg_muted),
                "operator": color(c.fg_muted),
                "link_text": color(c.fg_muted),
                "link_uri": color(c.fg_muted),
                "number": color(c.syn_number),
                "boolean": color(c.syn_number),
                "comment": italic(c.fg_muted),
                "comment.doc": italic(c.fg_muted),
                "preproc": italic(c.fg_muted),
                "type": color(c.syn_type),
                "enum": color(c.syn_type),
                "constructor": color(c.syn_type),
                "property": color(c.syn_property),
                "title": { "color": hex(c.syn_property), "font_weight": 700 },
                "label": color(c.syn_definition),
                "emphasis": { "font_style": "italic" },
                "emphasis.strong": { "font_weight": 700 },
            },
        },
    })
}

pub fn highlight_theme(c: &Colors, dark: bool) -> Arc<HighlightTheme> {
    Arc::new(serde_json::from_value(theme_json(c, dark)).expect("the highlight theme parses"))
}

// "#rrggbb", with the alpha byte when not opaque.
fn hex(h: Hsla) -> String {
    let c = Rgba::from(h);
    let b = |v: f32| (v * 255.).round().clamp(0., 255.) as u8;
    let rgb = format!("#{:02x}{:02x}{:02x}", b(c.r), b(c.g), b(c.b));
    if b(c.a) == 255 {
        rgb
    } else {
        format!("{rgb}{:02x}", b(c.a))
    }
}
