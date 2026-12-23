---
title: Theme
group: Layout
summary: The colours, words and text sizes that every component reads.
names: [TileworkTheme, ThemeMode, Strings, TextOptions, palette, withAccent, Contrast, LowContrast, SerifTitle, SerifHeading, motionOff, pushTransition, plural]
related: [app-scaffold, text]
since: 0.1.0
---

## When to use

- Once, around the whole app.

## Example

<!-- code: TileworkThemeSample -->
```kotlin
val mint = Color(0xFF7FD6B4)
val pine = Color(0xFF00664B)
TileworkTheme(
    dark = DarkColors.withAccent(mint, inverse = pine),
    light = LightColors.withAccent(pine, inverse = mint)
) {
    AppScaffold { inset ->
        Link("Open the garden plan", onClick = {}, Modifier.padding(inset))
    }
}
```
<!-- end -->

## Variants

![The colours of the theme as squares with their names](images/theme-its-colours-light.png)

Start from `DarkColors` and `LightColors`. `withAccent` sets your own accent colour with everything that belongs to it.

![A part of a page in the dark theme and one in the light theme](images/theme-both-palettes-in-one-page-light.png)

`ThemeMode.System` follows the phone.

The words that components show by themselves, such as Cancel, are fields of `Strings`. Pass a translated one for another language.

## Do and don't

- Do run `Contrast.check` on your colours in a test. It lists the pairs that are hard to read.
- Do read colours from `palette` and sizes from `Tokens` in what you draw yourself.
- Don't type a colour or a size in a component.

## Accessibility

- The colours are made for text that can be read in both themes. `Contrast.check` leaves out the few pairs of the built-in palettes that are lower.
- Check `motionOff` before you move something yourself, and skip the motion when it is true.

## API

### TileworkTheme

Wrap the whole app in this once; every component reads its colours and words from it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `dark` | `TileworkColors` | `DarkColors` | The colours of the dark theme. |
| `light` | `TileworkColors` | `LightColors` | The colours of the light theme. |
| `mode` | `ThemeMode` | `ThemeMode.System` | Which of the two shows. |
| `strings` | `Strings` | `Strings()` | The words that components show by themselves. |
| `text` | `TextOptions` | `TextOptions()` | What people may set for long texts and code. |
| `content` | `@Composable () -> Unit` | required | The whole app. |

### ThemeMode

Which palette shows; `System` follows the phone's setting.

Values: `System`, `Light`, `Dark`.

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
| `needsYou` | `String` | `"Needs you"` | The word for `RowState.Needs`. |
| `needsAttention` | `String` | `"Needs attention"` | Read out for a dot that warns. |
| `notStarted` | `String` | `"Not started"` | Read out for a dot of something that has not started. |
| `pending` | `String` | `"Pending"` | Read out for a dot of something that waits. |
| `running` | `String` | `"Running"` | The word for work that goes on. |
| `done` | `String` | `"Done"` | The word for work that is finished. |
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
| `pageOf` | `String` | `"%1 of %2"` | `%1` is the page that shows and `%2` how many there are. |
| `cancel` | `String = "Cancel",` | `none` | The button that leaves a dialog without a change. |
| `close` | `String = "Close",` | `none` | Read out for the button that closes a sheet. |
| `back` | `String = "Back",` | `none` | Read out for the back arrow. |
| `more` | `String = "More",` | `none` | Read out for `MoreButton`. |
| `clear` | `String = "Clear",` | `none` | Empties a field; read out in `SearchField`, shown in the dialog of a `DateField`. |
| `dismiss` | `String = "Dismiss",` | `none` | Read out for the button that takes a message away. |
| `dragHandle` | `String = "Drag handle",` | `none` | Read out for the handle of a sheet. |
| `discardTitle` | `String = "Discard changes?",` | `none` | The question when a changed form is closed. |
| `discardDetail` | `String = "What you changed here is not saved.",` | `none` | The line under `discardTitle`. |
| `discard` | `String = "Discard",` | `none` | The button that closes the form without saving. |
| `loading` | `String = "Loading",` | `none` | Stands in place of something that is loading. |
| `showAll` | `String = "Show all",` | `none` | Read out for a cut text that opens on tap. |
| `fold` | `String = "Fold",` | `none` | Read out for an open text that folds on tap. |
| `code` | `String = "Code",` | `none` | The name of copied code in the message `copied`. |
| `copyCode` | `String = "Copy code",` | `none` | Read out for the copy button of a code block. |
| `copied` | `String = "%s copied",` | `none` | `%s` is the name of what was copied. |
| `nothingToShow` | `String = "Nothing to show",` | `none` | Stands in place of an empty chart. |
| `noValuesInRange` | `String = "No values in this range",` | `none` | Stands in place of a chart without values in its range. |
| `noValuesYet` | `String = "No values yet",` | `none` | Stands in place of a chart that has no values yet. |
| `heatLegend` | `String = "Day change colours: -2% to +2%",` | `none` | Read out for `HeatLegend`. |
| `listening` | `String = "Listening",` | `none` | Read out for `LevelLine`. |
| `menu` | `String = "Menu",` | `none` | Read out for the button that opens the side list. |
| `selected` | `String = "Selected",` | `none` | Read out for the check mark of a chosen row. |
| `showAllCount` | `String = "Show all %s",` | `none` | `%s` is how many there are. |
| `needsYou` | `String = "Needs you",` | `none` | The word for `RowState.Needs`. |
| `needsAttention` | `String = "Needs attention",` | `none` | Read out for a dot that warns. |
| `notStarted` | `String = "Not started",` | `none` | Read out for a dot of something that has not started. |
| `pending` | `String = "Pending",` | `none` | Read out for a dot of something that waits. |
| `running` | `String = "Running",` | `none` | The word for work that goes on. |
| `done` | `String = "Done",` | `none` | The word for work that is finished. |
| `failed` | `String = "Failed",` | `none` | The word for work that failed. |
| `unread` | `String = "Unread",` | `none` | Read out for a dot on something new. |
| `ok` | `String = "OK",` | `none` | The button that takes over what was picked. |
| `choose` | `String = "Choose",` | `none` | Stands in a field where nothing is picked yet. |
| `search` | `String = "Search",` | `none` | Stands in the search field of a long list. |
| `noMatches` | `String = "Nothing found",` | `none` | Stands in a list when a search finds nothing. |
| `chosenCount` | `String = "%s chosen",` | `none` | `%s` is how many are chosen. |
| `increase` | `String = "Increase",` | `none` | Read out for the button that raises a number. |
| `decrease` | `String = "Decrease",` | `none` | Read out for the button that lowers a number. |
| `tryAgain` | `String = "Try again",` | `none` | The button after something failed to load. |
| `loadMore` | `String = "Load more",` | `none` | The button at the end of a list with more rows. |
| `pageOf` | `String = "%1 of %2",` | `none` | `%1` is the page that shows and `%2` how many there are. |

### TextOptions

What a user may set for long texts and code: `readingScale` makes the text under `readingDensity` larger or smaller, `codeSize` is the size of code, and `codeWrap` wraps long code lines in place of scrolling them.

| Name | Type | Default | What it does |
|---|---|---|---|
| `readingScale` | `Float` | `1f` | The size of long texts, as a factor. |
| `codeSize` | `TextUnit` | `Tokens.fsMd` | The text size of code. |
| `codeWrap` | `Boolean` | `false` | Whether long lines of code wrap. |
| `readingScale` | `Float = 1f,` | `none` | The size of long texts, as a factor. |
| `codeSize` | `TextUnit = Tokens.fsMd,` | `none` | The text size of code. |
| `codeWrap` | `Boolean = false` | `none` | Whether long lines of code wrap. |

### palette

The colours of the theme around this element, for what your app draws itself.

```kotlin
val palette: TileworkColors @Composable get()
```

### withAccent

This palette with your accent and a soft surface made from it. `inverse` is the accent on the snack, whose colours are those of the other palette: give the accent you use there.

```kotlin
fun TileworkColors.withAccent(accent: Color, inverse: Color): TileworkColors
```

### Contrast

The contrast rules (WCAG) of the palettes; check your own colours with them in a test of your app.

| Name | Type | Default | What it does |
|---|---|---|---|
| `check` | `fun(colors: TileworkColors)` | `none` | * The pairs of `colors` below their minimum: empty when the colours are fine. Some pairs of `DarkColors` and * `LightColors` are too low themselves, such as muted text on a selected row; those are left out while both colours * are unchanged. |

### LowContrast

A pair of colours that is hard to read: the ratio it `got` and the `min` it needs. `text` and `on` are names of `TileworkColors`; `on` can be a wash, such as "ok 16% over surface".

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The name of the text colour. |
| `on` | `String` | required | The name of the colour behind it, or a wash. |
| `got` | `Double` | required | The contrast ratio of the two. |
| `min` | `Double` | required | The ratio they need. |
| `text` | `String,` | `none` | The name of the text colour. |
| `on` | `String,` | `none` | The name of the colour behind it, or a wash. |
| `got` | `Double,` | `none` | The contrast ratio of the two. |
| `min` | `Double` | `none` | The ratio they need. |

### SerifTitle

The title of a page that is read like an article.

```kotlin
val SerifTitle: TextStyle
```

### SerifHeading

The heading of a part of such a page.

```kotlin
val SerifHeading: TextStyle
```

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
