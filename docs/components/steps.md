---
title: Steps
group: Marks and content
summary: The steps of a task, numbered, with the one people are at.
names: [Steps, Step, StepState]
related: [timeline, progress, accordion]
since: 0.2.0
---

## When to use

- For a task of three to seven steps in a fixed order, such as setting up a device.
- To show how far something is that goes through known steps, such as a delivery.

## When not to use

- For events with a time, use a [`TimelineRow`](timeline.md).
- For how far one step is, use [`Progress`](progress.md).
- For things that can be done in any order, use a list with a [`Checkbox`](checkbox.md) for each.

## Example

<!-- code: StepsSample -->
<!-- end -->

## States

![Four steps: one done, one failed, the current one with a button and one that is not started](images/steps-states-light.png)

## Do and don't

- Do start every title with a verb.
- Do show content only in the current step.
- Do say in `meta` what to do when a step failed.
- Don't use it for steps that are pages of their own. Say "Step 2 of 4" in a `CloseHeader`.

## Accessibility

- TalkBack reads each mark as its place and its state: "Step 2 of 4, Current". The words are fields of `Strings`.
- The state shows with an icon or a heavier line as well as a colour.
- The numbers keep their size when the text of the phone grows. The titles grow.

## API
