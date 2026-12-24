---
title: Slider
group: Input
summary: A value in a range, for when the exact number matters little.
names: [Slider, RangeSlider]
related: [number-field]
since: 0.1.0
---

## When to use

- For a value people judge by its effect, such as volume or text size.
- Use `RangeSlider` for a lowest and a highest value, such as a price filter.

## When not to use

- When the exact number matters, use a [number field](number-field.md).
- For three or four fixed values, use a [segmented control](segmented-control.md).

## Example

![The volume at 40%](images/slider-example-light.png)

<!-- code: SliderSample -->
```kotlin
var volume by remember { mutableFloatStateOf(0.4f) }
Slider(volume, { volume = it }, label = "Volume")
```
<!-- end -->

## Variants

### With stops

For a few whole numbers. `steps` is the number of stops between the ends, so 1 to 6 has 4. `format` writes the value beside the label.

![People at 3, with a stop at each number](images/slider-with-stops-light.png)

<!-- code: SliderStepsSample -->
```kotlin
var people by remember { mutableFloatStateOf(3f) }
Slider(
    people,
    { people = it },
    label = "People",
    range = 1f..6f,
    steps = 4,
    format = { "${it.toInt()}" }
)
```
<!-- end -->

### Two handles

For a lowest and a highest value on one line. A `RangeSlider` takes both as one range.

![Open from 8:00 to 18:00](images/slider-two-handles-light.png)

<!-- code: RangeSliderSample -->
```kotlin
var hours by remember { mutableStateOf(8f..18f) }
RangeSlider(
    hours,
    { hours = it },
    label = "Open",
    range = 0f..24f,
    steps = 23,
    format = { "${it.toInt()}:00" }
)
```
<!-- end -->

## States

From top to bottom: at the lowest value with a hint, at the highest, and off.

![Sliders at the lowest value, at the highest and turned off](images/slider-ends-and-off-light.png)

## Do and don't

- Do show the effect while the finger moves, and save in `onDone`.
- Do write the unit in `format`: "200 kr".
- Don't use a range so large that one pixel is many steps.

## Accessibility

- TalkBack reads the label and the text from `format`, and the volume keys or a swipe change the value.
- In a `RangeSlider` each of the two handles can be moved by itself.
- A long label and its value share the line and wrap.

## API

### Slider

A value in a range, for when the exact number matters little; use `NumberField` when it does. `format` writes the value (a percentage of the range by default), `steps` is how many stops lie between the ends, and `onDone` runs when the finger lifts.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `Float` | required | The value, inside `range`. |
| `onValueChange` | `(Float) -> Unit` | required | Gets the value while the finger moves. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `range` | `ClosedFloatingPointRange<Float>` | `0f..1f` | The lowest and the highest value. |
| `steps` | `Int` | `0` | How many stops lie between the two ends; 0 for none. |
| `format` | `(Float) -> String` | `{ percentOf(it, range) }` | Writes the value beside the label; a percentage of the range by default. |
| `onDone` | `(() -> Unit)?` | `null` | Runs when the finger lifts. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |

### RangeSlider

A lowest and a highest value in a range, such as a price filter; the parameters are those of `Slider`.

| Name | Type | Default | What it does |
|---|---|---|---|
| `value` | `ClosedFloatingPointRange<Float>` | required | The lowest and the highest value that are chosen. |
| `onValueChange` | `(ClosedFloatingPointRange<Float>) -> Unit` | required | Gets both values while a finger moves. |
| `label` | `String` | required | The name above or beside it, which TalkBack reads. |
| `modifier` | `Modifier` | `Modifier` | Size, place and semantics from the outside. |
| `range` | `ClosedFloatingPointRange<Float>` | `0f..1f` | The lowest and the highest value there are. |
| `steps` | `Int` | `0` | How many stops lie between the two ends; 0 for none. |
| `format` | `(Float) -> String` | `{ percentOf(it, range) }` | Writes a value beside the label; a percentage of the range by default. |
| `onDone` | `(() -> Unit)?` | `null` | Runs when the finger lifts. |
| `hint` | `String?` | `null` | A muted line below it that helps to fill it in. |
| `enabled` | `Boolean` | `true` | Off when false: faded, and it takes no taps. |
