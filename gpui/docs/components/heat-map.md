---
title: Heat map
group: Content
summary: Shows many things at once, by their size and how they changed.
names: [chart::heat_map, chart::HeatMap, chart::HeatTile, chart::heat_legend]
also: [treemap, tree map]
related: [bars, charts, table]
since: 0.3.0
---

## Example

![Five tiles of different size in greens, reds and grey, under a legend from -2% to +2%](images/heat-map-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
let tiles = vec![
    HeatTile::new("beans", 40., "Runner beans").short("Beans").change(3.),
    HeatTile::new("kale", 25., "Kale").change(1.2),
    HeatTile::new("dill", 15., "Dill").change(0.),
    HeatTile::new("peas", 12., "Peas").change(-0.8),
    HeatTile::new("corn", 8., "Corn").change(-3.),
];
let map = chart::heat_map("harvest", "Harvest by plant", tiles).on_open(|key, _, _| println!("open {key}"));
kit::card(&c)
    .gap(tokens::SPACE_8)
    .p(tokens::SPACE_12)
    .child(chart::heat_legend(&c))
    .child(map)
```
<!-- end -->

</details>

## States

### With the pointer on it

A tooltip has the whole name, also for a tile that is too small for text.

![A tile that is a little lighter, with a tooltip](images/heat-map-pointed-light.png)

## When to use

- For twenty things or more, when their size matters
- To find what changed most

## When not to use

- For a few amounts, use [bars](bars.md).
- For exact numbers, use a [table](table.md).

## Do and don't

- Do put the legend with it.
- Do offer the same numbers as a table.
- Don't use it where most things have the same size.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the next tile, the largest first. |
| <kbd>Enter</kbd>, <kbd>Space</kbd> | Opens the tile. |

## Accessibility

A screen reader says the name and the change of each tile.

## API

<details>
<summary>API</summary>

<!-- api -->
### Functions

| Name | What it does |
| --- | --- |
| `chart::heat_map(id, label, tiles)` | A map of tiles over the width it gets: the size of a tile is its value and its colour the change. `label` is what a screen reader calls it. Put a `heat_legend` with it. |
| `chart::heat_legend(c)` | What the colours of a `heat_map` mean, from -2% to +2%. |

### chart::HeatMap

Tiles by size and change, made with `heat_map`.

| Name | What it does |
| --- | --- |
| `.on_open(open)` | Makes each tile a button. The function gets the key of the tile. |

### chart::HeatTile

One tile of a `heat_map`.

| Name | What it does |
| --- | --- |
| `chart::HeatTile::new(key, value, name)` | A tile as large as `value` is among the others, with its name on it. One of 0 or less is left out. The map gives `key` back when the tile is opened. |
| `.short(short)` | A shorter name for the tile itself. The tooltip and a screen reader have the whole one. |
| `.change(percent)` | The change in percent, which is the colour of the tile and the number under its name. |
<!-- end -->

</details>
