---
title: Carousel
group: Text and media
summary: Pages side by side that a swipe turns.
names: [Carousel]
related: [tabs, card]
since: 0.1.0
---

## When to use

- For a few pictures or cards of the same kind, where the first one is enough for most people.

## When not to use

- For things people have to compare, show them under each other.
- For views with a name, use [`Tabs`](tabs.md).

## Example

<!-- code: CarouselSample -->
```kotlin
val tips = listOf("Pin a note to keep it on top.", "Swipe a note to delete it.")
Carousel(tips.size) { page -> Panel { Text(tips[page]) } }
```
<!-- end -->

## Variants

![The first of three pages, with three dots under it](images/carousel-three-pages-light.png)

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
