# Coverage

Every component of gpui-kit 1.1 (with gpui-component 1.1), shadcn/ui, Elastic UI and Material 3, read in December 2026. The
lists of gpui-kit and shadcn/ui come from their sources. That of Elastic UI is the component list of its documentation. The
Material 3 site could not be read by a script, so its list comes from the Compose component pages and the documentation of
Material Components for Android.

- **have**: it was here, or gpui-kit's part is used directly and takes our colours through `Theme::sync_components`.
- **added**: built or wrapped for this list.
- **left out**: with the reason.

In the "From" column, K is gpui-kit, S is shadcn/ui, E is Elastic UI and M is Material 3.

## What a desktop needs

Elastic UI documents 108 components in nine groups. Many are parts for web pages or phones, or helpers for things that every gpui
element does by itself. A desktop app also needs parts that a web library has little of, so these were added:

- the frame of a window: `window_bar`, `toolbar`, `status_bar` and `split`
- going between pages and documents: `Sidebar`, `DocTabs` and `CommandPalette`
- work with many rows: `Selection`, with the click and the keys of the system's own lists
- settings that are saved at once: `kit::setting`

Three things in the look come from there: the page is white and only the areas around it are tinted, a heading is the darkest text
of its part, and the spaces go on from 24 to 32, 40 and 48 for the parts of a page. Text and controls stay smaller than on a web
page, because people work in a window all day and want to see much at once.

`docs/patterns` shows components that work together, such as in a form, with an example and three rules on each page.

## Controls

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Button | K S E M | added | `Button`; the page's action is also `kit::primary`, in rows `kit::button` |
| Icon button | K E M | added | `IconButton`; in rows `kit::icon_button` and `kit::hover_button` |
| Button group | K S E M | left out, because buttons stand 8px apart in a flex row, and a joined choice is `Choices::segments` | |
| Dropdown button | K | have | `menu::select`, `menu::more` |
| Split button | E M | added | `Button` with `others` |
| Toggle | K S E M | added | `IconButton::on`; with text `kit::chip` |
| Toggle group | K S E M | added | `Choices::segments`; several at once: `kit::chip` in a row |
| Link | K E | added | `Link`; to more rows `kit::more_link` |
| Checkbox | K S E M | added | `Checkbox`; round, for a task `kit::check` |
| Radio group | K S E M | added | `Choices::radio` |
| Switch | K S E M | added | `Switch`; without its text `kit::toggle` |
| Slider | K S E M | added | `Field::slider` |
| Rating | K | left out, because no app here rates anything; gpui-kit's `rating` works | |
| Clipboard button | K E | left out, because `IconButton` with `cx.write_to_clipboard` is two lines | |
| Toolbar | K M | added | `toolbar` |
| Floating action button, its menu | M | left out, because it is for a thumb; on a desktop the action is `kit::primary` in the title bar | |
| Filter group, filter chip | E M | have | `kit::chip` in a row; as a menu `menu::filter`; each to be changed in place `FilterBar` |
| Bulk actions | | added | `ActionBar` |
| Key pad menu | E | left out, because it starts apps from large tiles; `kit::row` in a card takes less room | |

## Fields

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Field, form | K S E | added | `Field`: label, help, error and required mark around any control |
| Label | K S E | added | the label of `Field`; for a group `kit::section` |
| Text field (input) | K S E M | added | `Field::text`; bare `kit::field` |
| Input group | K S E M | added | `Field::text` with `prefix` and `suffix` |
| Text area | K S E M | added | `Field::area` |
| Number field | K E | added | `Field::number` |
| Search field | K E M | have | `kit::search` |
| One-time code | K S | added | `Field::code` |
| Select, native select | K S E M | added | `Field::select`; as a menu `menu::select` |
| Combobox | K S E | added | `Field::combobox`, for one or several |
| Date picker | K S E M | added | `Field::date`, for a day or a period |
| Calendar | K S E M | have | gpui-kit's `component::calendar`; in a field `Field::date` |
| Time field, time picker | K E M | added | `Field::time` |
| Colour picker | K E | left out, because colours come from the theme; gpui-kit's `color_picker` works | |
| File picker | E | added | `FilePicker` |
| Password field | E | have | `Field::text` with a `masked` state |
| Selectable list | E | have | `Field::combobox`; on a page `kit::row` with `Checkbox` or `Selection` |
| Date range with "last 7 days" | E | have | `Field::date` with a range, beside `menu::select` for the usual periods |
| Query bar | E | left out, because the language of a search is the app's; `kit::search` holds the text | |
| Inline edit | E | left out, because a field that looks like text is hard to find; use `Field::text` or a dialog | |
| Code editor | K E | left out, because it is a part of an app; gpui-kit's `Editor` takes the `syn_*` colours | |

## Navigation

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Tabs | K S E M | added | `Choices::tabs` |
| Segmented control | K E M | added | `Choices::segments`; its parts are `kit::segmented` and `kit::seg_item` |
| Breadcrumb | K S E | added | `Breadcrumbs` |
| Pagination | K S E | added | `Pagination` |
| Load more | | added | `nav::load_more`; in a card `kit::more_row` and `kit::show_all` |
| Tabs of open documents | | added | `DocTabs` |
| Accordion | K S E | added | `Accordion` |
| Collapsible | K S E | added | `Accordion` with one part |
| Tree | K E | added | `nav::tree` |
| Sidebar | K S E M | added | `Sidebar` with `SideItem`s, in groups that fold; narrow with only icons |
| Navigation menu, menubar | K S E | left out, because the system's menu bar does this (`cx.set_menus`); elsewhere gpui-kit's `AppMenuBar` | |
| Header, top app bar | E M | have | `kit::title_bar`, `kit::heading` |
| Navigation bar, navigation rail | M | have | a narrow `Sidebar` |
| Facet | E | have | `kit::row` with a `Badge` |
| Skip link | E | left out, because it jumps over a web page's menu; Tab starts in an app's own page | |
| Stepper, steps | K E | added | the steps of a job are a `Timeline`; a form is on one page |
| Settings pages | K | added | `kit::setting` in a `kit::list` under a `kit::section` |

## Over the page

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Dialog | K S E M | added | `Modal` |
| Confirm, alert dialog | K S E M | have | `kit::dialog` |
| Sheet, side panel | K S E M | added | `Modal::side` |
| Drawer | S M | left out, because it is for touch; on a desktop it is `Modal::side` | |
| Popover | K S E | added | `popover` |
| Hover card | K S | added | `hover_card` |
| Tooltip | K S E M | have | `kit::Tip` |
| Menu, dropdown menu | K S E M | have | `menu` |
| Context menu | K S E | have | `menu::on_right_click` |
| Native menu | K | left out, because it is the system's; gpui-kit's `native_menu` works | |
| Menu with a search field | | added | `SearchMenu` |
| Command palette | K S E | added | `CommandPalette` |
| Toast, notification, sonner | K S E M | added | `Toasts`; one line of a page `kit::note` |
| Banner, alert | K S E | added | `Banner` |
| Bottom bar | E M | have | `kit::note`, for changes that are not saved |
| Tour, beacon | E | left out, because they lie over the work; `kit::empty_state` tells a new user what to do | |

## Content

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Badge | K S E M | added | `Badge`: a count or a dot |
| Tag | K E M | added | `Tag`; without a remove button `kit::pill`; what is known of a row `Prop` |
| Avatar, avatar group | K S E | added | `Avatar`, `avatars` |
| Icon | K E M | have | `kit::icon`, `kit::tile`, `file_icon` |
| Keyboard hint | K S | added | `kbd` |
| Divider, separator | K S E M | added | `Divider` |
| Progress bar | K S E M | added | `Progress` |
| Progress circle | K E M | added | small, in a `Prop` |
| Spinner | K S E M | added | `Spinner` |
| Skeleton, shimmer | K S E | added | `Skeleton`; for a list `kit::loading` |
| Empty state | K S E | have | `kit::empty`, `kit::empty_state` |
| Error state | | have | `kit::failed` |
| Description list | K E | added | `facts` |
| Stat | E | added | `stat` |
| Timeline | E | added | `Timeline` |
| Health | E | have | `Tag` with a tone, or `Badge::dot` before a text |
| Comment list | E | left out, because this library holds no chat parts; a history is a `Timeline` | |
| Image | E | left out, because gpui's `img` does it | |
| Illustration | E | left out, because pictures give an app its own face; `kit::empty_state` takes an icon | |
| Card, group box | K S E M | have | `kit::card` |
| List, list row, item | K S E M | have | `kit::list`, `kit::row`, `in_view::LongList` |
| Page layout, page template | | added | `PageLayout` for a list, a board, one thing and settings |
| Section | | have | `kit::section`, `kit::group`; in a long list `GroupHeader` |
| Board | | added | `Board` with `Lane`s |
| Table, data table | K S E | have | `table` |
| Data grid | E | left out, because it is a spreadsheet; `table` sorts, and `in_view` draws long ones | |
| Charts, plot | K S E | have | `chart`: lines, bars, a split bar and a heat map |
| Typography | S E M | have | `tokens::TEXT_*`, `kit::title_bar`, `kit::heading`, `kit::lines` |
| Markdown text, code block | K S E | added | `code_block`; other text with gpui-kit's `text`, in the `syn_*` colours |
| Markdown editor | E | left out, because it is a part of an app; `Field::area` holds the text | |
| Diff | K | left out, because it is a part of an editor; gpui-kit's `diff` works | |
| Carousel | K S M | left out, because a dense desktop page shows its rows at once | |

## Layout and system

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Aspect ratio | S E | left out, because gpui has `aspect_ratio` on every element | |
| Grid layout | K E | left out, because gpui has grids on every element | |
| Flex, spacer, panel | E | left out, because every gpui element does it with `tokens::SPACE_*`; a framed panel is `kit::card` | |
| Page template, scaffold | E M | have | `kit::root`, `kit::page`, `kit::column` |
| Drag and drop | E | left out, because gpui has `on_drag` and `on_drop` on every element | |
| Resizable panels | K S E | added | `split`; more than two with gpui-kit's `component::resizable` |
| Scroll area | K S E | have | `kit::page`, `kit::sideways`; the bar is gpui-kit's `scroll` |
| Virtual list | K | have | `in_view::LongList` |
| Direction | S | left out, because gpui-kit's `LayoutDirection` sets it for its own parts, and ours are left to right only | |
| Title bar of a window | K | added | `window_bar` |
| Status bar | K | added | `status_bar` with `status_item`s |
| Window border | K | left out, because gpui-kit's `open_window` draws it where the system does not | |
| Dock | K | left out, because it is the workspace of an app | |
| Live region | K | have | gpui-kit's `component::live_region`; `Toasts`, `Banner` and the errors of fields use it |
| History, inspector | K | left out, because they are tools without a look | |
| Attachment, bubble, marker, message, message scroller, questionnaire, trace, speech | K S | left out, because this library holds no chat parts | |
