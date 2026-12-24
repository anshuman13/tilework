---
title: Toast
group: Feedback
summary: A short message at the bottom that goes away by itself.
names: [Toast, SnackHost, ToastCard, SnackState, SnackResult, SnackFloor, aboveSnacks, rememberShowSnack, SNACK_MS]
related: [banner, confirm-dialog, app-scaffold]
since: 0.1.0
---

## When to use

- To say that something is done, when the page does not show it.
- To offer Undo after something was deleted or moved.

## When not to use

- For a problem that is still there, use a [banner](banner.md).
- For something that needs an answer, use a [dialog](dialog.md).
- For an error at a field, use the `error` of the field.

## Example

An `AppScaffold` has a place for toasts. Without one, put a `Toast` in the page. A new toast takes the place of the one that shows.

!["Note deleted" with Undo, below the button that deleted it](images/toast-example-light.png)

<!-- code: ToastSample -->
```kotlin
val snacks = remember { SnackState() }
val show = rememberShowSnack(snacks)
val scope = rememberCoroutineScope()
Box(Modifier.fillMaxWidth().height(Tokens.scrollShort)) {
    Button("Delete the note", onClick = {
        scope.launch {
            val result = show("Note deleted", "Undo", SNACK_MS)
            val undo = result == SnackResult.ActionPerformed
            if (undo) show("Note is back", null, SNACK_MS)
        }
    })
    Toast(snacks, Modifier.align(Alignment.BottomCenter))
}
```
<!-- end -->

## Variants

### In the page

For news that stays until your app removes it. Use a `ToastCard`.

!["A new version is ready" with Restart](images/toast-in-the-page-light.png)

<!-- code: ToastCardSample -->
```kotlin
ToastCard("A new version is ready", action = "Restart", onAction = {})
```
<!-- end -->

## Do and don't

- Do keep it to one line: what happened, in the past tense.
- Do keep one `SnackState` for the whole app.
- Do mark an input box at the bottom with `aboveSnacks`, so a toast does not cover it.
- Don't show a toast for what people can see happen.
- Don't put the only way to something in a toast.

## Accessibility

- It stays for at least 5 seconds, and longer when the phone is set to give more time.
- TalkBack reads it when it shows.
- A swipe sideways or a tap takes it away.
- A `ToastCard` is not read when it shows, only when people get to it.

## API

### Toast

The one `SnackHost` of a whole app; raise a toast with `rememberShowSnack`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `state` | `SnackState` | required | Which toast shows; made with `remember { SnackState() }`. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `floor` | `SnackFloor?` | `null` | The input boxes the toast stays above. |

### SnackHost

The place where snacks show, at the bottom of a screen; with a `floor` they stay above the input box.

| Name | Type | Default | What it does |
|---|---|---|---|
| `state` | `SnackState` | required | Which snack shows; made with `remember { SnackState() }`. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `floor` | `SnackFloor?` | `null` | The input boxes the snack stays above. |

### ToastCard

A toast that stays in the page until the app removes it.

| Name | Type | Default | What it does |
|---|---|---|---|
| `text` | `String` | required | The words it shows. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `action` | `String?` | `null` | The text of its button; null for none. |
| `onAction` | `() -> Unit` | `{}` | Runs after a tap on that button. |

### SnackState

The snack on screen; keep one for each `SnackHost` with `remember` and raise a snack with `rememberShowSnack`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `dismiss` | `fun()` | `none` | Takes the snack on screen away. |

### SnackResult

What ended a snack: its action was tapped, or it went away.

Values: `Dismissed`, `ActionPerformed`.

### SnackFloor

Where the input boxes on screen start, so a snack shows above them; share one between the boxes and the host.

```kotlin
class SnackFloor
```

### aboveSnacks

Marks an input box that a snack must not cover.

```kotlin
fun Modifier.aboveSnacks(floor: SnackFloor): Modifier
```

### rememberShowSnack

A function that shows a text with an optional action for some milliseconds, in place of the snack showing.

```kotlin
fun rememberShowSnack(state: SnackState): suspend (String, String?, Long) -> SnackResult
```

### SNACK_MS

How long a snack stays at least, in milliseconds.

```kotlin
const val SNACK_MS: Long
```
