---
title: Error state
group: Feedback
summary: What a list or page shows when it could not load.
names: [ErrorState]
related: [empty-state, banner, load-more]
since: 0.1.0
---

## When to use

- When there is nothing to show because reading it failed.

## When not to use

- When there are old rows, keep them and show a [banner](banner.md).
- When a form could not be saved, keep what was typed and show a `Banner` or the `error` of the field.
- When the next rows of a list failed, use `error` of [load more](load-more.md).

## Example

Set `small` to false for a page that could not load as a whole. It then stands in the same place as an [empty state](empty-state.md).

!["Notes could not load", the reason and the button Try again](images/error-state-example-light.png)

<!-- code: ErrorStateSample -->
```kotlin
ErrorState("Notes could not load", detail = "There is no connection.", onRetry = {})
```
<!-- end -->

## Variants

### With details

For an error that someone has to report. Pass the message of the system as `raw`, and it stays behind a tap.

![An error with a button to try again and the line "Show details"](images/error-state-with-the-raw-message-light.png)

## Do and don't

- Do say what failed in the words of the app: "The notes did not load".
- Do give the reason when people can do something about it: "The phone is offline."
- Do leave out `onRetry` when trying again cannot help.
- Don't put a code or a message from a server in the title. It goes in `raw`.

## Accessibility

- TalkBack reads it when it shows.
- The button is read as "Try again". The words are fields of `Strings`.
- The text behind "Show details" can be selected and copied.

## API

### ErrorState

What a list or page shows when it could not load; `detail` says why, and `onRetry` adds a button.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What failed, such as "The notes did not load". |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `detail` | `String?` | `null` | Why, when it helps. |
| `small` | `Boolean` | `true` | Fits it in a list; false fills a page. |
| `raw` | `String?` | `null` | The message of the system, which shows after a tap on "Show details" and can be selected. |
| `action` | `String` | `LocalStrings.current.tryAgain` | The text of the button, when the way on is another one than "Try again". |
| `onRetry` | `(() -> Unit)?` | `null` | Adds a button to try again. |
