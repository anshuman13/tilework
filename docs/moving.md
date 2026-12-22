# Moving from AgentView

What replaces each AgentView path. The base is AgentView commit `462dbee8d`.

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

`tune_grammars` stays in the app: it changes the grammars the app chose. `init` sets the theme once, so the app calls
`follow` only for the user's choice and for a change of the system. `hex` is private.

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
