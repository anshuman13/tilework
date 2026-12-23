# Moving an app from AgentView's own components

## File by file

The files are those of `nativeapp/ui/`. A file of the library has the same name, in the package `io.github.anshuman13.tilework`.

| AgentView | Library | Stays in the app |
|---|---|---|
| `Badges.kt`, `Buttons.kt`, `Charts.kt`, `CopyText.kt`, `Data.kt`, `Fields.kt`, `Layout.kt`, `SheetMotion.kt`, `Sheets.kt` | same file | nothing |
| `Codicons.kt`, `Tokens.kt`, `colors/Colors.kt` | same file, generated from `tokens/` | nothing |
| `Components.kt`, `Structure.kt`, `Theme.kt` | same file, with the changes below | nothing |
| `Markdown.kt` | same file | what the app gives to `codeBlock`, `colored` and `actions` |
| `MarkdownModel.kt` | same file | `runsInTerminal` |
| `Pickers.kt` | same file | `ThemePicker` |
| `Collect.kt` | `rememberBeat` | `WhileStarted` (internal in the library), `Loaded`, `rememberLoad`, `rememberNow`, `rememberSettled` and collecting a `StateFlow` |
| `Format.kt` | same file | `agoShort`, `isoMillis`, `loadErrorText` |
| `Cards.kt`, `Diff.kt`, `FilePath.kt`, `StreamFade.kt` | none | the whole file |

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

`TileworkColors.withAccent(accent, inverse)` sets an accent with its soft surface; `copy(accent = x)` leaves the soft surface as it was.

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

## Text size and code

`TextOptions`, given to `TileworkTheme` as `text`, holds what were global variables.

| AgentView | Library |
|---|---|
| `transcriptText = TextSize.Large` | `TextOptions(readingScale = 1.125f)` |
| `transcriptDensity()` | `readingDensity()` |
| `codeFontSize = 13` | `TextOptions(codeSize = 14.sp)`, one more than before |
| `codeWrap = true` | `TextOptions(codeWrap = true)` |

`Mono` can now only be read in a composable.

## Markdown and code blocks

| AgentView | Library |
|---|---|
| `LocalOpenFile` | `Markdown(onLink = ...)` gets the target, percent-decoded, with a line number still in it |
| file paths in inline code | `Markdown(codeIsLink = ...)` picks them; a tap calls `onLink` |
| `LocalDiagramCard` | `Markdown(codeBlock = ...)` draws the block; call `CodeBlock` for all others |
| `LocalCodeColors` | `CodeBlock(colored = ...)`, inside `codeBlock` |
| `LocalRunShell`, `runnable` | `CodeBlock(actions = { IconBtn(...) })`, inside `codeBlock` |
| `fresh`, and new words that fade in | gone, because `StreamFade` stays in the app |

`onLink` also gets web links. Open those with `LocalUriHandler`.

## Components and structure

| AgentView | Library |
|---|---|
| `AvIcon` | `TileworkIcon` |
| `av` | `palette` |
| `AvColors` | `TileworkColors` |
| `ToastState`, `ToastResult` | `SnackState`, `SnackResult` |
| `SideDrawerState.openWithMotion()` | `SideDrawerState.open()` |
| `ChipTone.Work`, `ChipTone.Personal` | `ChipTone.Blue`, `ChipTone.Violet` |
| `Status.Agent` | `Status.Run`, the same colours |
| `DotState.Agent` | gone, nothing used it |
| `RowState.Needs.label` | `RowState.Needs.label()`, from `Strings` |
| `dotWord(state)` | the same, but only in a composable |
| `SwipeRow(onStart = { ... })` | `SwipeRow(onStart = SwipeAction("Archive") { ... })`, also `onEnd` |
| `DragSwipeRow(onRelease)` | `DragSwipeRow(onRelease, actions = listOf(SwipeAction(...)))` |
| `scripts/contrast.ts` | `Contrast.check(colors)` in a test of your app |

A `ListRow` inside a swipe row offers the swipe actions to TalkBack by itself. Give other content `Modifier.swipeActions()` on the element that takes the tap.

The menu button of `PageHeader` is read as "Menu" (AgentView: "Lists"); set `Strings(menu = "Lists")` to keep the old word. A `compact` row is 48dp high, 4dp more than before.

`Contrast.check` leaves out pairs that are too low in the library's own palettes, as long as both colours are unchanged.

`modifier` is now the first optional parameter of every component that draws. A call that passed optional values by position needs their names: `Chevron(count = "3")`, `EmptyState(title, hint = "...")`, `Hairline(lead = true)`, `CodeBlock(text, lang = "kotlin")`. In `ListRow`, `ChoiceRow`, `Badge`, `Tag` and `TileworkIcon` it stays where it was or comes last. `actions` of `Dialog` stands before `modifier`, since every call needs it.

## Lay the new version over these

These files were moved from AgentView commit `462dbee8d`, and AgentView has changed them since. Take each new version, change the package and `R`, add `public` and the one-line descriptions, then make these edits again.

**All of them**
- `av.agent` is `palette.hueSky`, `agentContainer` is `infoContainer`, `onAgentContainer` is `onInfoContainer`.
- `modifier` is added to `Chevron`, `PageHeader`, `SectionHeader`, `Hairline`, `ChoiceRow`, `SwipeLabel`, `RowLabel`, `Loading`, `EmptyState`, `AppScaffold`, `NavRail`, `BadgedIcon` and `SwipeRow`.
- Typed sizes are tokens, and words are fields of `LocalStrings.current`.

**`Theme.kt`**
- `AgentViewTheme(theme)` is `TileworkTheme(dark, light, mode, strings, text)`, which also provides `LocalStrings` and `LocalTextOptions`.
- The window comes from `Context.activity()`, so a theme outside an activity does not crash.
- `TextSize` and `transcriptText` are `TextOptions`; `transcriptDensity()` is `readingDensity()`.
- `LocalAv`, `AppFont` and `MonoFont` are internal, `ReadingFont` is private.
- The theme sets `LocalContentColor` to `fg`, so an icon without a tint shows on dark outside an `AppScaffold`.

**`Buttons.kt`**
- `ICON_VIEW` is 22 for the 24 x 24 box of Lucide.
- `ChipTone` has `Blue` and `Violet`.

**`Badges.kt`**
- `Status.Agent` and `DotState.Agent` are gone.
- `dotWord` is composable and `RowState` has no text of its own; `RowState.label()` has it.

**`Components.kt`**
- The code size and wrap variables are gone; `Mono` reads `LocalTextOptions`.
- `LocalSheetPadded` and `LocalRowFill` are internal.
- `lazyGroup` provides the card's fill, so a swipe row in it has the colour of the card.
- `ListRow` adds `swipeActions()` to its semantics, and a `compact` row is `Tokens.touch` high.

**`Structure.kt`**
- The four type aliases of Material types are gone; `SideDrawerState` is a class around Material's.
- `AppScaffold` makes its own `toast` and `floor` when none are given.
- `SwipeAction`, `LocalSwipeActions` and `Modifier.swipeActions()` are new; `SwipeRow` and `DragSwipeRow` provide the actions.

`Layout.kt` only got `public` and descriptions. `Collect.kt` has only `WhileStarted` and `rememberBeat`; the rest stays in the app.
