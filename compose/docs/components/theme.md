---
title: Theme
group: Layout
summary: The colours, shapes, words and text sizes that every component reads.
names: [TileworkTheme, ThemeColors, Themes, ThemeMode, TileworkShape, PillsShape, PropChipShape, PropFactShape, PropPanelShape, RingShape, InlineFieldShape, PickerShape, PickRows, CloseLook, themeShape, Strings, TextOptions, palette, withAccent, Contrast, LowContrast, motionOff, pushTransition, plural]
related: [app-scaffold, text]
since: 0.1.0
---

## When to use

- Once, around the whole app.

## Example

![A card with a link and a button in blue](images/theme-example-light.png)

<!-- code: ThemesSample -->
```kotlin
TileworkTheme(Themes.Blue) {
    Panel(Modifier.fillMaxWidth()) {
        Heading("Garden plan", role = HeadingRole.Headline)
        Link("Read the guide", onClick = {})
        Button("Open", onClick = {}, variant = ButtonVariant.Filled)
    }
}
```
<!-- end -->

## Variants

### Ready themes

`Themes` has seven: Violet, Rose, Blue, Teal, Orange, Linear and the black and white Ink. An app that picks none gets Violet. Each has a value of its own for the page, cards, fills, lines, text, chosen rows and buttons, in light and in dark. The colours of status, code and charts keep their meaning.

Show `Themes.all` where people pick one, and keep its `id`: `Themes.byId` gives the theme back.

![The seven themes in light and in dark, each with a chosen row, a quiet fill and a button](images/theme-ready-themes-light.png)

### Your own accent

For the colour of your app. `Themes.of` makes a theme from two accents, a dark one for light and a light one for dark. To change more than the accent, start from `DarkColors` and `LightColors`; `withAccent` sets the accent with everything that belongs to it.

![The same card in green](images/theme-your-own-accent-light.png)

<!-- code: TileworkThemeSample -->
```kotlin
val mint = Color(0xFF7FD6B4)
val pine = Color(0xFF00664B)
TileworkTheme(
    dark = DarkColors.withAccent(mint, inverse = pine),
    light = LightColors.withAccent(pine, inverse = mint)
) {
    Panel(Modifier.fillMaxWidth()) {
        Heading("Garden plan", role = HeadingRole.Headline)
        Link("Read the guide", onClick = {})
        Button("Open", onClick = {}, variant = ButtonVariant.Filled)
    }
}
```
<!-- end -->

### Shape

A theme also decides sizes, corners and which colour a part takes. `TileworkShape` holds them, one group for each part that has them, and a theme from `Themes` brings its own. Pass `shape` to change some of them in any theme and leave out what stays. What you draw yourself reads them from `themeShape`.

![Two low chips in a panel with large corners](images/theme-shape-light.png)

<!-- code: ShapeSample -->
```kotlin
val round = TileworkShape(
    chip = PropChipShape(height = 28.dp, fill = TileworkColors::accentSoft),
    panel = PropPanelShape(corner = 24.dp)
)
TileworkTheme(Themes.Blue, shape = round) {
    PropPanel(onAdd = {}) {
        PropChip("Booked", icon = "mark-done", tint = palette.ok, onClick = {})
        PropChip("Garden", icon = "project", onClick = {})
    }
}
```
<!-- end -->

### Light and dark

`ThemeMode.System` follows the phone. Set `mode` to `Light` or `Dark` when people can choose in your app.

![A part of a page in the light theme and one in the dark theme](images/theme-both-palettes-in-one-page-light.png)

### Words

The words that components show by themselves, such as Cancel, are fields of `Strings`. Pass a translated one for another language.

## Do and don't

- Do run `Contrast.check` on your colours in a test. It lists the pairs that are hard to read.
- Do read colours from `palette` and sizes from `Tokens` in what you draw yourself.
- Don't type a colour or a size in a component.
- Don't put a second theme with another mode inside a page. It changes the icons of the status bar too.

## Accessibility

- The ready themes pass every rule of `Contrast.check`: 4.5 to 1 for text, 3 to 1 for icons and outlines.
- Check `motionOff` before you move something yourself, and skip the motion when it is true.

## API

### TileworkTheme

Wrap the whole app in this once; every component reads its colours, shape and words from it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `dark` | `TileworkColors` | `DarkColors` | The colours of the dark theme. |
| `light` | `TileworkColors` | `LightColors` | The colours of the light theme. |
| `mode` | `ThemeMode` | `ThemeMode.System` | Which of the two shows. |
| `strings` | `Strings` | `Strings()` | The words that components show by themselves. |
| `text` | `TextOptions` | `TextOptions()` | What people may set for long texts and code. |
| `shape` | `TileworkShape` | `TileworkShape()` | The sizes, corners and looks of the parts. |
| `content` | `@Composable () -> Unit` | required | The whole app. |

The same with one of the ready themes, such as `Themes.Blue`, or one you made with `Themes.of`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `theme` | `ThemeColors` | required | The colours in light and dark, and the shape. |
| `mode` | `ThemeMode` | `ThemeMode.System` | Which of the two shows. |
| `strings` | `Strings` | `Strings()` | The words that components show by themselves. |
| `text` | `TextOptions` | `TextOptions()` | What people may set for long texts and code. |
| `shape` | `TileworkShape` | `theme.shape` | The sizes, corners and looks of the parts; that of the theme when you leave it out. |
| `content` | `@Composable () -> Unit` | required | The whole app. |

### ThemeColors

The colours of an app in light and dark and the shape of its parts, for `TileworkTheme`. Take one of `Themes`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `id` | `String` | required | What an app keeps in its settings, such as "rose". It stays the same in later versions, on the desktop too. |
| `name` | `String` | required | The name people see where they pick a theme. |
| `light` | `TileworkColors` | required | The colours of the light theme. |
| `dark` | `TileworkColors` | required | The colours of the dark theme. |
| `shape` | `TileworkShape` | `TileworkShape()` | The sizes, corners and looks of the parts, in light and dark. |

### Themes

The ready themes. Each has every colour for light and dark, and all of them pass `Contrast.check`. The colours of status, code and charts keep their meaning.

| Name | Type | Default | What it does |
|---|---|---|---|
| `Violet` | `ThemeColors` | `none` | Violet links, marks and main button on violet greys: the theme of an app that picks none. |
| `Rose` | `ThemeColors` | `none` | Rose links, marks and main button on greys with a little rose. |
| `Blue` | `ThemeColors` | `none` | Blue links, marks and main button on greys with a little blue. |
| `Teal` | `ThemeColors` | `none` | Teal links, marks and main button on greys with a little teal. |
| `Orange` | `ThemeColors` | `none` | Orange links, marks and main button on greys with a little orange. |
| `Linear` | `ThemeColors` | `none` | Indigo marks and main button on near-black or white, after the app Linear, with a shape of its own. |
| `Ink` | `ThemeColors` | `none` | Black and white: no colour but for status, code and charts. |
| `all` | `List<ThemeColors>` | `none` | Every theme, in the order a list shows them, `Violet` first. |
| `byId` | `fun(id: String)` | `none` | The theme with this `id`, or null when there is none. "graphite" gives `Linear`, which took its place. |
| `of` | `fun(name: String, light: Color, dark: Color)` | `none` | * Your own theme from two accents: a dark one for the `light` theme and a light one for the `dark` theme. Its id is * its `name`. |

### ThemeMode

Which palette shows; `System` follows the phone's setting.

Values: `System`, `Light`, `Dark`.

### TileworkShape

What a theme decides besides its colours: sizes, corners, and which colour a part takes. Without arguments it is the usual shape; name only what you change.

| Name | Type | Default | What it does |
|---|---|---|---|
| `pills` | `PillsShape` | `PillsShape()` | The pills of `Tabs`. |
| `chip` | `PropChipShape` | `PropChipShape()` | A `PropChip` that a tap changes. |
| `fact` | `PropFactShape` | `PropFactShape()` | A `PropChip` that only tells. |
| `panel` | `PropPanelShape` | `PropPanelShape()` | A `PropPanel`. |
| `ring` | `RingShape` | `RingShape()` | The ring of a `PropChip` and a `DoneRing`. |
| `inlineField` | `InlineFieldShape` | `InlineFieldShape()` | An `InlineField`. |
| `picker` | `PickerShape` | `PickerShape()` | A `Picker`. |

### PillsShape

The pills of `Tabs`. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `side` | `Dp` | `8.dp` | Before the first pill and after the last. |
| `gap` | `Dp` | `4.dp` | Between two pills. |
| `height` | `Dp` | `40.dp` | The height of the chosen pill. What takes the tap stays 48dp. |
| `minWidth` | `Dp` | `0.dp` | The least width of a pill. |
| `corner` | `Dp` | `999.dp` | The corners of a pill. |
| `fill` | `(TileworkColors) -> Color` | `TileworkColors::selected` | The fill of the chosen pill. |
| `line` | `((TileworkColors) -> Color)?` | `null` | The line around the chosen pill; null for none. |
| `chosenInk` | `(TileworkColors) -> Color` | `TileworkColors::fgStrong` | The name on the chosen pill. |
| `countInk` | `(TileworkColors) -> Color` | `TileworkColors::fgMuted` | The count on the chosen pill. |
| `filterInk` | `(TileworkColors) -> Color` | `TileworkColors::fgStrong` | The icon of the filter button and its count. |
| `filterOnInk` | `(TileworkColors) -> Color` | `TileworkColors::accentText` | That icon while a filter is on and nothing counts them. |
| `restStyle` | `TextStyle` | `Type.subheadline` | The text style of the pills that are not chosen. |
| `filterIcon` | `String` | `"list-filter"` | The name of the icon of the filter button. |
| `filterIconSize` | `Dp` | `20.dp` | The size of that icon. |
| `filterPad` | `Dp` | `14.dp` | On both sides of that icon. |
| `dividerAlpha` | `Float` | `1f` | How strong the line before the filter button is, of 1. |

### PropChipShape

A `PropChip` that a tap changes. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `height` | `Dp` | `32.dp` | The least height that is drawn. |
| `touch` | `Dp` | `48.dp` | The room it keeps for a finger, also between two lines of chips. |
| `padStart` | `Dp` | `12.dp` | Before the icon. |
| `padEnd` | `Dp` | `12.dp` | After the text. |
| `padVertical` | `Dp` | `4.dp` | Above and below the text. |
| `gap` | `Dp` | `4.dp` | Between the icon and the text. |
| `corner` | `Dp` | `999.dp` | Its corners. |
| `line` | `((TileworkColors) -> Color)?` | `null` | The line around it; null for none. |
| `iconSize` | `Dp` | `18.dp` | The size of the icon. |
| `fill` | `(TileworkColors) -> Color` | `TileworkColors::fill` | The fill. |
| `ink` | `(TileworkColors) -> Color` | `TileworkColors::fg` | The text of a value that is set. |
| `unsetInk` | `(TileworkColors) -> Color` | `TileworkColors::fgMuted` | The text of a value that is not set. |
| `iconInk` | `(TileworkColors) -> Color` | `TileworkColors::fgMuted` | The icon of a value that is set, when it has no tint of its own. |
| `unsetIconInk` | `(TileworkColors) -> Color` | `TileworkColors::fgMuted` | The icon of a value that is not set, when it has no tint of its own. |

### PropFactShape

A `PropChip` that only tells. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `height` | `Dp` | `28.dp` | The least height. |
| `corner` | `Dp` | `999.dp` | Its corners. |
| `padVertical` | `Dp` | `2.dp` | Above and below the text. |
| `iconSize` | `Dp` | `18.dp` | The size of the icon. |
| `line` | `(TileworkColors) -> Color` | `TileworkColors::border` | The line around it. |

### PropPanelShape

A `PropPanel`. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `corner` | `Dp` | `16.dp` | Its corners. |
| `padVertical` | `Dp` | `2.dp` | Above and below the chips. |
| `fill` | `(TileworkColors) -> Color` | `TileworkColors::surface` | Its fill. |
| `addIconSize` | `Dp` | `20.dp` | The size of the icon of the button that adds a property. |
| `addFill` | `((TileworkColors) -> Color)?` | `null` | The fill of that button, which is then as high as a chip; null for the icon alone. |

### RingShape

The ring of a `PropChip` and a `DoneRing`. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `track` | `(TileworkColors) -> Color` | `TileworkColors::borderStrong` | The whole ring. |
| `fill` | `(TileworkColors) -> Color` | `TileworkColors::accent` | The part that is done. |

### InlineFieldShape

An `InlineField`. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `placeholderInk` | `(TileworkColors) -> Color` | `TileworkColors::fgMuted` | The text that shows while it is empty. |

### PickerShape

A `Picker`. See `TileworkShape`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `maxWidth` | `Dp?` | `null` | Its greatest width; null for as wide as the screen lets it be. |
| `margin` | `Dp` | `24.dp` | The least room between it and the side of the screen. |
| `corner` | `Dp` | `16.dp` | Its corners. |
| `fill` | `(TileworkColors) -> Color` | `TileworkColors::raised` | Its fill. |
| `titleInk` | `(TileworkColors) -> Color` | `TileworkColors::fg` | Its title. |
| `side` | `Dp` | `16.dp` | Before the title, the headings and plain rows. |
| `headTop` | `Dp` | `4.dp` | Above the title. |
| `headEnd` | `Dp` | `4.dp` | After the button that closes it. |
| `headBottom` | `Dp` | `0.dp` | Under the title. |
| `close` | `CloseLook` | `CloseLook.Plain` | The button that closes it. |
| `rows` | `PickRows` | `PickRows.List` | How its values show. |
| `rowHeight` | `Dp` | `56.dp` | The least height of a plain row. |
| `dim` | `Float?` | `null` | How dark the page behind it gets, of 1; null for what the phone does. |
| `blur` | `Dp` | `0.dp` | How far the page behind it is blurred, on a phone that can; 0 for not. |

### PickRows

How the values of a `Picker` show.

Values: `List`, `Plain`.

### CloseLook

The button that closes a `Picker`.

Values: `Plain`, `Round`.

### themeShape

The shape of the theme around this element, for what your app draws itself.

```kotlin
val themeShape: TileworkShape @Composable get()
```

### Strings

The words the components show or read out by themselves; pass your own to `TileworkTheme` for another language.

| Name | Type | Default | What it does |
|---|---|---|---|
| `cancel` | `String` | `"Cancel"` | The button that leaves a dialog without a change. |
| `close` | `String` | `"Close"` | Read out for the button that closes a sheet. |
| `back` | `String` | `"Back"` | Read out for the back arrow. |
| `more` | `String` | `"More"` | Read out for `MoreButton`. |
| `clear` | `String` | `"Clear"` | Empties a field; read out in `SearchField`, shown in the dialog of a `DateField`. |
| `dismiss` | `String` | `"Dismiss"` | Read out for the button that takes a message away. |
| `dragHandle` | `String` | `"Drag handle"` | Read out for the handle of a sheet. |
| `discardTitle` | `String` | `"Discard changes?"` | The question when a changed form is closed. |
| `discardDetail` | `String` | `"What you changed here is not saved."` | The line under `discardTitle`. |
| `discard` | `String` | `"Discard"` | The button that closes the form without saving. |
| `loading` | `String` | `"Loading"` | Stands in place of something that is loading. |
| `showAll` | `String` | `"Show all"` | Read out for a cut text that opens on tap. |
| `fold` | `String` | `"Fold"` | Read out for an open text that folds on tap. |
| `code` | `String` | `"Code"` | The name of copied code in the message `copied`. |
| `copyCode` | `String` | `"Copy code"` | Read out for the copy button of a code block. |
| `copied` | `String` | `"%s copied"` | `%s` is the name of what was copied. |
| `nothingToShow` | `String` | `"Nothing to show"` | Stands in place of an empty chart. |
| `noValuesInRange` | `String` | `"No values in this range"` | Stands in place of a chart without values in its range. |
| `noValuesYet` | `String` | `"No values yet"` | Stands in place of a chart that has no values yet. |
| `heatLegend` | `String` | `"Day change colours: -2% to +2%"` | Read out for `HeatLegend`. |
| `listening` | `String` | `"Listening"` | Read out for `LevelLine`. |
| `menu` | `String` | `"Menu"` | Read out for the button that opens the side list. |
| `selected` | `String` | `"Selected"` | Read out for the check mark of a chosen row. |
| `showAllCount` | `String` | `"Show all %s"` | `%s` is how many there are. |
| `showMoreCount` | `String` | `"Show %s more"` | `%s` is how many more there are. |
| `filter` | `String` | `"Filter"` | Read out for the filter button of a `SearchField`. |
| `filters` | `String` | `"Filters"` | The title of a `FilterSheet`. |
| `clearAll` | `String` | `"Clear all"` | The button that takes all filters away. |
| `addProperty` | `String` | `"Add a property"` | Read out for the button of a `PropPanel`. |
| `chooseNone` | `String` | `"Choose none"` | Read out for the button of an `ActionBar` that ends the choosing. |
| `morePages` | `String` | `"More pages"` | Read out for the button of a `FloatingBar` that shows the other pages. |
| `needsYou` | `String` | `"Needs you"` | The word for `RowState.Needs`. |
| `needsAttention` | `String` | `"Needs attention"` | Read out for a dot that warns. |
| `notStarted` | `String` | `"Not started"` | Read out for a dot of something that has not started. |
| `pending` | `String` | `"Pending"` | Read out for a dot of something that waits. |
| `running` | `String` | `"Running"` | The word for work that goes on. |
| `done` | `String` | `"Done"` | The word for work that is finished. |
| `current` | `String` | `"Current"` | Read out for the step of `Steps` that people are at. |
| `stepOf` | `String` | `"Step %1 of %2"` | Read out for the number of a step; `%1` is the step and `%2` how many there are. |
| `failed` | `String` | `"Failed"` | The word for work that failed. |
| `unread` | `String` | `"Unread"` | Read out for a dot on something new. |
| `ok` | `String` | `"OK"` | The button that takes over what was picked. |
| `choose` | `String` | `"Choose"` | Stands in a field where nothing is picked yet. |
| `search` | `String` | `"Search"` | Stands in the search field of a long list. |
| `noMatches` | `String` | `"Nothing found"` | Stands in a list when a search finds nothing. |
| `chosenCount` | `String` | `"%s chosen"` | `%s` is how many are chosen. |
| `increase` | `String` | `"Increase"` | Read out for the button that raises a number. |
| `decrease` | `String` | `"Decrease"` | Read out for the button that lowers a number. |
| `tryAgain` | `String` | `"Try again"` | The button after something failed to load. |
| `loadMore` | `String` | `"Load more"` | The button at the end of a list with more rows. |
| `showDetails` | `String` | `"Show details"` | Shows the message of the system in an `ErrorState`. |
| `hideDetails` | `String` | `"Hide details"` | Hides that message again. |
| `pageOf` | `String` | `"%1 of %2"` | `%1` is the page that shows and `%2` how many there are. |

### TextOptions

What a user may set for long texts and code: `readingScale` makes the text under `readingDensity` larger or smaller, `codeSize` is the size of code, and `codeWrap` wraps long code lines in place of scrolling them.

| Name | Type | Default | What it does |
|---|---|---|---|
| `readingScale` | `Float` | `1f` | The size of long texts, as a factor. |
| `codeSize` | `TextUnit` | `Tokens.fsMd` | The text size of code. |
| `codeWrap` | `Boolean` | `false` | Whether long lines of code wrap. |

### palette

The colours of the theme around this element, for what your app draws itself.

```kotlin
val palette: TileworkColors @Composable get()
```

### withAccent

This palette with your accent in links and marks, on the main button, and in the soft and chosen surfaces. `inverse` is the accent on the snack, whose colours are those of the other palette: give the accent you use there.

```kotlin
fun TileworkColors.withAccent(accent: Color, inverse: Color): TileworkColors
```

### Contrast

The contrast rules (WCAG) of the palettes; check your own colours with them in a test of your app.

| Name | Type | Default | What it does |
|---|---|---|---|
| `check` | `fun(colors: TileworkColors)` | `none` | The pairs of `colors` below their minimum: empty when the colours are fine. |

### LowContrast

A pair of colours that is hard to read: the ratio it `got` and the `min` it needs. `text` and `on` are names of `TileworkColors`; `on` can be a wash, such as "ok 16% over surface".

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The name of the text colour. |
| `on` | `String` | required | The name of the colour behind it, or a wash. |
| `got` | `Double` | required | The contrast ratio of the two. |
| `min` | `Double` | required | The ratio they need. |

### motionOff

Whether the phone's animator setting is off; skip your own motion when it is.

```kotlin
fun motionOff(): Boolean
```

### pushTransition

The push between a list and its detail, for `AnimatedContent` over a nullable key: null is the list. Pass `motionOff` as `still`, and `zoom` when the detail grows out of a tile.

```kotlin
fun <S> AnimatedContentTransitionScope<S?>.pushTransition(still: Boolean, zoom: Boolean = false): ContentTransform
```

### plural

A count with its English word, such as "1 file" and "2 files"; give `many` when the plural is not word + s.

```kotlin
fun plural(n: Int, word: String, many: String = word + "s"): String
```
