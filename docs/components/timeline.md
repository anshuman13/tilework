---
title: Timeline
group: Marks and content
summary: Shows what happened to something, or how far a job has come.
names: [Timeline, Moment]
related: [progress, list-row, table]
since: 0.2.0
---

## When to use

- For the history of one thing, such as the changes to a trip.
- For a job of a few steps that takes a while, so people see which one it is at.

## When not to use

- For a job that is only a part of something done, use a progress bar.
- For a long history that people search in, use a list or a table.
- To take people through a form, put the questions on one page.

## Example

![Three things under each other with a line between them. The second has a warning sign, a line of text and a button](images/timeline-example-light.png)

<!-- code: example -->
```rust
Timeline::new([
    Moment::new("Kim moved the trip to May").when("14:02"),
    Moment::new("The hotel changed the price")
        .when("11:30")
        .text("From 2,500 to 2,900, because the dates are new.")
        .icon("warning")
        .tone(Tone::Warn)
        .child(Button::new("see", "See the offer")),
    Moment::new("Trip made").when("Monday"),
])
```
<!-- end -->

## Variants

For the steps of a job, `running` shows a turning ring and `ahead` an empty one.

![Paid has a green tick, Booking the train has a turning ring, and two more steps are muted](images/timeline-steps-light.png)

<!-- code: steps -->
```rust
Timeline::new([
    Moment::new("Paid").icon("pass").tone(Tone::Ok),
    Moment::new("Booking the train")
        .text("This takes about a minute")
        .running(),
    Moment::new("Booking the hotel").ahead(),
    Moment::new("Tickets by email").ahead(),
])
```
<!-- end -->

## Do and don't

- Do put the newest at the top in a history, and the first step at the top in a job.
- Do say who did it, and what.
- Do say in the text what went wrong when a step fails, and add a button to try again.
- Don't use an icon for every moment. Keep them for the ones that stand out.

## Accessibility

- It is read as text from the top down. The dots and icons are not read out, so say in the title when something failed.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Timeline` | What happened to something, or the steps of a job, with a line from each to the next. |
| `Timeline::new(moments)` | The moments from the top down. |
| `Moment` | One thing in a `Timeline`. |
| `Moment::new(title)` | Something that happened, with a dot before it. |
| `.when(when)` | The time or date, at the right. |
| `.text(text)` | A muted line or more under the title. |
| `.icon(name)` | A codicon in place of the dot, by its name. |
| `.tone(tone)` | What it is about, which gives the dot or icon its colour. |
| `.running()` | It goes on now: a turning ring in place of the dot. |
| `.ahead()` | It has not happened yet: muted, with an empty ring in place of the dot. |
| `.child(el)` | Something of your own under the text, such as a button. |
<!-- end -->
