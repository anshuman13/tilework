---
title: Button
group: Controls
summary: An action with its name on it.
names: [Button, ButtonVariant, ButtonSize]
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

![The five variants: Filled, Tinted, Gray, Plain and Danger](images/button-variants-light.png)

| Variant | For |
|---|---|
| `Filled` | The main action. One on a screen at most. |
| `Tinted` | An action that matters more than the others, but is not the main one. |
| `Gray` | Every other action. This is the default. |
| `Plain` | The way out beside a stronger button, such as "Not now". |
| `Danger` | An action that deletes something. |

![The three sizes](images/button-sizes-light.png)

`Md` is 40dp high and fits most places. `Sm` (32dp) goes in a card or a row, and `Lg` (56dp) stands alone at the bottom of a page.

![Buttons with an icon before the text](images/button-with-an-icon-light.png)

![A large button over the full width](images/button-full-width-light.png)

## States

![The five variants turned off](images/button-off-light.png)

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
| `variant` | `ButtonVariant` | `ButtonVariant.Gray` | How strong it looks. |
| `size` | `ButtonSize` | `ButtonSize.Md` | How large it is; every size can be tapped on 48dp. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `fill` | `Boolean` | `false` | Takes the full width. |

### ButtonVariant

How strong a button looks; one `Filled` on a screen, `Danger` for an action that deletes.

Values: `Filled`, `Tinted`, `Gray`, `Plain`, `Danger`.

### ButtonSize

How large a button is; `Lg` for the one action at the bottom of a page.

Values: `Sm`, `Md`, `Lg`.
