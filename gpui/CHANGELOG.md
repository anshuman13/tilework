# Changelog

The form is that of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). A version is `0.x`: a breaking change raises the
middle number and has a line that starts with "Breaking:".

## [Unreleased]

### Added

- `Shape`, the sizes and looks of the parts, such as the height of a `GroupHeader`. Each `NamedTheme` has one, and `apply`
  sets it. `Theme::set_shape` gives your own and `Theme::of(cx).shape` reads the one in use. `Theme::set` gives the default.
- The icons `fold-open` and `fold-shut`, small filled triangles.
- `SearchMenu::nested` opens the entries of an `Entry::within` in a second menu at the side, with a field and check boxes of
  its own. `keys` shows the keys that open the menu, `open` and `on_open_change` open it from the app, and `anchor` places it.
- `CommandPalette::about` says what the commands act on, such as "2 trips", in a chip that Backspace takes away. The
  palette is wider then, with a box for each key.
- `Command::mark` gives the icon of a command a colour of its own.
- `FilterBar::framed` puts the filters in a box.
- The icons `backspace` and `layout-sidebar-right`.
- `Entry::icon`, for an entry made with `within`.
- `Choose::wide` and `Switch::quiet`, for a list of settings in a small panel.
- The colours `nav_selected` and `nav_hover`, for the open row of a `Sidebar` and one under the pointer, and `tab_selected`,
  for the open tab of a bar. They can be quieter than `list_selected`, and follow it until a theme gives them a value.
- `radius` and `line` of `GroupHeaderShape`, `radius` of `PillShape` and `FilterBarShape`, and `radius`, `ground` and `line` of
  `PropShape`.

### Changed

- A theme has a shape beside its colours. Linear has a `GroupHeader` 36 high with a faint triangle before its mark
  and a tint that ends at the right, an `ActionBar` 44 high, grey `Choices::pills` with smaller text, a `Prop` 24 high, and a `SearchMenu` with a taller field without an icon.
- Rose, Blue, Teal, Orange and Ink have a shape of their own too. Rose is round and tinted, Blue low with small corners, Teal
  has more room and an outlined tab, Orange a solid tab, and Ink is square with lines. Violet looks as in 0.5.0.
- The open row of a `Sidebar` is quieter in the dark colours of Linear.

### Fixed

- A build after `cargo package` in the same target folder looks for the icons in the right folder.
- The corners of `CommandPalette` are round. The ground of its list stood out of them.

## [0.5.0] - 2026-12-27

### Added

- `PageLayout`, whole pages for a list, a board, one thing and settings, with a place for the title, actions, views and facts.
- The page "Choosing a layout" in Foundations says whether to take a list, a table, a board or cards, and where colour goes.

## [0.4.0] - 2026-12-27

### Added

- The colour `list_selected_text`, for the chosen row of a `Sidebar`, so a theme can set it apart from its links.
- `Board` shows cards in columns, each a `Lane` of `BoardCard`s that can be dragged to another.
- `FilterBar` shows the filters of a list, and each `Filter` can be changed where it stands.
- `SearchMenu` is a menu with a search field, for one entry or `several`. It opens at any button.
- `ActionBar` floats over a list and says what can be done with the rows that are picked.
- `GroupHeader` names the rows of one state in a long list, with a mark, a count and a button.
- `Prop` tells one thing about a row or card in a small chip, with an icon or a ring for how far it is.
- `Choices::pills`, tabs with round ends, and `round` of `Button` and `IconButton`.
- `SideItem::within` lists the pages inside a page.
- `Strings` has `add_filter`, `clear`, `picked`, `pick_none` and `chosen`.

### Changed

- Breaking: the theme Linear, near-black or white with indigo, takes the place of Graphite. The id "graphite" still finds it.
- The heat map of the light themes shows a small rise in a softer green, as soft as the red of a small fall.

## [0.3.0] - 2026-12-26

### Added

- `Button::menu` and `menu_above` open entries from the whole button, `back_to` says what has the focus after that, `note` puts
  muted text after the label and `wide` fills the width. `Button::focus` is public.
- `Entry::within` opens more entries at its side, `about` puts a second line under the label and `disabled` turns one off.
- `menu::icon` is a menu behind an icon of your own.
- `RowMenu::in_place_of` shows something else, such as the time, until the row's menu button shows.
- `chart::heat_map` shows many things by size and change, with `chart::heat_legend`.
- `chart::bar` compares the rows of a list on one `chart::Scale`. `chart::split_bar` and `chart::split_legend` show how a whole is
  split.
- Tests find a button, a menu button and a step of `Breadcrumbs` by its id or name.

### Changed

- Breaking: `menu::fill` takes the window as `&mut Window` and the menu's context, as the closure of a gpui-kit menu gets them.

## [0.2.0] - 2026-12-26

### Added

- Icons of our own beside the codicons: `mark-empty`, `mark-dashed`, `mark-working`, `mark-half`, `mark-question`, `mark-done`,
  `mark-failed`, `mark-minus` and `mark-dot` for the state of one thing, `hexagon` to `hexagon-done` for how far a project is, and
  `panels`. `kit::hexagon` gives the hexagon for a percentage.
- The codicon `screen-full`.
- Sizes: `TEXT_PAGE_TITLE`, `LINE_SMALL` to `LINE_TITLE`, `H_LIST`, `H_BAR`, `H_ROW_TWO`, `ICON_ROW`, `W_LIST`, `W_READING`,
  `W_COLUMN` and `RADIUS_XLARGE`.
- `menu::choose` shows the entry that is on, in one of a few looks. An `Entry` takes a `mark` in a colour, a muted `note` at the
  right and `on`, and `run` does what it does. `menu::more_small` stands in a row of small buttons, and `menu::fill` puts entries in
  a menu of your own.
- An open menu shows its entries of now when they change.
- `StatusItem::menu`, `on_open` and `icon_only`, for an item that opens a menu.
- `Dialog::for_good`, where Enter cancels, `careful`, where Enter alone does not press the button, `files`, `note` and `off`. With an
  empty `act` there is only Cancel.
- `Rest` holds the buttons of a card for half a second after it took the place of another.
- `kit::versions` shows two versions of a text side by side with the words that differ, and `Strings::no_text` is what it says for an
  empty one.
- Parts of a page: `kit::page_bar`, `item_title`, `search_small`, `loading_lines`, `notice`, `hint_line`, `error_line` and `pick_mark`.
- `kit::Dragged`, what follows the pointer while a row is dragged.
- `Toasts::above` lifts the toasts over a bar at the bottom.
- Seven ready themes, the same as in the phone library: `themes::VIOLET` (the default), `ROSE`, `BLUE`, `TEAL`, `ORANGE`, `GRAPHITE`
  and the black and white `INK`. Each is a `NamedTheme` with an `id`, a `name` and every colour for light and dark. `themes::ALL` lists
  them, `themes::by_id` finds one and `apply` puts it on.
- The colours `background_quiet`, a filled surface that shows on the page, `background_lane` and `background_lane_card` for a board,
  and `scrim`.
- `contrast::check` also tests that a chosen row and a quiet surface show on what is under them.
- Systematic names for colours and sizes, the same as in the phone library: seven colours with six parts each, such as
  `text_success`, names for text, backgrounds and borders, and `SPACE_*`, `HEIGHT_*`, `RADIUS_*` and `ICON_*` by step.
- `Modal::focus` puts the focus in a field as the dialog opens.
- `Field::time`, a time of the day.
- `FilePicker` takes files from a drop or from the system's dialog.
- `Button::others` splits a button: its arrow opens other ways to do the same.
- `Timeline` with its `Moment`s, for a history or the steps of a job.
- `stat`, a number that a page is about.
- A comparison with Elastic UI and Material 3 in `docs/coverage.md`.
- A page for each component in `docs/components`, whose code, tables and pictures come from the source.
- `kit::TILE_INSET`, where the line between rows with a tile starts.
- `Theme::sync_menus` marks the picked row of a menu while the keys are in use.
- `keys::over_own` for two lists that show together, `keys::leave`, `again` and `go` for the row to come back to, and
  `keys::CONTROL` for a control that takes Enter and Space.
- `kit::stop_on` is `kit::stop` for a list with a chosen row, where Tab enters.
- `kit::at` and `kit::picked` mark the row a list's own cursor is on.
- `in_view::blocks_in_view`, `list_height` and `card_part` for long lists that are drawn in parts.
- `kit::menu_row`, the inside of a menu item.
- `Hooks::failure` decides what an error says and what goes behind Details.
- The colours `surf_card`, `segment_on`, `accent_2`, `knob`, `err_fill` and `on_err_fill`.
- 10 pages in `docs/foundations`: the design principles, colour, typography, layout, surfaces, motion, writing, the keyboard,
  accessibility and your own colours.
- 14 pages in `docs/patterns`, with examples of components that work together.
- Parts for the window of a desktop app: `Sidebar`, `DocTabs`, `CommandPalette`, `split`, `window_bar`, `toolbar` and `status_bar`.
- The arrow keys, Home and End move the line of a `split`, and Tab reaches the items of a `status_bar` that can be pressed.
- `menu::button` and `button_on` return a `RowMenu`. Its `of` gives the name of the row, so that a screen reader says "More for
  Oslo".
- `kit::setting`, a setting with its control at the right.
- `Selection`, which rows are picked with a click, Shift and ⌘ or Ctrl, or with the arrow keys, Home, End, Space and Shift. ⌘A
  or Ctrl A picks all and Escape none. `fit` drops the rows that are gone when the list gets shorter.
- `Selection::key_down` takes the event of `on_key_down`. A held Space picks a row once, where `press` picks and drops it in turn.
- `Selection::moved` keeps the same rows picked when the list is sorted or filtered, or rows come or go.
- `code_block`, code with a copy button that says when it copied.
- The sizes `SPACE_32`, `SPACE_40`, `SPACE_48` and `TEXT_HEADING`.
- `Entry::keys` shows the shortcut of a menu entry in the system's signs, and `Entry::group` names the part that starts there.
- `Series::stroke` sets how a line of a chart is drawn, with the new `chart::Stroke`.
- `IconButton::tip` shows a text in the tooltip in place of the label, such as why the button is disabled.
- `kit::tell` has a screen reader say a text when it changes, such as the number of results, once it stays the same for a moment.
- `Entry::apart` starts a new part of a menu, and `menu::filter_on` lights the filter button when you say so.
- A plain text `Field::suffix`, such as "kg", is in the name that a screen reader gets for the field.
- A screen reader says the help or the error of a `Field` after its label, the error with the word from the new `Strings::wrong`.
  While the user is at the field, a new error is only read out by itself. `Field::new` does not name its control.
- A screen reader gets the names of the keys that `kbd` and `Entry::keys` show, such as "Command Shift F".
- `StatusItem::tell` has a screen reader say the text of the item when it changes.
- `in_view::follow_focus` has a scroll area of your own scroll to the control that Tab reaches.
- `nav::Tree::label` names a tree for a screen reader.
- Tab stays in an open `CommandPalette`, and Escape closes it wherever the focus is in it. A screen reader gets the group of each
  command, the text for no result, and the number of results once the typing pauses.
- The keys choose a day or a period in the calendar of a `Field::date`. The arrow keys move by a day or a week and Page Up and
  Page Down by a month, past disabled days. Enter or Space chooses, and Escape gives the focus back to the field. A screen
  reader gets the day the keys are on and buttons for the months. Make the state after `init`.
- Tab stops at each handle of a `Field::slider` with two, and the arrow keys, Page Up, Page Down, Home and End move the one with
  the focus up to the other. A screen reader gets a name, a value and the ends for each. A press on a handle or on the label of
  a slider gives it the focus.
- Home and End go to the first and last row of a `keys::over`, `keys::over_own` or `Sidebar`, also of a `Table` or `LongList`
  that draws only the rows in view. With the focus outside the rows the page gets these keys.
- F8 moves the focus to the newest toast, also out of an open dialog, and back. Tab stays on the toasts while a dialog is open. An
  app that binds F8 itself keeps it.
- A screen reader finds the toasts as "Notifications (F8)", with the word from the new `Strings::toasts`. The newest toast shows
  F8 too when it comes after a key press. Both leave the key out once the app binds F8.
- Home and End go to the ends of a `nav::tree`, and typed letters go to the next row whose name starts with them.
- Home and End go to the ends of an open menu, and typed letters go to the next entry whose label starts with them.
- Home and End go to the ends of the open list of a `Field::select`, and typed letters go to the next entry that starts with
  them, if its value is a plain text. A letter opens a closed one. With a search field in the list, these keys belong to it.
- The list of a select or combobox says "No results" when nothing fits, from `Strings::no_result`. A screen reader is told so
  once the typing pauses, or the number of results of a combobox over a `SearchableVec`.
- `Accordion::part_id` gives a part an id, for a title that changes or that two parts have.
- `Hooks::word_order` sets the order of names in a table, for a language with letters such as Å or É.
- `tokens::even_digits` gives digits of one width, for numbers that stand under each other or change in place.

### Changed

- What lies behind a dialog and the command palette is darkened by the new `scrim`. It was washed out in the page's colour.
- `card` is a little lighter in dark, so it shows on the side bar too, and `card_hover` with it.
- The chosen row of `Palettes::accents` takes as much of the accent as it needs to show.
- The colours come from one file for both libraries, desktop and phone. In the light theme the terminal colours 0, 8 and 15
  are darker, so that all sixteen differ.
- Breaking: `kit::page` returns a `kit::Page`. You style it and add children as before, but a function that returns it as
  `Stateful<Div>` has to name the new type.
- Breaking: `nav::tree` returns a `nav::Tree`. You size and style it as before, but a function that returns it as gpui-kit's
  `Tree` has to name the new type. Tab stops at it once, and the row the keys are on shows the focus.
- Breaking: `popover` returns a `Popover` of this library. It has `anchor`, `open`, `on_open_change` and the style of the card as
  before, but none of the other methods of gpui-kit's builder. Tab stays in it while it is open. A screen reader calls it by
  the name of its button, or by its new `label`.
- A screen reader is told whether the popover or menu of a button is open, also for `menu::select` and the arrow of a split
  button.
- The calendar of a `Field::date` opens on the month of the chosen day, else on this month, and drops a period that was not
  finished when it closes.
- What is in a `Modal` gets Escape before the dialog: a list with picked rows picks none, and the next Escape closes the dialog.
- `kit::page`, `in_view::LongList` and `Modal` scroll to a control out of view when Tab or an arrow key moves the focus to it. A
  click scrolls nothing.
- A `Sidebar` scrolls to its chosen row when it is first drawn and when another row is chosen, and opens the group of that row if
  the user had closed it. It also scrolls to a row or heading that Tab reaches.
- Breaking: new colours, a violet over greys with a little of it, near black in dark. The main button, a switch, chosen rows and
  the line of a chosen tab are in the accent, and go with your own. In dark the sidebar and the bars are lighter than the page,
  and errors are a clear red. `fg` is softer than `fg_strong`. All pairs of text and background pass `contrast::check`.
- Breaking: `kit::heading` takes its second line as `Option<String>`.
- Breaking: `in_view::LongList::view` returns a `Stateful<Div>` around gpui's `List`. You size and style it as before, but a
  function that returns it as `List` has to name the new type, and gpui's own methods of `List` are gone. A screen reader is
  given its number of rows and the place of each `kit::row` in view.
- Breaking: `Strings` has `ahead`, `commands`, `copied`, `copy`, `day`, `done`, `find_command`, `key`, `lower`,
  `month_after`, `month_before`, `more_of`, `no_command`, `no_result`, `not_done`, `one_file`, `one_folder`, `only_files`,
  `only_folders`, `page`, `path_more`, `resize`, `results`, `sorted_up`, `sorted_down`, `toasts`, `unsaved`, `upper` and
  `wrong`. Fill the rest with `..Strings::default()`.
- Breaking: `kit::primary`, `action`, `button`, `icon_button`, `hover_button`, `toggle`, `more_row`, `show_all` and `more_link`
  are Tab stops with a ring, and Enter or Space presses them. A click on one moves the focus to it. The ones that end in
  `_off` stay out. The arrow keys reach the rows after any number of buttons.
- Breaking: the rows of a `keys::over` are one Tab stop, and so is a `Sidebar`. Tab enters at the row the user left, else at
  the chosen one, else at the first, goes on to the buttons inside that row and then leaves. The buttons of the other rows are
  reached from their own row, and no longer come before the list. Rows outside `keys::over` stay stops of their own.
- Breaking: `kit::stop` and `stop_on` return a `kit::Stop`. You style it, add children and `on_click` as before, but a function
  that returns it as `Stateful<Div>` has to name the new type, and one that returns a `table::Row` with it is a
  `Row<kit::Stop>`.
- Rows of two lists, tables or windows can have the same ids: the keys and Tab reach each of them. `keys::go` means the row in
  the list with the given scroll, and `keys::leave` and `again` keep a row for each window. A page without an id gets the
  `context` of its `keys::over` as its id.
- Buttons, chips, page numbers and rows that open something show that they are pressed while the mouse button is down, and a
  press on a button in a row leaves the row as it is.
- Breaking: a disabled `Button` with a `tip` is a Tab stop and shows the tooltip on the focus from the keyboard, so that the keys
  reach the reason. The arrow keys of a `toolbar` stop at it too. It still cannot be pressed, and one without a `tip` stays out.
- The lines of a chart with two or more differ in their strokes as well as their colours, and its legend shows a piece of each
  line.
- A chart draws the line of weekly, monthly or yearly values, which were dots with pale dashes between them. A hole is now
  longer than a week and than one and a half times the usual distance between the points of the line.
- The arrow keys stay in the list of their own `keys::over`, and move on from a button inside a row.
- The rows of a `Sidebar` are larger and darker. A closed group looks like a row, the name of an open one is small and muted, and
  the arrow of a group that folds shows under the pointer and on the focus from the keyboard. The line over the foot is gone.
- jiff 1, the version gpui-kit has.
- The focused row has a line at its left, and stands out more in dark.
- Fields have a stronger outline, and the search field shows when it has the keys.
- Tab reaches each part of a `kit::segmented` control.
- Tab reaches the headings that sort a table, `kit::chip` and the two buttons of `kit::changed`, and Enter or Space presses them.
  A screen reader says which heading sorts, and in which direction.
- A `Button` keeps its place in the Tab order while it loads, and a screen reader is told its `tip`.
- The tooltip of a `Button`, an `IconButton`, the rows of a narrow `Sidebar`, `menu::more`, `menu::filter`, the menu button of a
  row and any part with `kit::Tip` shows on the focus from the keyboard too. Escape, a press or leaving hides it.
- A name that is cut shows in full in a tooltip in the rows and headings of a `Sidebar`, `DocTabs` and `nav::tree`, under the
  pointer and on the focus from the keyboard. Under the pointer it does so too in the muted line of `kit::lines`, `kit::meta`,
  `kit::end`, `kit::section`, `kit::changed` and the names of `facts`.
- `Toasts` drops an error or a toast that `stays` only for another that stays, and a toast waits while the focus is on its buttons.
- A toast with an action stands for ten seconds, so that the keys can reach it.
- Tab reaches `Field::code`. A screen reader is told the names of `Field::code` and `Field::combobox`.
- A `toolbar` is one Tab stop, and the arrow keys, Home and End move between its tools.
- The menu button of a row shows while the focus is on it.
- Tab reaches Retry and Details of `kit::failed`.
- Delete closes the tab of `DocTabs` that shows, while the focus is on the tabs.
- `Choices::tabs` and `DocTabs` keep the chosen tab in view when their width or their tabs change, with a piece of the next tab
  beside it, and stay where the user scrolled them otherwise. A shade shows at the side where more tabs are. A plain wheel moves
  `DocTabs` too, and over `Choices::tabs` it scrolls the page.
- A sideways swipe over `Choices::tabs`, `DocTabs`, `Field::text`, `Field::number` or `kit::search` moves what does not fit, and
  goes back or forward only from its end. Put what feeds `Swipe` before the page, as the example now does: a swipe over a
  `code_block` went nowhere from its end otherwise.
- A screen reader finds `kit::title_bar` and `kit::heading` as headings of level 1, and `kit::section` as one of level 2.
- A screen reader finds the text of rows, cards, settings, facts, numbers, marks and bars, which GPUI leaves out as plain strings.
  It finds `kit::loading` as "Loading".
- A screen reader finds the rows, headings and cells of a `Table`, and calls it by its new `label`.
- A screen reader finds a chart by the names of its series, with their first and last values, and says the day the arrow keys
  point at. It gets the number of marks too, and the marks of that day.
- A screen reader finds the text of a `Timeline`, and which step runs or has not started.
- A screen reader finds a `kit::list` and a `Timeline` as lists, with their number of rows. If you gave the
  card of a `kit::list` the role of a list yourself, take that off.
- A screen reader is told whether a `kit::check` is done, with the row around it. A row with an `aria_toggled` tells it itself.
- A screen reader calls a `kit::row` without an `aria_label` by the plain title of its `kit::lines`.
- A screen reader finds a `kit::segmented` as a group, with the place of each part.
- A screen reader says `kit::failed` and `kit::changed` when they appear.
- A screen reader says a `Banner` and the error of a `Field` or `FilePicker` when they appear, and finds the help of a `Field`.
- A screen reader says a `kit::note` when it appears, and Tab reaches its buttons.
- A screen reader calls a number of `Pagination` "Page 2", from `Strings::page`.
- A screen reader is told the counts of tabs and of the rows of a `Sidebar`, and which `DocTab` has changes that are not saved.
- A screen reader is told which of the `Choices` are disabled, and the help of a radio button. It follows the arrow keys from one
  choice or `DocTab` to the next, while the focus stays on the group.
- `kit::search` has a cross that clears it once it has text.
- The search field in the list of a select or combobox takes its text from `Strings::search`.
- The error of a `FilePicker` has the mark that other fields have.
- A `FilePicker` says when it left out a part of a drop: a folder among files, files among folders, or all but the first when it
  takes one. A screen reader is told that and the help. A press while the system's dialog is open does not ask for another one.
- `kit::section` starts where its card does, and its label is as dark as a title.
- In light the page is white, and only the sidebar, the bars and panels are grey.
- The parts of a `kit::column` stand 32px apart.
- The line between two chosen rows of a `kit::list` is stronger, so that it shows.
- A row under the pointer stands out more in dark, and so does an icon button on it.
- `menu::select` has a tick at the choice called `chosen`, and its open button is violet as the other menu buttons are.
- A filled button, a chosen `kit::chip` and a `kit::toggle` that is on show the focus with a line in the colour of their text or
  knob, just inside the edge. The ring on the edge hardly showed on the accent.
- The gallery shows the advice of each page, the code of each sample and a list of what is on the page.
- The window of the gallery is at least 620 by 480, and every page fits in it.
- The digits line up in the columns of a `Table` at the right, `kit::end`, the times of a `Timeline` and the values of a chart.
  Those of a slider, a `Badge`, `Pagination` and the head and legend of a chart keep their width as they change.
- The track of a `Field::slider` keeps its width at every value, so the handle no longer moves under the pointer.
- A `popover`, a `hover_card`, a `Modal` and the toasts are never higher than the window. What does not fit scrolls with the
  wheel, with Tab and, for a plain text, with the arrow keys. The buttons of a `Modal` and of a toast stay in reach. A title and
  text that take over a fifth of the window's height scroll with the content of a `Modal`.
- A `Modal` and a `kit::dialog` show a line over their buttons while there is more to scroll.
- A `kit::list` or `kit::card` in a `Modal` keeps its full height and scrolls with the dialog. It was cut off before.
- `Sort::words` compares digits in a name by their value, so "Day 2" comes before "Day 10". It was the other way round. Names that
  differ only in capitals now have a fixed order, where they were equal.

### Fixed

- `kit::primary` and `kit::action` without an icon, with "" as its name, have no gap before the label.
- A chart cuts a line at the ends of `within`, with an arrow where it goes past one. It was drawn over what stands around the
  chart. A `baseline` past an end is not drawn.
- `Chart::within` works on a `log` chart when both ends are above 0. With an end at or under 0 the scale is even.
- The legend of a chart cuts a long name, with a tooltip, and keeps its value in view.
- An `Accordion` keeps the open part and the focus with their title when parts come, go or move. They went to the part that took
  the place. A part that comes back is as the user left it.
- `Accordion::one_at_a_time` shows one open part when two say that they start open, or when one that starts open comes later.
- A long heading of a `Table` stays in its column. It ends in an ellipsis and shows in full in a tooltip, under the pointer and
  on the focus from the keyboard. Tab also stops at a cut heading that does not sort. The arrow of the sorted column stays.
- A value that is wider than its column of a `Table` widens the column. It lay over the column before it.
- A `kit::dialog` is never larger than the window. A long text scrolls, also with the arrow keys, Page Up, Page Down, Home and
  End, and the buttons stay. They lay outside a small window.
- Two `kit::failed` with the same line open their Details apart. With a screen reader they panicked in a debug build, and so did
  two `kit::note`, two `Field::new` with the same label and an error, and two groups of a `Sidebar` that folds with the same name.
- A toast shows over an open `Modal`, `kit::dialog`, `CommandPalette`, `popover` or menu. It lay dimmed under the dialog, and a
  press on it closed the dialog. All but a menu now stay open, and the focus goes back into them.
- `chart::head_of` shows a change of "0.0%" muted, where it had the colour of a gain or a loss.
- The lines of a `FilePicker` wrap in a narrow box. They ran over its edges.
- A long heading of a group in a `Sidebar` ends in an ellipsis.
- A `kit::row` with a tooltip of its own shows it over a title that is not cut too.
- The boxes of `Field::code` are red with an error, and faded as the other fields when disabled.
- A disabled text field was faded twice and could hardly be read, and a disabled slider was not faded.
- The letters of an avatar stood on nothing in a dark popover.
- Two `Spinner`s, dots of `Badge` or avatars of one name in the same parent panicked in a debug build while a screen reader ran.
- A `LongList` at its start stays there when its rows load.
- Tab and Shift Tab close an open menu and go on from its button. The menu stayed open over the page.
- The focus goes back to where it was when a toast or a `Banner` that has it goes.
- A new toast waits while the pointer or the focus is on one, and is read out at once. It moved the others up, so a click on Undo
  could run the Undo of the new one, and a third one could take the focused toast away.
- The time of a toast stops while the pointer or the focus is on it and while the user is in another window, and goes on after
  that for at least two seconds. It ran on, so Undo was gone when the user came back or the hand slipped off.
- A `Button`, an `IconButton` or a number of `Pagination` that is disabled while it has the focus keeps it until Tab goes on from
  there. After Next page reached the last page, no key moved the focus.
- So do a `Link`, a `Checkbox`, a `Switch`, a `FilePicker`, a part of an `Accordion`, and `Field::select`, `combobox` and `code`.
  Tab went to the top of the window after an app disabled one while it saved. `kit::primary_off` and `icon_button_off` keep the
  focus too with the id of the button they stand in for.
- A control that is disabled while it has the focus shows its ring to the keys.
- The list of a `Field::select`, `combobox` or `date` that is disabled while it is open closes. It could still be used.
- Tab passes a disabled `Field::text`, `area` or `number`.
- Disabled `Choices::segments` and `tabs` show no hover, and a screen reader is told that the cross of a `Tag` is disabled.
- A held Enter no longer answers the `kit::dialog` that it opened. Enter, Space and Escape act once for each press in dialogs,
  `CommandPalette`, `popover`, menus, selects, comboboxes and date fields, and on buttons and rows. A held Escape closes one
  layer, and a held Delete one tab of `DocTabs`. The arrow keys go on repeating.
- A double click on a button that opens a `Modal`, `kit::dialog`, `CommandPalette`, `popover` or menu leaves it open and presses
  nothing in it. The second press closed it again, or answered a question whose button lay under the pointer. A double click
  beside two dialogs closes only the upper one.
- A `kit::dialog` or `Modal` opened from a `popover` that closes keeps the focus, so Escape closes it and Tab stays in it.
- When a `Modal`, `kit::dialog`, `CommandPalette` or `popover` closes and the part that opened it is gone, the focus goes to what
  had it before that part.
- When a `Tag` goes, the focus goes from its cross to the next tag, or to the one before when it was the last.
- The pane of a `split` keeps its size when the window changes, also after a drag or a key.
- The first column of a `Table` keeps at least 96px. A table too narrow for its columns scrolls sideways, also to the heading that
  Tab reaches.
- In a narrow place the buttons of a `Banner`, a toast, a `kit::note` and a `kit::failed` go below the text when they would leave
  it less than 160px, and the cross stays at the upper right. The text had a letter or so on each line.
- In a narrow place the text of a toast, a `kit::note`, a `kit::empty`, a `Checkbox` and a `Switch` wraps and no longer stands out
  at the side, and `kit::title_bar` and `kit::setting` shrink with it.
- In a narrow `kit::row` the title of `kit::lines` keeps 96px, or all of a shorter title. A `Tag`, `kit::pill`, `kit::meta` or
  `kit::end` beside it is cut, with its text in a tooltip.
- A `toolbar` puts tools without room on another line. They were out of view.
- In a narrow place the buttons of `kit::changed` go under each other, and the time of a `Moment` goes below its title.
- A `kit::chip` longer than its row is cut and shows its name in a tooltip, under the pointer and on the focus from the keyboard.
- In a narrow place the actions of `kit::heading` and `kit::section` go below the title when they would squeeze it.
- `Breadcrumbs` without room for all steps put the ones in the middle in a menu, named by the new `Strings::path_more`. This page
  and the one above it stay. They ran out of view.
- A `status_bar` without room cuts its longest item first and shows its text in a tooltip, under the pointer and on the focus from
  the keyboard. The items at the right were pushed out of the window.
- The parts of a segmented control that is wider than its place go on another line, also in a `kit::setting`.
- A long title of `kit::empty_state` is centred, and a long text keeps its distance to the frame.
- `Pagination` without room for all its numbers shows fewer, down to the page that shows. The button for the next page was out of
  view. With 100 pages or more both buttons now also stay in place as the page changes.
- The focus stays on the number of `Pagination` that was pressed. It could land on the one beside it, so a second Enter opened
  another page. When the number goes, the focus goes to the page that shows.
- The focus stays on a step of `Breadcrumbs` that is opened, also from the menu, and Tab goes on from there. It goes to the menu
  with a step that has no room, and back. It was lost, and Tab started at the top of the window.
- The focus on a heading of a `Table` follows its column when others come or go. When the column itself goes, the nearest heading
  gets it. It was lost, or went to the heading that took the place.
- When a row of a `keys::over` or `Sidebar` goes with the focus on it or on a part in it, the row that took its place gets the
  focus, or the last one. Enter and the arrow keys did nothing. `keys::go` still wins. In a `Table` or `LongList` the focus stays
  if the row may only have scrolled out of view.
- The arrow keys and Enter go on past the 4,000th row of a long list, and a row keeps the focus however many others come and go.
  Every 4,000 rows the focus was lost, with the row that `keys::again` or a dialog gives it back to.
- The title of a `window_bar` ends in an ellipsis where it is too long and shows in full in a tooltip. It pushed the buttons out of
  view.
- An open menu stays 8px inside a narrow window. A long label or group name is cut, the shortcut stays in view, and a cut label
  shows in a tooltip under the pointer.
- `CommandPalette` stays inside a low window: its list gets shorter and scrolls, so the marked command is always in view.
- A long name of the button in `kit::dialog` takes more lines in a narrow window. Its first words were out of view.
- A long text in `kit::more_link` ends in an ellipsis and keeps its arrow.
- A long text in `kit::button`, `kit::primary`, `kit::more_row`, `menu::select`, `menu::count` or a segment ends in an ellipsis
  where it ran out of a narrow pane. Icons and arrows stay. The name in `menu::select` then shows in a tooltip, under the
  pointer and on the focus from the keyboard.
- `avatars` shows as many as fit in a narrow place and counts the rest.
- The value of `Field::text` and `Field::number` keeps at least 96px. A long plain text in `prefix` or `suffix` is cut and shows in
  full in a tooltip. It left no room for the value and ran out of the field.
- The number of a `stat` stays on one line, in smaller letters where it has no room. It broke in the middle and read as a smaller
  number.

## [0.1.0] - 2026-12-23

### Added

- Colours for light and dark, sizes and the font Inter, with `Theme`, `Palettes` and `tokens`. `contrast::check` tells which
  of your own colours are hard to read.
- Buttons, links, checkboxes, switches, choices and form fields.
- `kit`: columns, cards, rows, states and other parts of a page.
- Dialogs, side panels, popovers, hover cards, menus, banners and toasts.
- Breadcrumbs, page numbers, accordions, trees, tables, long lists and the arrow keys over rows.
- A line chart over dates, and the small line of a table row.
- Codicons, and coloured icons for files and folders.
- The features `charts`, `fonts` and `file-icons`, on by default.
- A gallery with every component: `cargo run --example gallery`.

[Unreleased]: https://github.com/anshuman13/tilework/commits/main/gpui
