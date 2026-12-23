---
title: Writing
group: Foundations
summary: How to write labels, messages and dates.
related: [error-messages, empty-and-loading, confirm-dialog, help]
since: 0.2.0
---

## Before and after

![Seven texts with a cross, each beside a better one with a tick, such as Submit and Save trip](images/writing-before-after-light.png)

## Which words

| Where | How | Example |
| --- | --- | --- |
| Button | a verb, and the thing if it is not clear | "Save", "Copy link", "New trip" |
| Title of a page | what is on it | "Trips" |
| Title of a question | what will happen, as a question | "Delete the trip to Bergen?" |
| Label of a field | a noun, without a colon | "Date of birth" |
| Switch | what you get when it is on | "Mail before a trip" |
| Error | what is wrong, then what to do | "Could not save the trip. Check your connection." |
| Empty page | what will be here, and how | "No trips yet. Plan one with New trip." |
| Work | what is done now, with three dots | "Saving…" |
| Afterwards | what was done | "Trip archived" |

## Style

- Short sentences, as you would say them.
- Only the first word and names have a capital: "New trip".
- Labels, titles and buttons have no full stop.
- One word for one thing, everywhere.
- Leave out "please", "sorry" and exclamation marks.
- Digits for numbers: "3 trips", "1 trip", "No trips".

## Dates and numbers

| What | How |
| --- | --- |
| This week | "Today 14:02", "Fri 08:25" |
| This year | "8 May" |
| Another year | "8 May 2025" |
| Just now | "2 min ago", with the full time in a tooltip |
| Large numbers | grouped in thousands the way the user's country does, "12 400" |
| Sizes and money | with their unit, "40 MB", "1 240 kr" |

Follow the user's settings for the order of day and month, and for 24 or 12 hours.

## Other languages

- Leave room for words a third longer.
- Don't join translated fragments into a sentence.
- The words of the components are in `Strings`. Pass your own in `Hooks::strings`.

## Do and don't

- Do put the important word first.
- Don't blame the user.
- Don't show codes. Put them behind Details.
- Don't explain a button in a text under it. Rename it.
