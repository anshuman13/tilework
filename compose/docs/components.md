# Using the components

Which component to use when. [foundations.md](foundations.md) has the rules for colour, text, layout and motion. [components](components) has a page for each.

## Choosing a control

| You need | Use |
|---|---|
| On or off, saved at once | `Switch`, or a `SettingsRow` with a `Toggle` |
| One of 2 to 4 short values | `SegmentedControl` |
| One of a longer list | `Select`, or `Combobox` when people need to search |
| Several values | `Checkbox`, chips in a `ChipRow` or `MultiCombobox` |
| A short task over the page | `Sheet` |
| The page of one thing from a list | `PageSheet` |
| A form with several fields | `FormSheet`, which asks before it drops changes |
| One line of text | `InlineField` where it stands, or `TextDialog` from a list |

## List rows

- A `ListRow` has a title and one short muted line. It has one badge at most, for its state.
- Show two actions at most and put the rest in a `MoreButton`, with the destructive ones last.
- Swiping and long press are shortcuts. The same action is also somewhere people can see it.

## Empty, loading and failed

- `EmptyState` says what will show here, with one action at most. Leave out a section that is empty.
- `Loading` stands in an empty page. Data that is already on screen stays while it is read again.
- `ErrorState` says what failed and offers a retry: "Could not load the notes." A raw message goes in `raw`, behind "Show details".

## Asking and undoing

- What can be undone happens at once, with Undo in a `Toast`.
- `ConfirmDialog` is for what cannot be undone. It says what will happen, and its button repeats the verb: "Delete".

## Forms

- Check the fields when the form is saved, and show one error under each field with `error`.
- Keep Save on (`ready = true` in a `FormSheet`). Pressing it with something missing shows the errors.
- When saving fails, keep what was typed.
