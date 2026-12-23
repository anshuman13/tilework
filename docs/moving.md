# Moving from AgentView

What replaces each AgentView path. The base is AgentView commit `ea78b150f`. AgentView has jiff 0.2 and the library has
jiff 1. Both can stand in one app: the hooks pass only text and numbers.

## Colours, tokens and assets

| AgentView | tilework-gpui |
| --- | --- |
| `shared/design/colours.json` | `tokens/colours.json` |
| `scripts/tokens.ts` | `tokens/generate.ts` (Rust only) |
| `theme/colours.rs` | `Colors`, `dark()`, `light()` |
| `theme/tokens.rs` | `tokens` |
| `theme/fonts.rs`, `load_code_font` in `workspace/editor/mod.rs` | `init(cx)` |
| `theme/icons.rs`, `assets/`, the icon part of `build.rs` | `Assets` |

## Theme and hooks

| AgentView | tilework-gpui |
| --- | --- |
| `Theme::follow(appearance, cx)`, with `Prefs::dark` | `Theme::follow(mode, appearance, cx)`, with a `Mode` |
| `workspace::editor::highlight_theme` | the default of `Hooks::highlight_theme` |
| `hub::time::day_text`, `hub::now_ms` | the defaults of `Hooks::day_text` and `Hooks::now_ms` |
| `shell::words::note` in a tooltip | `Hooks::tooltip_mark`, set by the app |
| `scripts/contrast.ts` | `contrast::check(&Colors)` |
| `Theme::sync_menus` | `Theme::sync_menus`, called each time the root is drawn |
| the reasons `kit::failed` knows | `Hooks::failure`, set by the app |

The library's `failure` hides only words that look technical. AgentView hides every reason after "Could not ...: " that is
not one of its own: "Not connected", "The server did not answer" and "The hub is not answering". The app sets that rule.

`tune_grammars` stays in the app: it changes the grammars the app chose. `init` sets the theme once, so the app calls
`follow` only for the user's choice and for a change of the system. `hex` is private.

## Components

The functions keep their names and look. The changes are in the last column.

| AgentView | tilework-gpui | What differs |
| --- | --- | --- |
| `theme/kit.rs` | `kit` | `icon_button`, `icon_button_off`, `hover_button` and `toggle` take a label after the id |
| `theme/dialog.rs` | `dialog`, `kit::dialog` | `init(cx)` binds its keys |
| `theme/keys.rs` | `keys`, `kit::stop` | `init(cx)` binds its keys |
| `theme/in_view.rs` | `in_view` | |
| `hub/long.rs`, `Top` in `shell/history.rs` | `in_view::{LongList, Top, in_column, card_row}` | |
| `hub/reveal.rs` | `in_view::{Reveal, into_view}` | |
| `hub/menu.rs` | `menu` | |
| `shell/swipe.rs` | `swipe` | |
| `theme/file_icon.rs` | `file_icon` | |
| `theme/chart.rs` | `chart` | `init(cx)` binds its keys |
| `finance/table.rs` | `table` | `pick` gets a `&Sort`; the columns can be a `Vec`, and `Column` is no longer `Copy` |

The words the components show (Cancel, More, Filter, Details, "Show all 9", "No values for this period") come from `Hooks::strings`.
The key actions are named `tilework::Answer`, `tilework::Dismiss`, `tilework::NextButton`, `tilework::NextRow` and
`tilework::PrevRow`. They were under `dialog` and `rows`.
The chart's are `tilework::DayBefore`, `DayAfter`, `WeekBefore`, `WeekAfter` and `Leave`. They were under `chart`.

The dates under a chart come from `Hooks::axis_date`. `chart::number_text` and `chart::percent_text` are ready formats that
write numbers with `Hooks::number_text`, whose default is "1,234.5". To keep AgentView's own numbers, set it to `nb` of
`finance/view.rs`; `percent_text` is then its `pct1`. The bars, share bars and heat map of `finance/` stay in the app.

Every function of `theme/kit.rs` is here. These parts stay in the app: `Shell::swiped` in `shell/steps.rs`, which feeds
`Swipe` and goes back or forward, and the trail, `Spot` and `PageScroll` of `shell/history.rs`.

## Colours the app keeps

These roles are not in the library. The first three have the values of a hue that is.

| Role | Dark | Light | Use |
| --- | --- | --- | --- |
| `work` | `#51a2ff` | `#155dfc` | `hue_blue` |
| `personal` | `#8e51ff` | `#8e51ff` | `hue_violet` |
| `agent` | `#74d4ff` | `#0084d1` | `hue_sky` |
| `agentContainer` (phone) | `#252424` | `#e5e4e3` | `infoContainer` |
| `onAgentContainer` (phone) | `#ffffff` | `#171717` | `onInfoContainer` |
| `onAgent` (phone, a name of `onPrimary`) | `#191919` | `#fefdfd` | `onPrimary` |

The phone name `info` belonged to `work` and now belongs to `blue`, with the same value.

## Sizes the app keeps

| Name | Value |
| --- | --- |
| `CHAT_W` | 804 px |
| `SIDEBAR_W` | 300 px |
| `SIDEBAR_MIN` | 200 px |
| `SIDEBAR_MAX` | 640 px |
| `R_COMPOSER` | 16 px |

`FONT_CODE` is still `.SF NS Mono` on macOS. It is `Consolas` on Windows and `DejaVu Sans Mono` elsewhere.

## Icons

`lightbulb` was drawn by hand in AgentView. The library has the codicon of that name, which looks a little different.

The line icons of `shared/text/lineIcons.ts` are not in the library, because their origin is unclear. The AgentView desktop
app draws the codicon for each name that has a file, and those codicons are here. The Lucide icon is the outline version.

| Line icon | Codicon here | Lucide icon |
| --- | --- | --- |
| `add` | `add` | `plus` |
| `plus` | - | `plus` |
| `search` | `search` | `search` |
| `layout-sidebar-left` | `layout-sidebar-left` | `panel-left` |
| `layout-sidebar-left-off` | - | `panel-left-close` |
| `terminal` | `terminal` | `terminal` (*) |
| `globe` | `globe` | `globe` |
| `folder` | `folder` | `folder` |
| `ellipsis` | `ellipsis` | `ellipsis` |
| `kebab-horizontal` | - | `ellipsis` |
| `kebab-vertical` | - | `ellipsis-vertical` |
| `mic` | `mic` | `mic` |
| `arrow-up` | `arrow-up` | `arrow-up` |
| `debug-stop` | `debug-stop` | `square` |
| `copy` | `copy` | `copy` |
| `refresh` | `refresh` | `refresh-cw` |
| `debug-restart` | - | `rotate-cw` |
| `close` | `close` | `close` |
| `menu` | - | `menu` |
| `flag` | - | `flag` (*) |
| `flag-filled` | - | `flag` (*), Lucide has no filled one |

Lucide icons load from `icons/<name>.svg`. The ones with (*) are outside gpui-kit's default set: the app adds them with
`gpui_kit::assets::icon_assets!`.
