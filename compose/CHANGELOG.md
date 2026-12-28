# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions are `0.x`: a breaking change raises the middle number.

## [Unreleased]

### Added

- The colours `backgroundRowHover`, `backgroundPicked`, `backgroundPickedHover`, `borderPicked`, `markGoing` and `markDone`, and icons for tasks, projects and views.
- `FloatingHeader` with `RoundAction`, `RoundBtn` and `HeaderFade`, for a page whose large title scrolls under its buttons.
- `RoundCard`, `RoundRow` and `RoundChip`, the options of a list in a sheet with round corners.
- `round` of `Sheet` and `Menu`, `opens` of `MenuItem`, `heading` of `PickItem`, `icon` of `SearchField` and `filters` of `Tabs`.
- `DoneRing`, the ring of a `PropChip` alone.
- `InlineField` has `inset`, the room above and below its text, and `color`, the colour of its text.
- The icons mark-dotted, mark-complete, compose, up-down, back, chain, pen, bin, sketch, picture, bubble and dots.
- The colours `fgQuiet`, `markOpen` and `markPlain`.
- A theme has a shape beside its colours: `TileworkShape` with the sizes, corners and looks of `Picker`, `PropChip`, `PropPanel`, `DoneRing`, `InlineField` and the pills of `Tabs`. It is `shape` of `TileworkTheme` and `ThemeColors`, and `themeShape` reads it. Without one, every part looks as before.
- `FileIcon`, the coloured icon of a file or folder by its name, with `fileKindOf` and `folderColor`. The names, colours and drawings are those of the desktop library.
- `corner`, `countInk`, `filterInk` and `filterOnInk` of `PillsShape`, `corner` and `line` of `PropChipShape`, and `corner` of `PropFactShape`.

### Changed

- The Linear theme has a shape of its own: low chips and pills with an edge, and a round `Picker` that dims and blurs the page behind it.
- Rose, Blue, Teal, Orange and Ink have a shape of their own. Rose is round and tinted, Blue low with small corners, Teal has more room and an outlined pill, Orange a solid pill, and Ink is square with lines. Violet looks as before.
- The dark colours of the Linear theme are darker greys.
- Breaking: `copy` and the constructor of `TileworkColors` take the `ansi` colours as `terminal`, a `TerminalColors`. Reading them, such as `palette.ansiRed`, works as before.

## [0.5.0] - 2026-12-27

### Added

- `ListLayout`, `BoardLayout`, `DetailLayout` and `SettingsLayout`, whole screens with a place for the title, the actions and the content.

## [0.4.0] - 2026-12-27

### Added

- `FloatingBar`, the main pages as icons in a bar over the page, with the other pages behind its last button.
- `ActionBar` says how many rows are chosen and what can be done with them.
- `PropChip` tells one thing about a row, with an icon or a ring, and a `PropPanel` of them changes what is known of a page.
- `Picker` picks one value or `several` in a card over the page, with a search field for a long list.
- `FilterSheet` shows all that a list can be filtered by and what is on.
- `count` of `TabItem`, and `onFilter` of `Tabs` for a filter button in the chosen pill.
- `Strings` has `filters`, `clearAll`, `addProperty`, `chooseNone` and `morePages`.

### Fixed

- `Breadcrumbs` that do not fit show their end again when the way changes.

### Changed

- Breaking: the theme Linear, near-black or white with indigo, takes the place of Graphite. The id "graphite" still finds it.
- The heat map of the light themes shows a small rise in a softer green, as soft as the red of a small fall.

## [0.3.0] - 2026-12-26

### Added

- `found` of `Markdown` and `CodeBlock` marks what a search found and scrolls there. `FoundText` does it for a plain text.
- New words of a `streaming` `Markdown` fade in, and `fresh` fades in the first ones too. `atOnce` gives a short text its height before it is drawn.
- `PageTitle`, a title that scrolls away with the page, and `HintLine`, a line of help or of what went wrong.
- `WithinPadding` and `edgePad`, for a `SectionHeader` in a box that has its own space at the sides.
- `snack` of `PageSheet`, for messages above its buttons, and `onLongClick` of `CoverCard`.

### Changed

- Breaking: `codeBlock` of `Markdown` gets a fourth value, `found`.

## [0.2.0] - 2026-12-26

### Added

- Icons of our own, the same as in the desktop library: nine round marks such as `mark-working` and `mark-done`, five hexagons that fill up from `hexagon` to `hexagon-done`, and `panels`. `hexagonOf` gives the hexagon for a percentage.
- `ButtonVariant.Raised` for a card, `ButtonSize.Slim` for three in a card, and `opens` for a button that opens choices.
- `ButtonsAcross` for answers of different lengths, `Rest` to hold the buttons of a card that took the place of another, and `noTaps`.
- `RowTime`, `MarkButton` and `stateLine` for the ends and the second line of a `ListRow`, with its `menuButton` and `metaClamp`.
- `SwipeRow` draws what is behind the row from the `icon` and name of a `SwipeAction`, so `background` can be left out.
- `CoverCard` and `CardGrid`, for things people know by a picture.
- `lazyGroup` takes a `limit`, `SectionHeader` a `menu`, `MoreRow` an `icon` and `ChoiceRow` a `leading`.
- `LocalMenuDot`, a dot on the menu button of every `PageHeader`.
- `Loading(small = false)` fills a page, and `action` of `ErrorState` names its button.
- `foot` of `Sheet`, which also takes a null `title`. `PageSheet` takes `onBack`, `end`, `color` and `scroll`.
- `forGood` of `ConfirmDialog`, for what cannot be undone, and `FullPage`, a page over everything.
- `raised`, `focus` and `onFilter` of `SearchField`, and `maxLines` and `onCaret` of `InlineField`.
- `TickMark` and `RadioMark`, the box and the circle for a row of your own.
- `pills` of `Tabs`: every view is in sight, on two lines when needed.
- `rememberNow`, `edgeFade`, `bottomFade`, the colour of a `StatTone` and `rememberCopyText(quiet = true)`.
- The sizes `cardW` and `phoneW`.
- `Tokens.radiusXlarge`, and the text styles `Type.pageTitle` and `Type.lead`.
- Systematic names for colours and sizes, the same as in the desktop library: seven colours with six parts each, such as `textSuccess`, names for text, backgrounds and borders, and `space`, `height`, `radius` and `icon` sizes in `Tokens` by step.
- Seven ready themes in `Themes`, the same as in the desktop library: Violet (the default), Rose, Blue, Teal, Orange, Graphite and the black and white Ink. Each has its own value for every colour in light and dark. `TileworkTheme` takes one, `Themes.all` lists them, `Themes.byId` finds one by the `id` an app keeps, and `Themes.of` makes your own from two accents.
- The colours `backgroundQuiet`, a filled surface that shows on the page, `backgroundLane` and `backgroundLaneCard` for a board, and `scrim`, the veil behind a dialog.
- `Contrast.check` also tests that a chosen row and a quiet surface show on what is under them.
- A website of the docs in `site`, with an overview in seven groups and a search.
- A page for every component in `docs/components`: when to use it, a picture of its example, its variants, states and parameters.
- The pages say how each component behaves with TalkBack and long text, and every example compiles as it stands.
- `ButtonRow` for two or three buttons that share the width.
- `MoreRow`, the same line with words of your own.
- `raw` of `ErrorState`: the message of the system behind "Show details".
- `plain` of `Tabs`: the chosen tab is only darker and heavier.
- `PartBar`, the bar of `ShareBar` without its words.
- `CloseHeader` for a page that covers everything.
- `InlineField` for text that is changed where it stands.
- `MenuEntries` makes a menu from a list, with at most six lines at first, and `MoreButton` takes an `icon`.
- `PageSheet`, the page of one thing over the list it came from.
- `muted` of `Markdown`.
- `rememberPasteText` reads the text on the clipboard.
- `Steps`, the numbered steps of a task.
- `highlight` marks the words of a search in a text.

### Changed

- Breaking: `ButtonVariant` and `ButtonSize` have a value more, so a `when` over them needs it.
- `fill` is a little lighter in dark, so it shows on the page.
- Breaking: the colours are the violet and greys of the desktop library, from one file for both. The main button is violet in place of black or white.
- `withAccent` and `Themes.of` also colour the main button, what is on and the chosen row. A pale accent takes dark text.
- The `primary` of Material is `primary` in place of `accent`, so a plain Material button looks like a `Btn`.
- `fill` is behind a neutral `Tag`, `Badge` and `SegmentedControl`, and `segment` is the chosen part of the last.
- `errFill` is the fill of a button that deletes, with `onErr` on it.
- The gallery app opens on a list of names in seven groups, and light or dark and the themes have a page of their own. Each component has one page that shows one part at a time.
- Breaking: `ButtonVariant` is `Filled`, `Outlined` (the default), `Danger` and `Plain`. `Tinted` and `Gray` are gone: use `Outlined`.
- Buttons are pills, and a medium one is 44dp high. Cancel is outlined in every dialog, and `FormSheet` fills its button once the form is ready.
- What is chosen or on takes the colour of the main button in place of the accent: `Switch`, `Tabs`, `NavBar`, `NavRail`, `IconBtn`, `ChoiceRow` and the outline of a field in use.
- Breaking: `SerifTitle`, `SerifHeading`, the `serif` of `PageHeader` and `SectionHeader`, and the `icon` of `PageHeader` are gone. All titles look the same.
- The buttons of a `PageHeader` stand beside the first line of its title. Titles are 20sp and semibold.
- `ShowAll` is a muted line over the full width, with `start` to line it up with the rows.
- `SwipeRow` runs its action once, when the finger lets go after 96dp. A quick flick no longer runs it. `DragSwipeRow` takes `start` and `end` to turn off a side.
- An `EmptyState` or `ErrorState` that fills a page starts a third down the screen in place of its middle.
- A `Chip` is at least 48dp wide.
- `WorkArc` turns smoothly, at a low frame rate.
- Warnings are amber in place of blue-grey: `warn`, `modified`, `warnContainer` and `onWarnContainer`.
- Every colour of `DarkColors` and `LightColors` meets the contrast rules. Light `fgMuted`, `fgFaint`, `accent`, some `hue` and most `ansi` colours are a little darker, and dark `hueViolet` is lighter.
- `Contrast.check` leaves nothing out. Colours you copied from an older palette can fail it now.
- The hint of a `Checkbox`, `Switch` or `RadioGroup` stands right under its label, and the box stays beside the first line. A small `Switch` ends at the margin.
- A `Checkbox` or `Switch` that is off limits is as strong as its text. It was faded twice.
- A `TextField` that is off is faded like a `Select`, also without a label.
- Icons at the ends of a `TextField` are muted, and the text of a round one starts 16dp in. The icon of `SearchField` is 20dp.
- `FieldSize.Lg` is 56dp high. It was as high as `Md`.
- The chosen part of a `SegmentedControl` has a fill and heavier text in place of an outline, and the control is round like a button.
- The thumb of a `Slider` reaches the margins, and the ends of its track have no dots.
- A chosen `Chip` has the accent colour, and the dashed outline of a `quiet` one is softer.
- A `Link` that is off is faded. It looked like any muted text.
- The dialogs of `DateField` and `TimeField` look like the others: the same corners and buttons, and the chosen day or hour in the colour of the main button.
- The pages of a `NavRail` that are not chosen have muted names, as in `NavBar`.
- `Tabs` that do not fit fade at the edge.
- `Breadcrumbs` start at the margin, and the title of a `CloseHeader` where the one of a `PageHeader` does.
- The icon `clock` is a plain clock, also in a `TimeField`. It was the same as `history`.
- What informs, is new or runs has a blue fill in a `Banner`, `Tag` and `Badge`: `infoContainer` and `onInfoContainer`. In the dark theme it looked like the neutral one.
- A `Tag` has 2dp above and below its word.
- `StateIcon` shows a check mark for done and a cross for failed. They were two dots that differed only in colour.
- The value of a `Chevron` or `SettingsRow` stands close to the arrow.
- An icon button at the end of a `SectionHeader` is in line with the arrows and menus of the rows below it.
- The title of an `EmptyState` or `ErrorState` has the text colour, so it stands out from the hint.
- The error of `LoadMore` has room above the button.
- In a `KeyValueList` the label stands beside the first line of a long value, which has the same room around it as the others.
- The `mark` of a `Meter` stands out from the bar, and without an `amount` it says 104% for a value over the limit. It stopped at 100%.
- The time, the dot or icon and the title of a `TimelineRow` are in line, and all titles start at the same place.
- The line between `Steps` is as soft as other lines, and each title is in line with its number.
- A `CodeBlock` without a language has no empty line above the code, and its copy icon is 20dp.
- A table in `Markdown` has the soft lines of `Table` and none at its end, and a list inside a list stands as close as its other lines.
- The dot of the page that shows in a `Carousel` is wider than the others.
- `ChartTooltip` has a thin edge and more room, so it does not blend into the page.
- The `baseline` of a `LineChart` is dashed, as its docs say, and strong enough to see.
- The rows of `PairBars` stand apart, and the names beside a line and under a `ShareBar` have more room.
- The icon of a `Dialog` is muted in place of the accent colour, unless it warns.
- The title of a `FormSheet`, and of a `Sheet` with a back arrow, starts where the one of a `PageHeader` does.
- `MenuEntries` without icons leave no empty place for them, and a `MenuLabel` starts where the icons do.
- The text of a `ToastCard` is as large as that of a `Toast`.

### Fixed

- The gallery and the sample app turn around in a language that reads from right to left.
- TalkBack says that `Button`, `IconBtn` and `Fab` are buttons.
- People who use TalkBack can jump to the title of a `PageHeader` and to every `SectionHeader`.
- The arrows of `PageHeader`, `Sheet`, `SectionHeader` and `Chevron` turn around in a language that reads from right to left.
- `Tabs`, `ChipRow`, `Breadcrumbs` and `CodeBlock` fade at the side that hides more, also from right to left.
- From right to left the bars of `BarChart` and `PairBars` start at their names, and the days and steps of `LineChart` and `CurveChart` stay under their points.
- A `CodeBlock` starts at the left in every language.
- A number keeps its sign in front and its unit behind it between words that read from right to left: in `StatTile`, `KeyValueList`, `Meter`, `Slider`, `Badge`, `SettingsRow` and the charts.
- The buttons of a `TextDialog`, `DateDialog`, `DateRangeDialog` and `TimeDialog` stand apart from right to left, and those of a `Dialog` go under each other when they do not fit.
- From right to left a `CodeField` with fewer digits stands on the side of its label.
- A `Chip` is higher with a larger text size. It cut the text off at the top and bottom.
- A `Button` and an `ExtendedFab` wrap their text when it does not fit, and a `ButtonRow` puts buttons that do not fit below.
- The choices of a `SegmentedControl` stand under each other when a word does not fit. Words were broken in two.
- A column of a `Table` and a label of a `KeyValueList` are at least as wide as their longest word. Words were broken in two.
- The labels of `BarChart`, `PairBars`, `LineChart`, `CurveChart` and `HeatLegend` do not break, touch or get cut at a large text size.
- A row of `PairBars` is at least 48dp high, so it can be tapped. It was 18dp.
- The numbers of a list in `Markdown` stay on one line, also from 10 and with a large text size.
- The badge of a `BadgedIcon` covers only the corner of the icon.
- The number in a `PercentRing` keeps the size of the ring with a large text size.
- With a large text size the icon and the cross of a `Banner` and the numbers of `Steps` stand beside the first line.
- A long value in `SettingsRow`, `Chevron`, `Meter`, `Slider` or `MenuItem` wraps and leaves half the width to its name, and what stands `below` a `ListRow` goes on the next line when it does not fit.
- With a large text size the names in a `NavBar` shrink to fit, but not below their usual size.
- People who use TalkBack can jump to the headings in `Markdown`.
- People who use TalkBack can jump to the title of a `Sheet` and a `FormSheet`, and the one of a `PageHeader` is read as a heading.
- TalkBack says that a `Chip` or `IconBtn` that is `on`, a `ListRow` or `TimelineRow` that is `selected` and a `MenuItem` that is `checked` is chosen, and that a `Chip` is a button.
- TalkBack offers to expand or collapse the group of a `SectionHeader` that folds.
- TalkBack reads the label of a `Select`, `Combobox`, `DateField`, `TimeField`, `CodeField` and `Slider` once, and both values of a `RangeSlider`.
- TalkBack reads the name of a `SearchField` that is filled and of the field in a `TextDialog`.
- TalkBack reads a bar of a `BarChart` and a part of a `ShareBar` with its values in one go, and the `meta` of a `Meter` too.
- An `EmptyState` or `ErrorState` that fills a page moves up when it does not fit, so its button is not cut off.
- A tile of a `Treemap` leaves out text that a large text size would cut.

## [0.1.0] - 2026-12-23

### Added

- The library as `io.github.anshuman13:tilework-compose`.
- Components for controls, fields, lists, navigation, sheets, dialogs, notices, charts and Markdown.
- A light and a dark theme, `withAccent` for your own accent colour, and `Contrast.check` to test it.
- `Strings` for the words that components show by themselves.
- A gallery app and a sample app.

[Unreleased]: https://github.com/anshuman13/tilework/commits/main/compose
