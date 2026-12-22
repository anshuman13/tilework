# Coverage

Every component of gpui-kit 1.1 (with gpui-component 1.1) and of shadcn/ui, read from their sources and component list in
December 2026.

- **have**: it was here, or gpui-kit's part is used directly and takes our colours through `Theme::sync_components`.
- **added**: built or wrapped for this list.
- **left out**: with the reason.

In the "From" column, K is gpui-kit and S is shadcn/ui.

## Controls

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Button | K S | added | `Button`; the page's action is also `kit::primary`, in rows `kit::button` |
| Icon button | K | added | `IconButton`; in rows `kit::icon_button` and `kit::hover_button` |
| Button group | K S | left out, because buttons stand 8px apart in a flex row, and a joined choice is `Choices::segments` | |
| Dropdown button | K | have | `menu::select`, `menu::more` |
| Toggle | K S | added | `IconButton::on`; with text `kit::chip` |
| Toggle group | K S | added | `Choices::segments`; several at once: `kit::chip` in a row |
| Link | K | added | `Link`; to more rows `kit::more_link` |
| Checkbox | K S | added | `Checkbox`; round, for a task `kit::check` |
| Radio group | K S | added | `Choices::radio` |
| Switch | K S | added | `Switch`; without its text `kit::toggle` |
| Slider | K S | added | `Field::slider` |
| Rating | K | left out, because no app here rates anything; gpui-kit's `rating` works | |
| Clipboard button | K | left out, because `IconButton` with `cx.write_to_clipboard` is two lines | |
| Toolbar | K | left out, because it is a flex row of `IconButton`s | |

## Fields

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Field, form | K S | added | `Field`: label, help, error and required mark around any control |
| Label | K S | added | the label of `Field`; for a group `kit::section` |
| Text field (input) | K S | added | `Field::text`; bare `kit::field` |
| Input group | K S | added | `Field::text` with `prefix` and `suffix` |
| Text area | K S | added | `Field::area` |
| Number field | K | added | `Field::number` |
| Search field | K | have | `kit::search` |
| One-time code | K S | added | `Field::code` |
| Select, native select | K S | added | `Field::select`; as a menu `menu::select` |
| Combobox | K S | added | `Field::combobox`, for one or several |
| Date picker | K S | added | `Field::date`, for a day or a period |
| Calendar | K S | have | gpui-kit's `component::calendar`; in a field `Field::date` |
| Time field | K | have | gpui-kit's `component::time_field`; with a date `Field::date` |
| Colour picker | K | left out, because colours come from the theme; gpui-kit's `color_picker` works | |
| Code editor | K | left out, because it is an app part, not a control; gpui-kit's `Editor` takes the `syn_*` colours | |

## Navigation

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Tabs | K S | added | `Choices::tabs` |
| Segmented control | K | added | `Choices::segments`; its parts are `kit::segmented` and `kit::seg_item` |
| Breadcrumb | K S | added | `Breadcrumbs` |
| Pagination | K S | added | `Pagination` |
| Load more | | added | `nav::load_more`; in a card `kit::more_row` and `kit::show_all` |
| Accordion | K S | added | `Accordion` |
| Collapsible | K S | added | `Accordion` with one part |
| Tree | K | added | `nav::tree` |
| Sidebar | K S | left out, because its content is the app's; build it from `kit::row`, `nav::tree` and `keys::over` | |
| Navigation menu, menubar | K S | left out, because the system's menu bar does this (`cx.set_menus`); elsewhere gpui-kit's `AppMenuBar` | |
| Stepper | K | left out, because a dense app asks on one page; `Progress` shows how far it is | |
| Settings pages | K | left out, because they are app pages; `kit::group`, `kit::row` and `Switch` make one | |

## Over the page

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Dialog | K S | added | `Modal` |
| Confirm, alert dialog | K S | have | `kit::dialog` |
| Sheet, side panel | K S | added | `Modal::side` |
| Drawer | S | left out, because it is for touch; on a desktop it is `Modal::side` | |
| Popover | K S | added | `popover` |
| Hover card | K S | added | `hover_card` |
| Tooltip | K S | have | `kit::Tip` |
| Menu, dropdown menu | K S | have | `menu` |
| Context menu | K S | have | `menu::on_right_click` |
| Native menu | K | left out, because it is the system's; gpui-kit's `native_menu` works | |
| Command palette | K S | left out, because its commands and search are the app's; gpui-kit's `command` takes our colours | |
| Toast, notification, sonner | K S | added | `Toasts`; one line of a page `kit::note` |
| Banner, alert | K S | added | `Banner` |

## Marks and content

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Badge | K S | added | `Badge`: a count or a dot |
| Tag | K | added | `Tag`; without a remove button `kit::pill` |
| Avatar, avatar group | K S | added | `Avatar`, `avatars` |
| Icon | K | have | `kit::icon`, `kit::tile`, `file_icon` |
| Keyboard hint | K S | added | `kbd` |
| Divider, separator | K S | added | `Divider` |
| Progress bar | K S | added | `Progress` |
| Progress circle | K | left out, because `Progress` and `Spinner` cover it | |
| Spinner | K S | added | `Spinner` |
| Skeleton, shimmer | K S | added | `Skeleton`; for a list `kit::loading` |
| Empty state | K S | have | `kit::empty`, `kit::empty_state` |
| Error state | | have | `kit::failed` |
| Description list | K | added | `facts` |
| Card, group box | K S | have | `kit::card` |
| List, list row, item | K S | have | `kit::list`, `kit::row`, `in_view::LongList` |
| Section | | have | `kit::section`, `kit::group` |
| Table, data table | K S | have | `table` |
| Charts, plot | K S | have | `chart` |
| Typography | S | have | `tokens::TEXT_*`, `kit::title_bar`, `kit::heading`, `kit::lines` |
| Markdown text, code block | K S | have | gpui-kit's `text`, with the `syn_*` colours |
| Diff | K | left out, because it is a part of an editor; gpui-kit's `diff` works | |
| Carousel | K S | left out, because a dense desktop page shows its rows at once | |

## Layout and system

| Component | From | Status | Here |
| --- | --- | --- | --- |
| Aspect ratio | S | left out, because gpui has `aspect_ratio` on every element | |
| Grid layout | K | left out, because gpui has grids on every element | |
| Resizable panels | K S | have | gpui-kit's `component::resizable`, whose handle takes our border and focus colours |
| Scroll area | K S | have | `kit::page`, `kit::sideways`; the bar is gpui-kit's `scroll` |
| Virtual list | K | have | `in_view::LongList` |
| Direction | S | left out, because gpui-kit's `LayoutDirection` sets it for its own parts, and ours are left to right only | |
| Status bar, title bar, window border | K | left out, because the window frame is the app's | |
| Dock | K | left out, because it is an app's workspace, not a component | |
| Live region | K | have | gpui-kit's `component::live_region`; `Toasts` and `Banner` are read out by their role |
| History, inspector | K | left out, because they are tools without a look | |
| Attachment, bubble, marker, message, message scroller, questionnaire, trace, speech | K S | left out, because this library holds no chat parts | |
