# Foundations

What every screen shares, whichever components it uses.

## Accessibility

- Everything people can tap is at least 48 by 48dp, also when it looks smaller.
- Text has a contrast of at least 4.5 to 1 with what is behind it, and icons and outlines 3 to 1. The built-in palettes pass, and `Contrast.check` tests your own colours.
- Colour never says something alone. Put a word or an icon beside it.
- Each `IconBtn` has a label for TalkBack. Give an icon a `desc` only when no text beside it says the same.
- Text grows with the text size of the phone. Try each screen at the largest size.
- What a swipe or a long press does can also be done with a button.

## Layout

- A `Group` or `Card` never sits inside another.
- Use one bar at the top and one at the bottom at most. Search and a `ChipRow` scroll away with the list.
- A long list shows its first rows and then `ShowAll`.
- On a tablet or a phone on its side, a `NavRail` takes the place of the `NavBar`.
- On a wide screen, keep a page at most 760dp wide with `Tokens.pageMax`.

## States

- Something that is off is still there, faded: 38% for buttons and 50% for fields and choices.
- What is chosen gets a fill and one more sign, such as a check mark, an outline or heavier text.
- The field people type in has an outline. With an error the outline is red and the reason is under it.
- While a list loads for the first time, show `SkeletonRows` or `Loading`. After that, keep the old rows in view.

## Writing

- Use sentence case and short verbs: "Copy link", "Mark as unread".
- Work in progress names itself and ends in an ellipsis: "Saving…".
- The button of a dialog repeats the verb of its question: "Delete this note?" has "Delete".
- An error says what failed and what people can do about it.
- An empty page says what will show here.

## Theming

- `Themes` has six ready themes: Rose, Blue, Violet, Teal, Orange and Graphite. Pass one to `TileworkTheme`, or make your own from two accents with `Themes.of`.
- `withAccent` sets your own accent colour, and the soft surface that goes with it.
- Give each theme its own accent: a light one on dark, a dark one on light.
- `ThemeMode.System` follows the phone.
- The words that components show by themselves are in `Strings`. Pass your own for another language.
- Run `Contrast.check` on your colours in a test.

## Colour

- The accent is for links, the caret and the marks of your own app. What is chosen or on takes the colour of the text.
- A screen has one `ButtonVariant.Filled` button at most. Every other one is outlined.
- `warn` is amber, `ok` green and `err` red. They stand beside a word or an icon, so nobody has to tell states apart by colour alone.
- Text is `fg` or `fgMuted`. `fgFaint` is for icons and things that are off, never for text.

## Text

- Make a title stand out with weight and space before you use a bigger size.
- Pick a style by what the text is for, never by its size.

## Spacing

- Space comes from `Tokens`, never from a typed number.
- Side margins are 16dp, `Tokens.listPad`.
- Keep things that belong together 8dp apart, and groups 24dp.

## Icons

- One icon means one action in the whole app.
- In a `Menu`, give every item an icon or none.
- The label of an `IconBtn` says what it does. TalkBack reads it.

## Motion

- Sheets and drawers follow the animator setting of the phone.
- A spinner has a word beside it, because motion alone tells too little.
- Something that comes in slows down at the end. Something that leaves speeds up.
- Skip your own motion when `motionOff()` is true.
