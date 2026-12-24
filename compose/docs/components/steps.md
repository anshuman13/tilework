---
title: Steps
group: Feedback
summary: The steps of a task, numbered, with the one people are at.
names: [Steps, Step, StepState]
related: [timeline, progress, accordion]
since: 0.2.0
---

## When to use

- For a task of three to seven steps in a fixed order, such as setting up a device.
- To show how far something is that goes through known steps, such as a delivery.

## When not to use

- For events with a time, use a [timeline](timeline.md).
- For how far one step is, use a [progress bar](progress.md).
- For things that can be done in any order, use a list with a [checkbox](checkbox.md) for each.

## Example

![Pick a bed is done, Order the seeds is open with a button, Plant them comes next](images/steps-example-light.png)

<!-- code: StepsSample -->
```kotlin
Steps(
    listOf(
        Step("Pick a bed", StepState.Done),
        Step("Order the seeds", StepState.Current, meta = "Two shops have them") {
            Button("Order", onClick = {})
        },
        Step("Plant them")
    )
)
```
<!-- end -->

## States

From top to bottom: done, failed, current and not started.

![Four steps, one in each state](images/steps-states-light.png)

## Do and don't

- Do start every title with a verb.
- Do show content only in the current step.
- Do say in `meta` what to do when a step failed.
- Don't use it for steps that are pages of their own. Say "Step 2 of 4" in a `CloseHeader`.

## Accessibility

- TalkBack reads each mark as its place and its state: "Step 2 of 4, Current". The words are fields of `Strings`.
- The state shows with an icon or a heavier line as well as a colour.
- The numbers keep their size when the text of the phone grows. The titles grow.
- A long title wraps.

## API

### Steps

The steps of a task under each other, numbered, with the one people are at.

| Name | Type | Default | What it does |
|---|---|---|---|
| `steps` | `List<Step>` | required | The steps, in their order. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |

### Step

One step of `Steps`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `title` | `String` | required | What is done in this step. |
| `state` | `StepState` | `StepState.Todo` | How far it is. |
| `meta` | `String?` | `null` | A muted line under the title. |
| `content` | `(@Composable ColumnScope.() -> Unit)?` | `null` | What belongs to the step, such as a button; usually only for the current one. |

### StepState

How far a step of `Steps` is.

Values: `Todo`, `Current`, `Done`, `Failed`.
