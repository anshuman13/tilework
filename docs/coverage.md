# Coverage

Every component of Material 3 for Compose (its component pages on developer.android.com and the functions of version 1.4.0) and of shadcn/ui (its component list), both read in December 2026.

- **have**: it was here.
- **added**: built for this list.
- **left out**: with the reason.

In the "From" column, M is Material 3 and S is shadcn/ui.

## Controls

| Component | From | Status | Here |
|---|---|---|---|
| Button | M S | have | `Button`; while its action runs, turn it off and change its text |
| Icon button, icon toggle button | M | have | `IconBtn`, with `on` for the chosen state |
| Button group | M S | left out, because buttons stand in a `Row`, and a joined choice is `SegmentedControl` | |
| Split button | M | left out, because a `Button` beside a `MoreButton` does this with two clear targets | |
| Floating action button | M | have | `Fab` |
| Extended floating action button | M | added | `ExtendedFab` |
| Floating action button menu | M | left out, because `Fab` can open a `Menu` or a `Sheet` | |
| Link | | have | `Link` |
| Toggle | S | have | `IconBtn` with `on`, `Chip` with `on` |
| Toggle group, segmented button | M S | added | `SegmentedControl`; for several at once, chips in a `ChipRow` |
| Chips: assist, filter, input, suggestion | M | have | `Chip`, `ChipRow` |
| Checkbox | M S | have | `Checkbox` |
| Checkbox with three states | M | added | `TriStateCheckbox` |
| Radio button, radio group | M S | added | `RadioGroup`; in a list `ChoiceRow` |
| Switch | M S | have | `Switch`; for a row `Toggle` |
| Slider | M S | added | `Slider` |
| Range slider | M | added | `RangeSlider` |
| Vertical slider | M | left out, because it fights with the scrolling of a phone page | |

## Fields

| Component | From | Status | Here |
|---|---|---|---|
| Field | S | have | `label`, `hint` and `error` of every field |
| Label | M S | have | `FieldLabel` |
| Text field, input | M S | have | `TextField` |
| Outlined text field | M | left out, because one look for all fields is calmer | |
| Password field | M | have | `TextField` with `KeyboardType.Password` |
| Input group | S | have | `TextField` with `leading` and `trailing` |
| Text area | S | have | `TextField` with `minLines` |
| Number field | | added | `NumberField` |
| Search bar, search field | M | have | `SearchField` |
| One-time code | S | added | `CodeField` |
| Select, native select, exposed dropdown menu | M S | added | `Select` |
| Combobox | S | added | `Combobox`, and `MultiCombobox` for several picks |
| Date picker | M S | added | `DateField`; the dialog alone is `DateDialog` |
| Date range picker | M | added | `DateRangeField`, `DateRangeDialog` |
| Calendar | S | left out, because a month in the page takes half a phone; `DateDialog` shows it when it is needed | |
| Time picker, time input | M | added | `TimeField`; the dialog alone is `TimeDialog` |

## Navigation

| Component | From | Status | Here |
|---|---|---|---|
| Top app bar | M | have | `PageHeader` |
| Bottom app bar, floating toolbar | M | left out, because actions go in `PageHeader`, a `MoreButton` or a `Fab` | |
| Navigation bar | M | added | `NavBar` |
| Navigation rail | M | have | `NavRail` |
| Wide navigation rail | M | left out, because `SideDrawer` shows icons with long names | |
| Navigation drawer, sidebar | M S | have | `SideDrawer` |
| Navigation menu, menubar | S | left out, because they are for a mouse; a phone has `NavBar` and `SideDrawer` | |
| Tabs | M S | have | `Tabs` |
| Breadcrumb | S | added | `Breadcrumbs` |
| Pagination | S | left out, because a phone list grows at its end with `LoadMore` | |
| Load more | | added | `LoadMore`; for a shortened list `ShowAll` |
| Accordion, collapsible | S | added | `Accordion`; for a group of rows `SectionHeader` with `onToggle` |
| Tree | | added | `Tree` |
| Carousel | M S | added | `Carousel` |

## Over the page

| Component | From | Status | Here |
|---|---|---|---|
| Dialog | M S | have | `Dialog`, `TextDialog` |
| Alert dialog, confirm | M S | have | `ConfirmDialog` |
| Bottom sheet, drawer | M S | have | `Sheet`, `FormSheet` |
| Bottom sheet that stays in the page | M | left out, because it hides a part of the page and is hard to reach with TalkBack | |
| Side sheet | S | left out, because a phone has no room beside the page; use `Sheet` | |
| Popover | S | added | `Popover` |
| Hover card | S | left out, because a finger cannot hover; use `Popover` | |
| Tooltip | M S | added | `Tooltip` |
| Rich tooltip | M | left out, because `Popover` does this | |
| Menu, dropdown menu | M S | have | `Menu`, `MenuItem`, `MenuLabel`, `MenuSeparator`, `MoreButton` |
| Context menu | S | have | the `menu` of `ListRow`, which a long press opens |
| Command palette | S | left out, because it is for a keyboard | |
| Snackbar, toast | M S | have | `Toast`, `SnackHost`, `ToastCard` |
| Banner, alert | S | added | `Banner` |

## Marks and content

| Component | From | Status | Here |
|---|---|---|---|
| Badge | M S | have | `Badge`, `BadgedIcon`, `StatusDot` |
| Tag | | have | `Tag` |
| Avatar | S | added | `Avatar`, `AvatarGroup` |
| Icon | M | have | `TileworkIcon`, `StateIcon` |
| Keyboard hint | S | left out, because a phone has no keyboard shortcuts to show | |
| Divider, separator | M S | have | `Divider`, `Hairline` |
| Vertical divider | M S | added | `VerticalDivider` |
| Progress bar | M S | have | `Progress`, `Meter` |
| Progress circle | M | have | `PercentRing` |
| Spinner, loading indicator | M S | have | `Spinner`, `Loading`, `WorkArc` |
| Skeleton | S | added | `Skeleton`, `SkeletonRows` |
| Empty state | S | have | `EmptyState` |
| Error state | | added | `ErrorState` |
| Card | M S | have | `Panel`, `Group` |
| Card that can be tapped | M | added | `Card` |
| List item, item | M S | have | `ListRow`, `SettingsRow`, `ChoiceRow` |
| Section | | have | `SectionHeader`, `Group`, `lazyGroup` |
| Swipe to dismiss | M | have | `SwipeRow`, `DragSwipeRow` |
| Table | S | have | `Table` |
| Data table | S | left out, because sorting and picking columns needs a wide screen; use `ListRow` or `Table` | |
| Charts | S | have | `LineChart`, `BarChart`, `PairBars`, `CurveChart`, `ShareBar`, `Sparkline`, `Treemap` |
| Text, typography | M S | have | `Text`, `Heading`, `Type`, `Markdown` |
| Code block | S | have | `CodeBlock` |

## Layout and system

| Component | From | Status | Here |
|---|---|---|---|
| Scaffold | M | have | `AppScaffold` |
| Surface | M | left out, because `Panel`, `Group` and `Card` are the surfaces here | |
| Pull to refresh | M | have | `PullToRefresh` |
| Aspect ratio | S | left out, because Compose has `Modifier.aspectRatio` | |
| Scroll area | S | left out, because Compose has `Modifier.verticalScroll` and `LazyColumn` | |
| Resizable panels, drag handle | M S | left out, because a phone shows one panel at a time | |
| Direction | S | left out, because Compose has `LocalLayoutDirection` | |
| Attachment, bubble, marker, message, message scroller, questionnaire, trace | S | left out, because this library holds no chat parts | |
