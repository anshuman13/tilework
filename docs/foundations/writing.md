---
title: Writing
group: Foundations
summary: Uses the words people use, and says what happens.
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
| Switch | what is so when it is on | "Mail before a trip" |
| Error | what is wrong, then what to do | "Could not save the trip. Check your connection." |
| Empty page | what will be here, and how | "No trips yet. Plan one with New trip." |
| Work | what is done now, with three dots | "Saving…" |
| Afterwards | what was done | "Trip archived" |

## Style

- Write as you would say it to someone beside you, in short sentences.
- Only the first word and names have a capital: "New trip", and not "New Trip".
- A label, a title or a button has no full stop. A sentence has one.
- Take one word for one thing and keep it. If it is a trip on one page, it is not a journey on the next.
- Say "you" to the user, and leave out "please", "sorry" and exclamation marks.
- Write numbers as digits: "3 trips". Write "1 trip" and "No trips", and not "1 trip(s)".

## Dates and numbers

| What | How |
| --- | --- |
| This week | "Today 14:02", "Fri 08:25" |
| This year | "8 May" |
| Another year | "8 May 2025" |
| Just now | "2 min ago", with the full time in a tooltip |
| Large numbers | parted in threes as the user's country does, "12 400" |
| Sizes and money | with their unit, "40 MB", "1 240 kr" |

Take the order of day and month, and 24 or 12 hours, from the user's settings.

## Other languages

- Leave room. German or Finnish is often a third longer than English.
- Don't build a sentence out of pieces. The order of words differs between languages.
- The words that components show by themselves are in `Strings`. Pass your own in `Hooks::strings`.

## Do and don't

- Do put the important word first, so that a list can be scanned.
- Do name the thing in a question: a button says "Delete", and the title says what.
- Don't blame the user. "The end is before the start" says enough.
- Don't show codes. Put them behind Details, for whoever helps.
- Don't explain a button in a text under it. Give it a better name.
