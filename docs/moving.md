# Moving an app from AgentView's own components

## Colours that are gone

These roles of AgentView's `colours.json` name a feature of that app. An app that needs them uses the library colour with the same value, or keeps the value itself.

| AgentView | Dark | Light | Use |
|---|---|---|---|
| `work` | `#51a2ff` | `#155dfc` | `hueBlue` |
| `personal` | `#8e51ff` | `#8e51ff` | `hueViolet` |
| `agent` | `#74d4ff` | `#0084d1` | `hueSky` |
| `agentContainer` | `#252424` | `#e5e4e3` | `infoContainer` |
| `onAgentContainer` | `#ffffff` | `#171717` | `onInfoContainer` |
| `onAgent` | `#191919` | `#fefdfd` | `onPrimary` |

`info` was a second name of `work` and is now one of `hueBlue`. `hueSky` is new on the phone.

A second name (`link`, `focus` and `accentText` for `accent`) always has the colour of the first and cannot be set by itself.

## Line icons

AgentView draws 21 icon names as thin lines from its own file. The library uses Lucide icons under the same names, in a 24 x 24 box where AgentView has 20 x 20.

| Name | Lucide icon |
|---|---|
| `add` | `plus` |
| `plus` | `plus` |
| `search` | `search` |
| `layout-sidebar-left` | `panel-left` |
| `layout-sidebar-left-off` | `panel-left` |
| `terminal` | `terminal` |
| `globe` | `globe` |
| `folder` | `folder` |
| `ellipsis` | `ellipsis`, filled |
| `kebab-horizontal` | `ellipsis`, filled |
| `kebab-vertical` | `ellipsis-vertical`, filled |
| `mic` | `mic` |
| `arrow-up` | `arrow-up` |
| `debug-stop` | `square`, filled |
| `copy` | `copy` |
| `refresh` | `rotate-cw` |
| `debug-restart` | `rotate-cw` |
| `close` | `x` |
| `menu` | `menu` |
| `flag` | `flag` |
| `flag-filled` | `flag`, filled |

`menu` has three lines (AgentView: two), and `debug-stop` is a larger square.

## Sizes

`tokens/sizes.json` has the values the phone app used after its own overrides, under the same names. The web-only rules of `tokens.css` are gone.

## Theme, words and snacks

| AgentView | Library |
|---|---|
| `AgentViewTheme("dark")` | `TileworkTheme(mode = ThemeMode.Dark)` |
| `SnackbarHostState` | `SnackState` |
| `SnackbarResult` | `SnackResult` |
| `state.currentSnackbarData?.dismiss()` | `state.dismiss()` |

Words such as Cancel, Back and "Discard changes?" are fields of `Strings`, given to `TileworkTheme`.
