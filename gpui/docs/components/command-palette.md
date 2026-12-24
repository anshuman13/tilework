---
title: Command palette
group: Over the page
summary: Finds and runs any command of the app by typing a part of its name.
names: [CommandPalette, Command]
also: [command menu, spotlight, quick open, launcher]
related: [menu, combobox, keyboard-hint]
since: 0.2.0
---

## Example

![The palette over the page with New trip and its key, Export as PDF, and Map to go to](images/command-palette-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
struct Trips {
    finds: bool,
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = cx.listener(|trips, _, _, cx| {
            trips.finds = true;
            cx.notify();
        });
        let trips = cx.entity();
        let palette = self.finds.then(|| {
            CommandPalette::new("commands", move |_, cx| {
                trips.update(cx, |trips, cx| {
                    trips.finds = false;
                    cx.notify();
                })
            })
            .command(
                Command::new("New trip", "add", |_, _| println!("new"))
                    .group("Trips")
                    .keys("secondary-n"),
            )
            .command(
                Command::new("Export as PDF", "file", |_, _| println!("export"))
                    .group("Trips")
                    .words(["print"]),
            )
            .command(Command::new("Map", "globe", |_, _| println!("map")).group("Go to"))
        });
        div()
            .child(Button::new("find", "Find a command").on_click(open))
            .children(palette)
    }
}
```
<!-- end -->

</details>

## States

### While typing

The list shows what fits, also by the other names a command has in `words`.

![The letters pri in the field, and under it Export as PDF, which has the other name print](images/command-palette-typed-light.png)

### Nothing found

When no command fits, it says so in place of the list.

![The word ferry in the field, and under it a line that nothing was found](images/command-palette-nothing-light.png)

## When to use

- In an app with more commands than its pages can show

## When not to use

- For a value in a form, use a [combobox](combobox.md).
- For the actions of one page or row, use a [menu](menu.md).

## Do and don't

- Do give `words` for other names, such as "print".
- Don't list a command that can't run now.
- Don't make it the only way to do something.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>⌘</kbd> <kbd>K</kbd> | Opens it, once you bind it. |
| <kbd>↑</kbd>, <kbd>↓</kbd> | Moves in the list. |
| <kbd>Enter</kbd> | Runs the command. |
| <kbd>Escape</kbd> | Clears the field, and then closes it. |
| <kbd>Tab</kbd> | Stays inside. |

## Accessibility

The focus goes back to where it was when it closes.

## API

<details>
<summary>API</summary>

<!-- api -->
### CommandPalette

Finds and runs any command of the app by typing a part of its name. Draw it with `children` for as long as it is open: it takes the focus, keeps Tab inside, gives the focus back when it is gone, and starts empty each time. In a low window its list is shorter and scrolls.

| Name | What it does |
| --- | --- |
| `CommandPalette::new(id, close)` | An empty palette. `close` runs when the user leaves it or picks a command: stop drawing it then. |
| `.placeholder(text)` | What the field says before anything is typed. |
| `.command(command)` | One more command. |
| `.commands(commands)` | Several more commands. |

### Command

Something to do or to go to, in a `CommandPalette`.

| Name | What it does |
| --- | --- |
| `Command::new(label, icon, act)` | A command with a codicon, or none when `icon` is empty. `act` runs after the palette is closed. |
| `.group(group)` | The heading above it. Commands of one group are listed together, where the first of them is. |
| `.keys(keys)` | The keys that do the same, such as "secondary-n", as `kbd` takes them. Bind them in the app. |
| `.words(words)` | Other words people look for it with. |
<!-- end -->

</details>
