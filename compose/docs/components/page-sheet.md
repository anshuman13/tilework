---
title: Page sheet
group: Overlays
summary: The page of one thing, over the list it came from.
names: [PageSheet]
related: [sheet, form-sheet, list-row]
since: 0.2.0
---

## When to use

- To open one thing from a list, look at it, change a little and come back to the same place.

## When not to use

- For a list of picks or a few details, use a [sheet](sheet.md).
- For a form that is saved with a button, use a [form sheet](form-sheet.md).
- For something people stay in for a while, open a page with a [page header](page-header.md).

## Example

Leave out `menu` or `buttons` when there is nothing to put in them.

![A note over the page it came from, with a cross, a menu, three facts and two buttons](images/page-sheet-example-light.png)

<!-- code: PageSheetSample -->
```kotlin
var open by remember { mutableStateOf(true) }
if (open) {
    PageSheet(
        onDismiss = { open = false },
        menu = { dismiss -> MenuItem("Delete", "trash", dismiss, danger = true) },
        buttons = {
            Button("Share", onClick = {}, Modifier.weight(1f))
            Button("Edit", {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
        }
    ) {
        Heading("Garden plan", Modifier.padding(horizontal = Tokens.listPad))
        SettingsRow("Shared with", value = "Noor", onClick = {})
        SettingsRow("Notebook", value = "Garden", onClick = {})
        SettingsRow("Changed", value = "Today")
    }
}
```
<!-- end -->

## Do and don't

- Do start with the name of the thing as a `Heading` or an `InlineField`.
- Do keep the main action at the bottom, and the ones that delete in the menu.
- Do pass a `snack` for messages. The sheet covers those of the page.
- Do save changes at once. There is no button that saves the page.
- Don't open a second one from it.

## Accessibility

- The cross is read as "Close" and the three dots as "More".
- Back, the cross and a drag down close it.
- The buttons stay in view while the content scrolls.

## API

### PageSheet

The page of one thing over the list it came from, as high as the screen: a cross and a menu at the top, content that scrolls, and buttons that stay at the bottom. It has no title, because the first thing in it is its heading.

| Name | Type | Default | What it does |
|---|---|---|---|
| `onDismiss` | `() -> Unit` | required | Runs when it is closed; take it off the page here. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `menu` | `(@Composable ColumnScope.(dismiss: () -> Unit) -> Unit)?` | `null` | The items of the menu behind the three dots; call `dismiss` in each. |
| `buttons` | `(@Composable RowScope.() -> Unit)?` | `null` | One to three buttons at the bottom, each with `Modifier.weight(1f)`. |
| `onBack` | `(() -> Unit)?` | `null` | Shows a back arrow in place of the cross, for a page that another one in the sheet led to; Back calls it too. |
| `end` | `(@Composable RowScope.() -> Unit)?` | `null` | Icon buttons at the top, before the menu. |
| `color` | `Color` | `palette.containerLow` | The fill of the sheet. |
| `scroll` | `ScrollState` | `rememberScrollState()` | The scroll position of the content; pass a new one for each page the sheet shows. |
| `snack` | `SnackState?` | `null` | Messages that show over the content, above `buttons`; a sheet covers those of the page. |
| `content` | `@Composable ColumnScope.() -> Unit` | required | What scrolls. It goes from side to side, as rows do. |
