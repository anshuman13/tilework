---
title: Timeline
group: Content
summary: Shows what happened to something, or which step a job is at.
names: [Timeline, Moment]
also: [steps, stepper, history, activity log]
related: [progress, list-row, table]
since: 0.2.0
---

## Example

![Three things under each other with a line between them, each with its time](images/timeline-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
Timeline::new([
    Moment::new("Kim moved the trip to May").when("14:02"),
    Moment::new("Alex booked the hotel").when("11:30"),
    Moment::new("Trip made").when("Monday"),
])
```
<!-- end -->

</details>

## Variants

![The first of two things has a warning sign and a line of text](images/timeline-detail-light.png)

<details>
<summary>Code</summary>

<!-- code: detail -->
```rust
Timeline::new([
    Moment::new("The hotel changed the price")
        .when("11:30")
        .text("From 2,500 to 2,900")
        .icon("warning")
        .tone(Tone::Warn),
    Moment::new("Trip made").when("Monday"),
])
```
<!-- end -->

</details>

## States

`running` shows a turning ring and `ahead` an empty one.

![Paid has a green tick, Booking the train has a turning ring, and the next step is muted](images/timeline-steps-light.png)

<details>
<summary>Code</summary>

<!-- code: steps -->
```rust
Timeline::new([
    Moment::new("Paid").icon("pass").tone(Tone::Ok),
    Moment::new("Booking the train").running(),
    Moment::new("Booking the hotel").ahead(),
])
```
<!-- end -->

</details>

## When to use

- For the history of one thing
- For a job of a few steps that takes a while

## When not to use

- A progress bar, for one part of a job
- A list, for a history people search in

## Do and don't

- Do put the newest first in a history, and the first step first in a job.
- Do say what went wrong when a step fails.

## Accessibility

Icons and colours are not read out, so say in the title what went wrong.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `Timeline` | What happened to something, or the steps of a job, with a line from each to the next. A screen reader finds a list and is given its number of moments. |
| `Timeline::new(moments)` | The moments from the top down. |
| `Moment` | One thing in a `Timeline`. |
| `Moment::new(title)` | Something that happened, with a dot before it. |
| `.when(when)` | The time or date, at the right, or below a title that it would leave too little room. |
| `.text(text)` | A muted line or more under the title. |
| `.icon(name)` | A codicon in place of the dot, by its name. |
| `.tone(tone)` | What it is about, which gives the dot or icon its colour. |
| `.running()` | It goes on now: a turning ring in place of the dot. |
| `.ahead()` | It has not happened yet: muted, with an empty ring in place of the dot. A screen reader says that it has not started. |
| `.child(el)` | Something of your own under the text, such as a button. |
<!-- end -->

</details>
