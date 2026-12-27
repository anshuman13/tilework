# Using the components

Which component to use, and how. `cargo run --example gallery` shows each one, and
`cargo doc --open` has its code. The names below are those in the code. [Foundations](foundations) says why, from
the design principles to colour, layout and writing. [Patterns](patterns) shows components that
work together, such as in a form: an example and three rules on each page.

## The page

- Give a page one job and one primary action. `kit::root` holds the window, `kit::side` a list at its side, and
  `kit::held(head, kit::page(id, kit::body()))` a title that stays while the rest scrolls.
- A page has one scroll area. Put its header outside it, and no scroll area inside it.
- A group is a `kit::section` label over one `kit::card` or `kit::list`. Do not put a card in a card, or a card around each row.
- Take spaces from `tokens::SPACE_*`: 4 to 8 inside a control, 8 between controls, 24 between sections.
- When there is little room, text wraps and its row grows. Icons, counts and buttons keep their size.

`PageLayout` has these shapes ready. [Choosing a layout](foundations/choosing-a-layout.md) says which one to take.

| Page | What is on it |
| --- | --- |
| List | the title and its actions, a line with views and filters, then rows from edge to edge under group headers |
| Board | the same bar, then a column of cards for each state |
| Detail | the way back and its actions, the title, what there is to read, and the facts beside it |
| Settings | groups of rows with a title and its value; a `Switch` or `Choices::segments` where one fits |
| Dialog or side panel | a title, one form or list, and one primary action at the end |

## Rows and lists

- A row is a title, one short muted line and at most two actions: `kit::row` with `kit::lines`. More actions go in `menu::more`,
  the one that deletes last.
- Give a row at most one `Badge` or `kit::pill`, for its state. It does not repeat the title.
- Show the first 5 to 7 rows, then `kit::show_all`. For hundreds of rows take `in_view::LongList`, which builds only those in
  view.
- `keys::over` moves over the rows with the arrow keys, and makes the list one Tab stop. `kit::stop_on` marks the row it starts at.
- `Timeline` tells what happened to one thing, or which step a job is at.
- `table` is for rows whose columns are compared or sorted.

## Buttons

- `Button::primary` once on a page. The other buttons are plain or quiet.
- A label is a short verb: "Save", "Copy link".
- `Button::others` when one of several ways to do the same is used most, such as "Book now" and "Hold for a day".
- `IconButton` for a common action with an icon people know. One icon means one action in the whole app. Show at most three in
  a row and put the rest in a menu.
- Hide an action that can never apply here. Disable one that can apply after a change.
- Offer every action without hover or right-click too.
- In a menu, all items have an icon or none has.

## Choices and fields

| What is asked | Component |
| --- | --- |
| On or off, at once | `Switch` |
| On or off, saved with a form | `Checkbox` |
| One of 2 to 4 short values | `Choices::segments` |
| One of up to 5 longer values | `Choices::radio` |
| One of about 5 to 15 | `Field::select` |
| One of more, or several of them | `Field::combobox` |
| A day or a time | `Field::date`, `Field::time` |
| Files | `FilePicker` |
| Which part of the page to show | `Choices::tabs` |

- A switch and a choice save at once. A form has one Save, which stays enabled; pressing it shows what is wrong.
- `Field::error` shows one error, under its field. Check when the form is saved, and again while the user corrects it.
- Keep what the user typed when saving fails.

## Colour

- The accent marks what can be pressed and where the user is: focus, links, switches that are on. Do not use it for headings
  or for icons that do nothing.
- `ok` is for done, `warn` for a risk, `err` for failed, late or deleting. Always put a word or an icon beside the colour.
- Muted text (`fg_muted`) is for descriptions and times. Don't use it for the only label of a control.
- The `hue_*` colours tell things apart in charts, tags and tiles, and have no other meaning.

## Text

- `tokens::TEXT_BODY` for rows, fields and running text, `TEXT_SMALL` for descriptions, `TEXT_META` for section labels and
  times, `TEXT_LARGE_TITLE` once, for the title of the page.
- Show order with weight and space before adding another size.
- Sentence case, plain words, no exclamation marks. A settings row shows its value ("Off") and no sentence about it.
- Work in progress ends in an ellipsis: "Saving…".

## Empty, loading, failed

- `kit::empty` is one line in a list: "No notes". `kit::empty_state` is for a whole empty page and says what will be there and
  how it gets there. Leave out a group with nothing in it.
- `kit::loading` shows nothing for 300 ms, then muted bars. Keep data that is already on the page while it is read again.
- `kit::failed` says in one line what failed, with Retry: "Could not load the notes". Do not show codes; the system's own words
  go behind Details.

## Questions and messages

- Ask only before something that cannot be undone. `kit::dialog` states what will happen, and its button repeats the verb:
  "Delete".
- Do everything else at once and offer Undo, in `Toasts` or in a `kit::note` at the foot of the page.
- `Banner` is for something about the whole page that stays true for a while, such as being offline.
- `Modal` is for a short task over the page, `Modal::side` for one that needs the list beside it. `popover` shows a little more
  at a click.

## Keyboard and motion

- Escape closes what is on top first. Closing a dialog gives the focus back to the page.
- When a dialog opens with a field in it, put the focus in that field.
- Hover and selection change at once. Lists and pages do not slide.
- Put a word beside a `Spinner`.
