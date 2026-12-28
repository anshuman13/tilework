// The colours and shapes in use, light or dark by the app's choice or the system's.
use gpui_kit::{App, Global, Hsla, Window, WindowAppearance, linear_color_stop, linear_gradient};

use crate::colours::{self, Colors};
use crate::hooks::hooks;
use crate::press::darker_or_lighter;
use crate::shape::Shape;
use crate::tokens;

/// The colours and shapes in use. Read them with `Theme::of(cx).c` and `Theme::of(cx).shape` while drawing.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(cx: &App) -> impl IntoElement {
/// let c = Theme::of(cx).c;
/// div().bg(c.surf_bg).text_color(c.fg).child("In the colours of the theme")
/// # }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Theme {
    /// Whether the colours are the dark ones.
    pub dark: bool,
    /// The colours.
    pub c: Colors,
    /// The sizes and looks of the parts.
    pub shape: Shape,
    palettes: Palettes,
}

/// What the user chose: light, dark, or what the system has. Keep it in your app's settings and pass it to `follow`.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(window: &mut Window, cx: &mut App) {
/// if Theme::follow(Mode::Dark, window.appearance(), cx) {
///     Theme::sync_components(window, cx);
/// }
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// Light or dark with the system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The two sets of colours of an app, for [`Theme::set`](crate::Theme::set). The default is [`dark()`](crate::dark) and
/// [`light()`](crate::light).
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(cx: &mut App) {
/// let palettes = Palettes::accents(rgb(0x8ec5ff).into(), rgb(0x1447e6).into());
/// Theme::set(palettes, cx);
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palettes {
    /// The colours of dark mode.
    pub dark: Colors,
    /// The colours of light mode.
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
    /// Our colours with your accent, one for dark and one for light. Check both with
    /// [`contrast::check`](crate::contrast::check).
    pub fn accents(dark: Hsla, light: Hsla) -> Self {
        Self {
            dark: Colors {
                accent: dark,
                ..colours::dark()
            },
            light: Colors {
                accent: light,
                ..colours::light()
            },
        }
    }

    fn of(&self, dark: bool) -> Colors {
        if dark { self.dark } else { self.light }
    }
}

impl Global for Theme {}

// Changing only the accent of `dark()` or `light()` is enough: the main button, the chosen rows, the focus ring, the
// selection, the line of a chosen tab and the soft fill, while they are still ours, are made from the new accent.
pub(crate) fn follow_accent(c: &Colors) -> Colors {
    // A ready theme has every colour already.
    let named = |t: &crate::NamedTheme| {
        let all = t.palettes();
        all.dark == *c || all.light == *c
    };
    if crate::themes::ALL.iter().any(named) {
        return *c;
    }
    let shipped = [colours::dark(), colours::light()];
    let ours = |of: fn(&Colors) -> Hsla| shipped.iter().any(|s| of(s) == of(c));
    // The open tab and row are as the chosen row until they have a colour of their own.
    let follow = |of: fn(&Colors) -> Hsla, new| if ours(of) { new } else { of(c) };
    let c = &Colors {
        tab_selected: follow(|c| c.tab_selected, c.list_selected),
        nav_selected: follow(|c| c.nav_selected, c.list_selected),
        nav_hover: follow(|c| c.nav_hover, c.list_hover),
        ..*c
    };
    if ours(|c| c.accent) {
        return *c;
    }
    let mixed = |part| c.surf_bg.blend(c.accent.opacity(part));
    // As little of the accent as a chosen row needs to show on every surface.
    let under = [c.surf_bg, c.surf_card, c.surf_sidebar, c.surf_panel, c.surf_overlay];
    let chosen = (10_u8..=40)
        .map(|percent| mixed(f32::from(percent) / 100.))
        .find(|row| under.iter().all(|s| crate::contrast::shows(*row, *s)))
        .unwrap_or_else(|| mixed(0.25));
    let selected = follow(|c| c.list_selected, chosen);
    Colors {
        primary: if ours(|c| c.primary) { c.accent } else { c.primary },
        // A pale accent takes dark text.
        on_primary: if ours(|c| c.primary) && ours(|c| c.on_primary) {
            crate::contrast::clearer(c.accent, [c.on_primary, colours::dark().surf_bg], 4.5)
        } else {
            c.on_primary
        },
        knob: if ours(|c| c.knob) {
            crate::contrast::clearer(c.accent, [c.knob, colours::dark().surf_bg], 3.)
        } else {
            c.knob
        },
        list_selected: selected,
        list_focus_selected: if ours(|c| c.list_focus_selected) {
            chosen
        } else {
            c.list_focus_selected
        },
        accent_2: if ours(|c| c.accent_2) { c.accent } else { c.accent_2 },
        focus: if ours(|c| c.focus) { c.accent } else { c.focus },
        selection: if ours(|c| c.selection) {
            mixed(0.25)
        } else {
            c.selection
        },
        accent_soft: if ours(|c| c.accent_soft) {
            mixed(0.08)
        } else {
            c.accent_soft
        },
        tab_selected: follow(|c| c.tab_selected, selected),
        nav_selected: follow(|c| c.nav_selected, selected),
        list_selected_text: follow(|c| c.list_selected_text, c.accent),
        text_primary: follow(|c| c.text_primary, c.accent),
        background_primary: follow(|c| c.background_primary, mixed(0.08)),
        background_strong_primary: follow(|c| c.background_strong_primary, chosen),
        border_primary: follow(|c| c.border_primary, mixed(0.25)),
        border_strong_primary: follow(|c| c.border_strong_primary, c.accent),
        border_focus: follow(|c| c.border_focus, c.accent),
        background_selected: follow(|c| c.background_selected, chosen),
        ..*c
    }
}

impl Theme {
    /// The colours in use.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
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
        let (palettes, shape) = now.map_or_else(Default::default, |t| (t.palettes, t.shape));
        let c = palettes.of(dark);
        cx.set_global(Theme {
            dark,
            c,
            shape,
            palettes,
        });
        true
    }

    /// Goes light and dark with the system in this window, its gpui-kit components too. Call it once in each new window
    /// of an app without a choice of its own; an app with one calls `follow` and `sync_components`.
    pub fn follow_system(window: &mut Window, cx: &mut App) {
        Self::follow(Mode::System, window.appearance(), cx);
        Self::sync_components(window, cx);
        window
            .observe_window_appearance(|window, cx| {
                Self::follow(Mode::System, window.appearance(), cx);
                Self::sync_components(window, cx);
            })
            .detach();
    }

    /// Uses the app's own colours, from now on and in both modes. Call it after [`init`](crate::init). With another
    /// `accent` alone, the main button, the chosen rows and tabs, the focus ring, the selection and `accent_soft` go with it.
    /// The parts get their default shape; for another one, call [`set_shape`](Self::set_shape) after it.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
    pub fn set(palettes: Palettes, cx: &mut App) {
        let palettes = Palettes {
            dark: follow_accent(&palettes.dark),
            light: follow_accent(&palettes.light),
        };
        let dark = Theme::of(cx).dark;
        let c = palettes.of(dark);
        cx.set_global(Theme {
            dark,
            c,
            shape: Shape::default(),
            palettes,
        });
        cx.refresh_windows();
    }

    /// Gives the parts these sizes and looks, from now on and in both modes. The colours stay.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
    pub fn set_shape(shape: Shape, cx: &mut App) {
        cx.global_mut::<Theme>().shape = shape;
        cx.refresh_windows();
    }

    /// Gives gpui-kit's own components (inputs, menus, tooltips) these colours. Call it in each new window, and after
    /// `follow` returned true or after `set`.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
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
            t.input = c.border_strong;
            t.selection = c.selection;
            // Its menus write "Delete" in this one; its buttons have their own below.
            t.danger = c.err;
            t.danger_hover = c.err.opacity(0.9);
            t.danger_active = c.err.opacity(0.8);
            t.danger_foreground = c.surf_bg;
            t.secondary = c.field;
            t.secondary_hover = c.list_hover;
            t.secondary_active = c.list_focus_selected;
            t.secondary_foreground = c.fg_strong;
            t.button = c.field;
            t.button_hover = c.list_hover;
            t.button_active = c.list_focus_selected;
            t.button_foreground = c.fg_strong;
            t.button_secondary = c.field;
            t.button_secondary_hover = c.list_hover;
            t.button_secondary_active = c.border;
            t.button_secondary_foreground = c.fg_strong;
            t.button_danger = c.err_fill;
            t.button_danger_hover = c.err_fill.opacity(0.9);
            t.button_danger_active = darker_or_lighter(c.err_fill, c.on_err_fill, &c);
            t.button_danger_foreground = c.on_err_fill;
            t.success = c.ok;
            t.success_foreground = c.surf_bg;
            t.warning = c.warn;
            t.warning_foreground = c.surf_bg;
            t.primary = c.primary;
            t.primary_hover = c.primary.opacity(0.9);
            t.primary_active = darker_or_lighter(c.primary, c.on_primary, &c);
            t.primary_foreground = c.on_primary;
            t.button_primary = c.primary;
            t.button_primary_hover = c.primary.opacity(0.9);
            t.button_primary_active = darker_or_lighter(c.primary, c.on_primary, &c);
            t.button_primary_foreground = c.on_primary;
            // Menus, popovers and tooltips, as the command palette.
            t.popover = c.surf_overlay;
            t.popover_foreground = c.fg;
            // `update` hands this one to the words of code in a text. Picked rows get theirs after it.
            t.accent = c.list_hover;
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
            t.sidebar = c.surf_sidebar;
            t.sidebar_border = c.border;
            t.sidebar_foreground = c.fg;
            t.title_bar = c.surf_chrome;
            t.title_bar_border = c.border;
            t.status_bar = c.surf_chrome;
            t.status_bar_border = c.border;
            t.switch = c.control;
            t.switch_thumb = c.knob;
        });
        let t = gpui_kit::component::Theme::global_mut(cx);
        t.accent = c.list_focus_selected;
        t.tokens.accent.background = c.list_focus_selected.into();
    }

    /// Marks the picked row of gpui-kit's menus with the line of [`kit::at`](crate::kit::at) while the keys are in use.
    /// Call it each time your root is drawn. Without it the picked row has no line.
    ///
    /// # Panics
    ///
    /// When [`init`](crate::init) has not run.
    pub fn sync_menus(window: &Window, cx: &mut App) {
        let c = Theme::of(cx).c;
        let picked = c.list_focus_selected;
        // gpui-kit gives the picked row no hook, so the line is a part of its fill.
        let fill = if window.last_input_was_keyboard() {
            let line = linear_color_stop(c.focus, MENU_LINE);
            linear_gradient(90., line, linear_color_stop(picked, MENU_LINE + 0.001))
        } else {
            picked.into()
        };
        let theme = gpui_kit::component::Theme::global(cx);
        if theme.tokens.accent.background != fill {
            gpui_kit::component::Theme::global_mut(cx).tokens.accent.background = fill;
        }
    }
}

// The line's share of a menu's width: about 2px.
const MENU_LINE: f32 = 0.012;

#[cfg(test)]
mod tests {
    // Over the test macro that gpui_kit exports.
    use core::prelude::v1::test;
    use std::sync::Arc;

    use gpui_kit::base::text::TextViewDefaults;
    use gpui_kit::component::Theme as Components;
    use gpui_kit::{Empty, TestAppContext, px};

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
    fn a_shape_goes_with_its_theme(cx: &mut TestAppContext) {
        start(cx);
        cx.update(|cx| {
            let heights = |cx: &App| {
                let shape = Theme::of(cx).shape;
                [
                    shape.group_header.height,
                    shape.prop.height,
                    shape.search_menu.row_height,
                ]
                .map(f32::from)
            };
            let release = [32., 20., 33.03];
            assert_eq!(heights(cx), release);
            let own = crate::themes::ALL
                .into_iter()
                .find(|t| t.shape().prop.height != px(20.));
            own.unwrap().apply(cx);
            let changed = heights(cx);
            assert_ne!(changed, release);
            Theme::follow(Mode::Dark, WindowAppearance::Light, cx);
            Theme::follow(Mode::Light, WindowAppearance::Light, cx);
            assert_eq!(heights(cx), changed);
            Theme::set(Palettes::default(), cx);
            assert_eq!(heights(cx), release);
        });
    }

    #[test]
    fn the_accent_takes_what_belongs_to_it_along() {
        let accent = dark().hue_teal;
        let c = follow_accent(&Colors { accent, ..dark() });
        assert_eq!(c.focus, accent);
        assert_eq!(c.accent_2, accent);
        assert_ne!(c.selection, dark().selection);
        assert_ne!(c.accent_soft, dark().accent_soft);
        assert_eq!([c.text_primary, c.border_strong_primary, c.border_focus], [accent; 3]);
        assert_eq!(c.list_selected_text, accent);
        assert_eq!(c.background_primary, c.accent_soft);
        assert_eq!(c.background_strong_primary, c.list_selected);
        assert_eq!(c.background_selected, c.list_selected);
        assert_eq!(c.border_primary, c.selection);
        assert_eq!(c.background_success, dark().background_success);
        assert_eq!([c.nav_selected, c.tab_selected], [c.list_selected; 2]);
        let own = dark().hue_magenta;
        let c = follow_accent(&Colors {
            list_selected: own,
            list_hover: accent,
            ..dark()
        });
        assert_eq!([c.nav_selected, c.tab_selected, c.nav_hover], [own, own, accent]);
        let focus = follow_accent(&Colors {
            accent,
            focus: own,
            ..dark()
        })
        .focus;
        assert_eq!(focus, own);
        assert_eq!(follow_accent(&light()).selection, light().selection);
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
