# Foundations

What every screen shares, whichever components it uses.

## Colour

### Using colour

- The accent is for links, the caret, a chosen `Chip` and the marks of your own app.
- `primary` is the main button and what is on, such as a switch. It has the same colour as the accent, or a shade of it.
- A screen has one `ButtonVariant.Filled` button at most. Every other one is outlined.
- Text is `fg` or `fgMuted`. `fgFaint` is for icons and things that are off, never for text.

### Names

- Seven colours have the same six parts: `success`, `textSuccess`, `backgroundSuccess`, `backgroundStrongSuccess`, `borderSuccess` and `borderStrongSuccess`.
- The others are `primary`, `highlight`, `info`, `warning`, `danger` and `neutral`. The fill of info is `infoFill`, because `info` is its text.
- Text on a fill is `onFill`, and `onPrimary` on `primary`.

### Status

- `ok` is green, `warn` is amber, `err` is red and `info` is blue.
- They stand beside a word or an icon, so nobody has to tell them apart by colour alone.

### Themes

- `Themes` has seven ready themes: Violet, Rose, Blue, Teal, Orange, Linear and the black and white Ink. Each has its own page, cards, fills, greys and accent. Pass one to `TileworkTheme`.
- In the settings of your app keep the `id` of a theme, and get it back with `Themes.byId`.
- `Themes.of` makes your own from two accents: a dark one for light and a light one for dark.
- `withAccent` sets your accent on a palette you changed yourself, with the main button and the surfaces that go with it.
- `ThemeMode.System` follows the phone.
- A theme has a shape too: the sizes, corners and looks of pills, property chips and the `Picker`. Pass your own as `shape` to `TileworkTheme`, with what differs from the usual one.
- Run `Contrast.check` on your own colours in a test.

## Text

- Pick a style by what the text is for, never by its size.
- Make a title stand out with weight and space before you use a bigger size.

## Layout

### Screens

- A `Group` or `Card` never sits inside another.
- Use one bar at the top and one at the bottom at most. Search and a `ChipRow` scroll away with the list.
- A long list shows its first rows and then `ShowAll`.
- On a tablet or a phone on its side, a `NavRail` takes the place of the `NavBar`.
- On a wide screen, keep a page at most 760dp wide with `Tokens.pageMax`.

### Space

- Space comes from `Tokens`, never from a typed number.
- `Tokens.spaceXxs` to `Tokens.spaceXxxl` are its steps. Heights, corners and icons have `Small`, `Medium` and `Large`.
- Side margins are 16dp, `Tokens.listPad`.
- Keep things that belong together 8dp apart, and groups 24dp.

## Icons

- One icon means one action in the whole app.
- In a `Menu`, give every item an icon or none.
- The label of an `IconBtn` says what it does. TalkBack reads it.

## Motion

- Something that comes in slows down at the end. Something that leaves speeds up.
- A spinner has a word beside it, because motion alone tells too little.
- Sheets and drawers follow the animator setting of the phone.
- Skip your own motion when `motionOff()` is true.

### In code

```kotlin
val move: AnimationSpec<Float> =
    if (motionOff()) snap() else tween(Tokens.motionDuration, easing = Tokens.motionEaseIn)
```

## Accessibility

### Touch and TalkBack

- Everything people can tap is at least 48 by 48dp, also when it looks smaller.
- What a swipe or a long press does can also be done with a button.
- Each `IconBtn` has a label for TalkBack.
- Give an icon a `desc` only when no text beside it says the same.

### Reading

- Text has a contrast of at least 4.5 to 1 with what is behind it, and icons and outlines 3 to 1.
- The ready themes pass. `Contrast.check` tests your own colours.
- Colour never says something alone. Put a word or an icon beside it.
- Text grows with the text size of the phone. Try each screen at the largest size.
- From right to left everything turns around, but days and code still run from the left. Your app needs `android:supportsRtl="true"`.

### States

- Something that is off is still there, faded: 38% for buttons and 50% for fields and choices.
- What is chosen gets a fill and one more sign, such as a check mark, an outline or heavier text.
- The field people type in has an outline. With an error the outline is red and the reason is under it.
- While a list loads for the first time, show `SkeletonRows` or `Loading`. After that, keep the old rows in view.

### In code

Test your own colours. The list is empty when all of them can be read:

```kotlin
val mine = Themes.of("Mine", light = Color(0xFF00664B), dark = Color(0xFF7FD6B4))
assertEquals(emptyList<LowContrast>(), Contrast.check(mine.light))
assertEquals(emptyList<LowContrast>(), Contrast.check(mine.dark))
```

## Writing

- Use sentence case and short verbs: "Copy link", "Mark as unread".
- Work in progress names itself and ends in an ellipsis: "Saving…".
- The button of a dialog repeats the verb of its question: "Delete this note?" has "Delete".
- An error says what failed and what people can do about it.
- An empty page says what will show here.

### In code

The words that components show by themselves are in `Strings`. Pass your own for another language:

```kotlin
TileworkTheme(Themes.Blue, strings = Strings(cancel = "Avbryt", close = "Lukk", search = "Søk")) {
    AppScaffold { inset ->
        Link("Åpne planen", onClick = {}, Modifier.padding(inset))
    }
}
```
