---
title: Carousel
group: Content
summary: Pages side by side that a swipe turns.
names: [Carousel]
related: [tabs, card]
since: 0.1.0
---

## When to use

- For a few pictures or cards of the same kind, where the first one is enough for most people.

## When not to use

- For things people have to compare, show them under each other.
- For views with a name, use [tabs](tabs.md).

## Example

![The first of three tips, with three dots under it](images/carousel-example-light.png)

<!-- code: CarouselSample -->
```kotlin
val tips = listOf(
    "Pin a note" to "It then stays on top of the list.",
    "Swipe a note" to "To the left to delete it, to the right to finish it.",
    "Share a list" to "Everyone you add can tick things off."
)
Carousel(tips.size) { page ->
    val (title, text) = tips[page]
    Panel(Modifier.fillMaxWidth()) {
        Heading(title, role = HeadingRole.Headline)
        Text(text, minLines = 2)
    }
}
```
<!-- end -->

## Do and don't

- Do keep it to about five pages.
- Do make all pages the same height, so what is below does not jump.
- Don't turn pages by a timer.
- Don't hide the only way to something on a later page.

## Accessibility

- The dots are read as "1 of 3".
- With TalkBack a swipe with two fingers turns the page.

## API

### Carousel

Pages side by side that a swipe turns, with a dot for each; `state` says which page shows.

| Name | Type | Default | What it does |
|---|---|---|---|
| `count` | `Int` | required | How many pages there are. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `state` | `PagerState` | `rememberPagerState { count }` | Which page shows; keep one yourself to turn the pages. |
| `page` | `@Composable (Int) -> Unit` | required | Draws one page by its number, from 0. |
