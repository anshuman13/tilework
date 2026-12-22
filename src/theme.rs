// The colours in use, light or dark by the app's choice or the system's.
use gpui_kit::{App, Global, Window, WindowAppearance};

use crate::colours::{self, Colors};
use crate::hooks::hooks;
use crate::tokens;

/// The colours in use. Read them with `Theme::of(cx).c` while drawing.
pub struct Theme {
    pub dark: bool,
    pub c: Colors,
    palettes: Palettes,
}

/// What the user chose: light, dark, or what the system has. Keep it in your app's settings and pass it to `follow`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

/// The two sets of colours of an app, for `Theme::set`. The default is `dark()` and `light()`.
#[derive(Clone, Copy, Debug)]
pub struct Palettes {
    pub dark: Colors,
    pub light: Colors,
}

impl Default for Palettes {
    fn default() -> Self {
        Self {
            dark: colours::dark(),
            light: colours::light(),
        }
    }
}

impl Palettes {
    fn of(&self, dark: bool) -> Colors {
        if dark { self.dark } else { self.light }
    }
}

impl Global for Theme {}

impl Theme {
    /// The colours in use. `init` must have run.
    pub fn of(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }

    /// Goes light or dark by `mode`, or by `appearance` when that is `System`; true when it changed. Call it when the
    /// user chooses and when the window's appearance changes.
    pub fn follow(mode: Mode, appearance: WindowAppearance, cx: &mut App) -> bool {
        let dark = match mode {
            Mode::Dark => true,
            Mode::Light => false,
            Mode::System => matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark),
        };
        let now = cx.try_global::<Theme>();
        if now.is_some_and(|t| t.dark == dark) {
            return false;
        }
        let palettes = now.map_or_else(Palettes::default, |t| t.palettes);
        let c = palettes.of(dark);
        cx.set_global(Theme { dark, c, palettes });
        true
    }

    /// Uses the app's own colours, from now on and in both modes. Call it after `init`.
    pub fn set(palettes: Palettes, cx: &mut App) {
        let dark = Theme::of(cx).dark;
        let c = palettes.of(dark);
        cx.set_global(Theme { dark, c, palettes });
        cx.refresh_windows();
    }

    /// Gives gpui-kit's own components (inputs, menus, tooltips) these colours. Call it in each new window, and after
    /// `follow` returned true or after `set`.
    pub fn sync_components(window: &mut Window, cx: &mut App) {
        let mode = if Theme::of(cx).dark {
            WindowAppearance::Dark
        } else {
            WindowAppearance::Light
        };
        gpui_kit::component::Theme::change(mode, Some(window), cx);
        let Theme { dark, c, .. } = *Theme::of(cx);
        gpui_kit::component::Theme::update(cx, |t| {
            // In here, not after: `update` hands the theme to the code blocks of markdown when it ends.
            t.highlight_theme = (hooks().highlight_theme)(&c, dark);
            t.font_family = tokens::FONT_UI.into();
            t.background = c.surf_bg;
            t.foreground = c.fg;
            t.muted = c.surf_panel;
            t.muted_foreground = c.fg_muted;
            t.border = c.border;
            t.input = c.border;
            t.selection = c.selection;
            t.danger = c.err;
            t.danger_hover = c.err.opacity(0.9);
            t.danger_active = c.err.opacity(0.8);
            t.danger_foreground = c.on_primary;
            t.button_danger = c.err;
            t.button_danger_hover = c.err.opacity(0.9);
            t.button_danger_active = c.err.opacity(0.8);
            t.button_danger_foreground = c.on_primary;
            t.success = c.ok;
            t.success_foreground = c.on_primary;
            t.warning = c.warn;
            t.warning_foreground = c.on_primary;
            t.primary = c.primary;
            t.primary_hover = c.primary.opacity(0.9);
            t.primary_active = c.primary.opacity(0.8);
            t.primary_foreground = c.on_primary;
            t.button_primary = c.primary;
            t.button_primary_hover = c.primary.opacity(0.9);
            t.button_primary_active = c.primary.opacity(0.8);
            t.button_primary_foreground = c.on_primary;
            // Menus, popovers and tooltips, as the command palette.
            t.popover = c.surf_overlay;
            t.popover_foreground = c.fg;
            t.accent = c.list_selected;
            t.accent_foreground = c.fg_strong;
            t.list_hover = c.list_hover;
            t.list_active = c.list_selected;
            t.list_active_border = c.border_strong;
            t.table_head = c.card_hover;
            t.table_head_foreground = c.fg_strong;
            t.link = c.accent;
            t.link_hover = c.accent;
            t.link_active = c.accent;
            t.ring = c.focus;
            t.switch = c.control;
            t.switch_thumb = c.on_primary;
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::base::text::TextViewDefaults;
    use gpui_kit::component::Theme as Components;
    use gpui_kit::{Empty, TestAppContext};

    use super::*;
    use crate::{Hooks, dark, light};

    fn start(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        cx.update(crate::init);
    }

    #[gpui_kit::test]
    fn follow_takes_the_choice_before_the_system(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            Theme::follow(Mode::Light, WindowAppearance::Dark, cx);
            assert!(!Theme::of(cx).dark);
            assert!(Theme::follow(Mode::System, WindowAppearance::VibrantDark, cx));
            assert!(Theme::of(cx).dark);
            assert!(!Theme::follow(Mode::Dark, WindowAppearance::Light, cx));
        });
    }

    #[gpui_kit::test]
    fn own_colours_show_at_once_and_stay(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            Theme::follow(Mode::Dark, WindowAppearance::Light, cx);
            let accent = dark().hue_teal;
            let palettes = Palettes {
                dark: Colors { accent, ..dark() },
                ..Palettes::default()
            };
            Theme::set(palettes, cx);
            assert_eq!(Theme::of(cx).c.accent, accent);
            Theme::follow(Mode::Light, WindowAppearance::Light, cx);
            assert_eq!(Theme::of(cx).c.accent, light().accent);
            Theme::follow(Mode::Dark, WindowAppearance::Light, cx);
            assert_eq!(Theme::of(cx).c.accent, accent);
        });
    }

    #[gpui_kit::test]
    fn an_app_can_answer_a_hook(cx: &mut TestAppContext) {
        start(cx);
        assert_eq!((hooks().day_text)("2025-12-22", 1_798_000_000_000), "22 Dec 2025");
        assert_eq!((hooks().day_text)("soon", 0), "soon");
        let own = Hooks {
            now_ms: || 7,
            ..Hooks::default()
        };
        cx.update(|cx| crate::init_with(own, cx));
        assert_eq!((hooks().now_ms)(), 7);
    }

    // The library shows no way to read the colours of a code block, so this asks who holds our highlight theme: the
    // defaults every markdown text starts from must be one of them.
    #[gpui_kit::test]
    fn code_blocks_use_our_syntax_colours(cx: &mut TestAppContext) {
        start(cx);
        for mode in [Mode::Dark, Mode::Light] {
            cx.update(|cx| Theme::follow(mode, WindowAppearance::Light, cx));
            let (_, cx) = cx.add_window_view(|window, cx| {
                Theme::sync_components(window, cx);
                Empty
            });
            cx.update(|_, cx| {
                let ours = Components::global(cx).highlight_theme.clone();
                let keyword = ours.style("keyword").and_then(|s| s.color);
                assert_eq!(keyword, Some(Theme::of(cx).c.syn_keyword));
                let held = Arc::strong_count(&ours);
                TextViewDefaults::new().install(cx);
                assert_eq!(Arc::strong_count(&ours), held - 1, "{mode:?}");
            });
        }
    }
}
