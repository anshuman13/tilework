---
title: Button
group: Actions
summary: An action with its name on it.
names: [Button, ButtonRow, ButtonVariant, ButtonSize, ButtonsAcross, Rest, resting, noTaps]
related: [icon-button, fab, link, dialog]
since: 0.1.0
---

## When to use

- For an action on this page: save, share, delete.
- For the one thing people come to a page for, large and at the bottom.

## When not to use

- To open another page or a web address, use a [link](link.md) or a [list row](list-row.md).
- For an action everyone knows by its icon, such as closing or searching, use an [icon button](icon-button.md).
- For the main action of a list, such as adding a row, use a [floating button](fab.md).
- For something that is on or off, use a [switch](switch.md).

## Example

![Three buttons: Save filled, Share with an outline, and Delete in red](images/button-example-light.png)

<!-- code: ButtonSample -->
```kotlin
Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Button("Save", onClick = {}, variant = ButtonVariant.Filled)
    Button("Share", onClick = {})
    Button("Delete", onClick = {}, variant = ButtonVariant.Danger)
}
```
<!-- end -->

## Variants

### Looks

Pick the look by how much the action matters. Set it with `variant`.

| Look | For |
|---|---|
| Filled | The main action, one on a screen |
| Outlined | Every other action |
| Raised | An action on a card |
| Danger | Deletes something |
| Plain | Matters least |

![The five looks: Filled, Outlined, Danger, Plain and Raised](images/button-variants-light.png)

### With an icon

For an action people look for often. Give its name in `icon`.

![Add note with a plus, and Share with an arrow](images/button-with-an-icon-light.png)

<!-- code: ButtonIconSample -->
```kotlin
Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Button("Add note", onClick = {}, icon = "add", variant = ButtonVariant.Filled)
    Button("Share", onClick = {}, icon = "share")
}
```
<!-- end -->

### Sizes

Small for a card or a row, large for the bottom of a page. `Sm` is 32dp high, `Md` 44dp and `Lg` 56dp.

![A small Reply, a medium Add note and a large Start the trip](images/button-sizes-light.png)

<!-- code: ButtonSizesSample -->
```kotlin
Row(
    horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    verticalAlignment = Alignment.CenterVertically
) {
    Button("Reply", onClick = {}, size = ButtonSize.Sm)
    Button("Add note", onClick = {})
    Button("Start the trip", onClick = {}, size = ButtonSize.Lg)
}
```
<!-- end -->

### Full width

For the main action of a page, at the bottom. Set `fill` to take the full width.

![A large button over the full width](images/button-full-width-light.png)

<!-- code: ButtonFillSample -->
```kotlin
Button(
    "Book the trip",
    onClick = {},
    variant = ButtonVariant.Filled,
    size = ButtonSize.Lg,
    fill = true
)
```
<!-- end -->

### Side by side

Two or three actions can share the width, with the main one last. Put them in a `ButtonRow` and give each a `weight`.

![Not now and Save, each half of the width](images/button-side-by-side-light.png)

<!-- code: ButtonRowSample -->
```kotlin
ButtonRow {
    Button("Not now", onClick = {}, Modifier.weight(1f))
    Button("Save", onClick = {}, Modifier.weight(1f), variant = ButtonVariant.Filled)
}
```
<!-- end -->

### That opens choices or stands on a card

`opens` shows an arrow for a button that says what is chosen. `Raised` stands out on a card or a filled box.

![This week with an arrow, and a raised Share](images/button-that-opens-choices-or-stands-on-a-card-light.png)

<!-- code: ButtonOpensSample -->
```kotlin
Row(horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)) {
    Button("This week", onClick = {}, size = ButtonSize.Sm, opens = true)
    Button("Share", onClick = {}, size = ButtonSize.Sm, variant = ButtonVariant.Raised)
}
```
<!-- end -->

### Unequal widths

For answers of different lengths. `ButtonsAcross` gives each the room its text needs, or a line of its own.

![No, Later and a wider Water every plant on one line](images/button-unequal-widths-light.png)

<!-- code: ButtonsAcrossSample -->
```kotlin
ButtonsAcross {
    Button("No", onClick = {}, size = ButtonSize.Slim)
    Button("Later", onClick = {}, size = ButtonSize.Slim)
    Button("Water every plant", onClick = {}, size = ButtonSize.Slim, variant = ButtonVariant.Filled)
}
```
<!-- end -->

### After another question

When one question takes the place of another, put the card in a `Rest`. Its buttons wait half a second, so a double tap does not answer both.

![A card that asks "Water the basil?" with faded No and Yes](images/button-after-another-question-light.png)

<!-- code: RestSample -->
```kotlin
val questions = listOf("Water the basil?", "Move the lemon tree?")
var at by remember { mutableIntStateOf(0) }
Rest(of = at) {
    Panel {
        Text(questions[at % questions.size])
        ButtonsAcross {
            Button("No", onClick = { at++ }, variant = ButtonVariant.Raised)
            Button("Yes", onClick = { at++ }, variant = ButtonVariant.Filled)
        }
    }
}
```
<!-- end -->

## States

A button that is off is faded and takes no taps. While its action runs, turn it off and change its text: "Saving…". In the picture all the looks are off.

![Save, Share, Delete and Skip, all faded](images/button-off-light.png)

## Do and don't

- Do start with a verb and keep it to one to three words: "Add note".
- Don't place two `Filled` buttons on one screen.
- Don't turn Save off because a field is empty. Leave it on and show the error at the field.
- Don't rely on the red of `Danger` alone. The word has to say it too: "Delete".

## Accessibility

- TalkBack reads the text and says that it is a button. The icon is not read.
- Every size can be tapped on an area at least 48dp high.
- The text grows with the text size of the phone, and wraps when it does not fit. Keep it short.

## API

### Button

An action with its name on it; use `IconBtn` when only an icon fits.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The verb, such as "Save". It wraps when it does not fit. |
| `onClick` | `() -> Unit` | required | Runs after a tap. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `variant` | `ButtonVariant` | `ButtonVariant.Outlined` | How strong it looks. |
| `size` | `ButtonSize` | `ButtonSize.Md` | How large it is; every size can be tapped on 48dp. |
| `icon` | `String?` | `null` | The name of an icon before the text. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
| `fill` | `Boolean` | `false` | Takes the full width. |
| `opens` | `Boolean` | `false` | Shows an arrow down after the text, for a button that says what is chosen and opens the choices. |

### ButtonRow

Two or three buttons side by side over the width of the page; give each `Modifier.weight(1f)`. With a large text size those that do not fit go below.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable RowScope.() -> Unit` | required | The buttons, the main one last. |

### ButtonVariant

How strong a button looks; one `Filled` on a screen, `Raised` on a card or a filled box, `Danger` for an action that deletes, `Plain` for only its text.

Values: `Filled`, `Outlined`, `Raised`, `Danger`, `Plain`.

### ButtonSize

How large a button is; `Lg` for the one action at the bottom of a page, and `Slim`, as high as `Md` with a smaller text, for three in a card.

Values: `Sm`, `Slim`, `Md`, `Lg`.

### ButtonsAcross

Buttons side by side over the full width, each at least as wide as its text needs. When they do not fit on one line, as with a large text size, each has a line of its own. `ButtonRow` makes them equally wide.

| Name | Type | Default | What it does |
|---|---|---|---|
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `content` | `@Composable () -> Unit` | required | The buttons, the main one last. |

### Rest

Holds the buttons in it for half a second after one question took the place of another, so the second tap of a double tap does not answer what just came.

| Name | Type | Default | What it does |
|---|---|---|---|
| `of` | `Any?` | required | What the card asks; when it changes, the buttons rest again. |
| `content` | `@Composable () -> Unit` | required | The card with its buttons. |

### resting

Whether the `Rest` around this holds the buttons now, for a control of your own.

```kotlin
val resting: Boolean
```

### noTaps

Takes every tap while `on`, such as while a page slides in.

```kotlin
fun Modifier.noTaps(on: Boolean): Modifier
```
