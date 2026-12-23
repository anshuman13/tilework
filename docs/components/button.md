---
title: Button
group: Buttons and links
summary: An action with its name on it.
names: [Button, ButtonRow, ButtonVariant, ButtonSize]
related: [icon-button, fab, link, dialog]
since: 0.1.0
---

## When to use

- For an action on this page: save, share, delete.
- `Filled` is for the one main action of a page, sheet or dialog.
- `Lg` with `fill` is for the action at the bottom of a page.

## When not to use

- To open another page or a web address, use a [`Link`](link.md) or a [`ListRow`](list-row.md).
- For an action everyone knows by its icon, such as closing or searching, use an [`IconBtn`](icon-button.md).
- For the main action of a list, such as adding a row, use a [`Fab`](fab.md).
- For something that is on or off, use a [`Switch`](switch.md).

## Example

<!-- code: ButtonSample -->
```kotlin
Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Button("Save", onClick = {}, variant = ButtonVariant.Filled)
    Button("Share", onClick = {}, icon = "share")
    Button("Delete list", onClick = {}, variant = ButtonVariant.Danger)
}
```
<!-- end -->

## Variants

![The four variants: Filled, Outlined, Danger and Plain](images/button-variants-light.png)

| Variant | For |
|---|---|
| `Filled` | The main action. One on a screen at most. |
| `Outlined` | Every other action. This is the default. |
| `Danger` | An action that deletes something. |
| `Plain` | An action that matters least, beside an outlined one. |

![The three sizes](images/button-sizes-light.png)

`Md` is 44dp high and fits most places. `Sm` (32dp) goes in a card or a row, and `Lg` (56dp) stands alone at the bottom of a page.

![Buttons with an icon before the text](images/button-with-an-icon-light.png)

![A large button over the full width](images/button-full-width-light.png)

![Two buttons that share the width](images/button-side-by-side-light.png)

A `ButtonRow` puts two or three buttons over the width of a page.

<!-- code: ButtonRowSample -->
```kotlin
ButtonRow {
    Button("Not now", onClick = {}, Modifier.weight(1f))
    Button("Save", onClick = {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
}
```
<!-- end -->

## States

![The four variants turned off](images/button-off-light.png)

A button that is off is faded and takes no taps. While its action runs, turn it off and change its text: "Saving…".

## Do and don't

- Do start with a verb and keep it to one to three words: "Add note".
- Do put the main action last in a row of buttons.
- Don't place two `Filled` buttons on one screen.
- Don't turn Save off because a field is empty. Leave it on and show the error at the field.
- Don't rely on the red of `Danger` alone. The word has to say it too: "Delete".

## Accessibility

- TalkBack reads the text and says that it is a button. The icon is not read.
- Every size can be tapped on an area at least 48dp high.
- The text grows with the text size of the phone, and is cut off at the end of its one line. Keep it short.

## API

### Button

An action with its name on it; use `IconBtn` when only an icon fits.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The verb, such as "Save". It stays on one line. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `variant` | `ButtonVariant` | `ButtonVariant.Outlined` | How strong it looks. |
| `size` | `ButtonSize` | `ButtonSize.Md` | How large it is; every size can be tapped on 48dp. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `fill` | `Boolean` | `false` | Takes the full width. |

### ButtonRow

Two or three buttons side by side over the width of the page; give each `Modifier.weight(1f)`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable RowScope.() -> Unit` | required | The buttons, the main one last. |

### ButtonVariant

How strong a button looks; one `Filled` on a screen, `Danger` for an action that deletes, `Plain` for only its text.

Values: `Filled`, `Outlined`, `Danger`, `Plain`.

### ButtonSize

How large a button is; `Lg` for the one action at the bottom of a page.

Values: `Sm`, `Md`, `Lg`.
