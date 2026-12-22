# Using the components

Which component to use when. The gallery shows how each one looks, and [coverage.md](coverage.md) lists them all.

## Colour

- The accent marks what you can act on and where you are: links, the open tab, a switch that is on. Headings and icons that do nothing are never in the accent colour.
- A screen has one `ButtonVariant.Filled` button at most.
- `ok`, `warn` and `err` stand beside a word or an icon, so nobody has to tell states apart by colour alone.
- Text is `fg` or `fgMuted`. `fgFaint` is for icons and things that are off, never for text.

## Text

- Use sentence case and short verbs: "Copy link", "Mark as unread".
- Work in progress names itself and ends in an ellipsis: "Saving…".
- Make a title stand out with weight and space before you use a bigger size.

## Icons

- One icon means one action in the whole app.
- In a `Menu`, give every item an icon or none.
- The label of an `IconBtn` says what it does. TalkBack reads it.

## Layout

- Space comes from `Tokens`. Side margins are 16dp, and a `Group` or `Card` never sits inside another.
- Use one bar at the top and one at the bottom at most. Search and a `ChipRow` scroll away with the list.
- A long list shows its first rows and then `ShowAll`.

## List rows

- A `ListRow` has a title and one short muted line. It has one badge at most, for its state.
- Show two actions at most and put the rest in a `MoreButton`, with the destructive ones last.
- Swiping and long press are shortcuts. The same action is also somewhere people can see it.

## Choosing a control

| You need | Use |
|---|---|
| On or off, saved at once | `Switch`, or a `SettingsRow` with a `Toggle` |
| One of 2 to 6 short values | `SegmentedControl` |
| One of a longer list | `Select`, or `Combobox` when people need to search |
| Several values | `Checkbox`, chips in a `ChipRow` or `MultiCombobox` |
| A short task over the page | `Sheet` |
| A form with several fields | `FormSheet`, which asks before it drops changes |
| One line of text | `TextDialog` |

## Empty, loading and failed

- `EmptyState` says what will show here, with one action at most. Leave out a section that is empty.
- `Loading` stands in an empty page. Data that is already on screen stays while it is read again.
- `ErrorState` says what failed and offers a retry: "Could not load the notes." Never show a raw code.

## Asking and undoing

- What can be undone happens at once, with Undo in a `Toast`.
- `ConfirmDialog` is for what cannot be undone. It says what will happen, and its button repeats the verb: "Delete".

## Forms

- Check the fields when the form is saved, and show one error under each field with `error`.
- Keep Save on (`ready = true` in a `FormSheet`). Pressing it with something missing shows the errors.
- When saving fails, keep what was typed.

## Motion

Sheets and drawers follow the animator setting of the phone. A spinner has a word beside it, because motion alone tells too little.
