---
title: Error messages
group: Patterns
summary: Tells what went wrong and what to do, as loudly as it matters.
related: [error-state, banner, toast, empty-state]
since: 0.2.0
---

## When to use

- When the app could not do or show something.

## When not to use

- For a mistake in a field, see Validation.
- For nothing to show, see Empty and loading.
- When the app can try again by itself, do that quietly first.

## How it works

The more still works, the smaller the message.

| What happened | Where |
| --- | --- |
| The page cannot be shown | in place of the page: `kit::empty_state` |
| The page is there, but what the user did failed | over it: `Banner` |
| One part of the page is missing | in that part: `kit::failed` |
| Something else has trouble, and the user can go on | at the side: a toast |

### In place of the page

![A lock over the words You cannot open this trip, why, and a button Go to your trips](images/error-messages-page-light.png)

<!-- code: page -->
```rust
let text = "It was deleted, or it was never shared with you. Ask the person who sent you the link.";
kit::empty_state("lock", "You cannot open this trip", text, &c)
    .child(
        div()
            .pt(tokens::SPACE_8)
            .child(Button::new("trips", "Go to your trips")),
    )
```
<!-- end -->

### Over the page

![A red banner says Could not save the trip and has Try again. The list stands under it](images/error-messages-banner-light.png)

<!-- code: banner -->
```rust
let failed = Banner::new("not-saved", Tone::Err, "Could not save the trip")
    .text("The server did not answer. Your changes are still here.")
    .button(Button::new("again", "Try again").on_click(|_, _, _| println!("again")));
let rows = vec![
    kit::still_row("train")
        .child(kit::lines("Train to Bergen", Some("Friday at 08:25".into()), &c))
        .into_any_element(),
];
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(failed)
    .child(kit::list(rows, kit::ROW_PAD, &c))
```
<!-- end -->

### In one part

![Under Weather a card says Could not load the weather, with Retry](images/error-messages-part-light.png)

<!-- code: part -->
```rust
let retry = kit::button("retry", "Retry", &c).on_click(|_, _, _| println!("again"));
kit::group(
    kit::section("Weather", &c),
    kit::failed("Could not load the weather", Some(retry), &c),
)
```
<!-- end -->

### At the side

![A toast says that the calendar is not connected, with Connect and a close button](images/error-messages-aside-light.png)

<!-- code: aside -->
```rust
let toast = Toast::new("The calendar is not connected. New trips will not show in it.")
    .tone(Tone::Warn)
    .action("Connect", |_, _| println!("connect"))
    .stays();
toasts.push(toast, cx);
```
<!-- end -->

### What it says

1. **What** did not work: "Could not save the trip".
2. **Why**, if it helps: "The server did not answer."
3. **What now**: a button, or "Your changes are still here."

| Instead of | Write |
| --- | --- |
| Error 504 | Could not save the trip. The server took too long. |
| Oops! Something went wrong | Could not load your trips |
| Sorry, you are not authorised | You cannot open this trip. Ask Kim to share it. |

### Common causes

| Cause | What to do |
| --- | --- |
| No network | Show what is on the device under one `Banner`. Go on by yourself when it is back. |
| Signed out | Go to the sign-in page, and come back to the same place. |
| Not allowed | Say who can give access. |
| Not found or deleted | Say which, and link to the list. |
| Took too long | Offer to try again. Say whether anything was saved. |
| Too many tries | Say when the next one can be made. |
| Storage is full | Say how much is needed and where to make room. |
| A fault in the app | Say so. Put the code behind Details. |

## Do and don't

- Do keep what the user made.
- Don't blame the user.
- Don't show codes. `kit::failed` puts them behind Details.
- Don't say the same error twice.

## Accessibility

- `Banner` and `Toasts` are read out. `kit::failed` is not, so use a banner for what the user waits for.
- An error toast stays until it is closed.
