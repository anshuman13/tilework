---
title: Page sheet
group: Over the page
summary: The page of one thing, over the list it came from.
names: [PageSheet]
related: [sheet, form-sheet, list-row]
since: 0.2.0
---

## When to use

- To open one thing from a list, look at it, change a little and come back to the same place.

## When not to use

- For a list of picks or a few details, use a [`Sheet`](sheet.md).
- For a form that is saved with a button, use a [`FormSheet`](form-sheet.md).
- For something people stay in for a while, open a page with a [`PageHeader`](page-header.md).

## Example

<!-- code: PageSheetSample -->
<!-- end -->

## Variants

![A page over a list, with a cross, a menu, a heading, two facts and two buttons](images/page-sheet-page-of-one-thing-light.png)

Leave out `menu` or `buttons` when there is nothing to put in them.

## Do and don't

- Do start with the name of the thing as a `Heading` or an `InlineField`.
- Do keep the main action at the bottom, and the ones that delete in the menu.
- Do save changes at once. There is no button that saves the page.
- Don't open a second one from it.

## Accessibility

- The cross is read as "Close" and the three dots as "More".
- Back, the cross and a drag down close it.
- The buttons stay in view while the content scrolls.

## API
