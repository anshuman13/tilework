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

## Variants

### For what is picked

`about` says over the field what the commands act on. The palette is wider then, and the page behind it is not dimmed.

![2 trips in a small chip, a field, and three high commands with a box for each key](images/command-palette-about-light.png)

<details>
<summary>Code</summary>

<!-- code: about -->
```rust
struct Picked {
    acts: bool,
    trips: usize,
}

impl Render for Picked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let open = cx.listener(|picked, _, _, cx| {
            picked.acts = true;
            cx.notify();
        });
        let (close, none) = (cx.entity(), cx.entity());
        let palette = self.acts.then(|| {
            let palette = CommandPalette::new("actions", move |_, cx| {
                close.update(cx, |picked, cx| {
                    picked.acts = false;
                    cx.notify();
                })
            })
            .command(
                Command::new("Change state", "mark-half", |_, _| println!("state"))
                    .mark(c.mark_going)
                    .keys("s"),
            )
            .command(Command::new("Move to a folder", "folder", |_, _| println!("move")).keys("shift-m"))
            .command(Command::new("Delete", "trash", |_, _| println!("delete")).keys("secondary-backspace"));
            if self.trips == 0 {
                return palette;
            }
            palette.about(format!("{} trips", self.trips), move |_, cx| {
                none.update(cx, |picked, cx| {
                    picked.trips = 0;
                    cx.notify();
                })
            })
        });
        div()
            .child(Button::new("actions", "Actions").on_click(open))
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
| <kbd>Backspace</kbd> | In the empty field, takes away what the commands act on. |
| <kbd>Tab</kbd> | Stays inside. |

## Accessibility

The focus goes back to where it was when it closes.

## API

<details>
<summary>API</summary>

<!-- api -->
### CommandPalette

Finds and runs any command of the app by typing a part of its name. Draw it with `children` for as long as it is open: it takes the focus, keeps Tab inside, gives the focus back when it is gone, and starts empty each time. In a low window its list is shorter and scrolls. With `about` it is for the things that are picked.

| Name | What it does |
| --- | --- |
| `CommandPalette::new(id, close)` | An empty palette. `close` runs when the user leaves it or picks a command: stop drawing it then. |
| `.placeholder(text)` | What the field says before anything is typed. |
| `.about(text, remove)` | Says over the field what the commands act on, such as "2 trips", and makes the palette wider and its commands higher. `remove` runs when the user presses this text or Backspace in the empty field: draw the palette without it then, with the commands for no trips. |
| `.command(command)` | One more command. |
| `.commands(commands)` | Several more commands. |

### Command

Something to do or to go to, in a `CommandPalette`.

| Name | What it does |
| --- | --- |
| `Command::new(label, icon, act)` | A command with a codicon, or none when `icon` is empty. `act` runs after the palette is closed. |
| `.mark(color)` | Gives its icon a colour of its own, such as that of the state it sets. |
| `.group(group)` | The heading above it. Commands of one group are listed together, where the first of them is. |
| `.keys(keys)` | The keys that do the same, such as "secondary-n", as `kbd` takes them. Bind them in the app. |
| `.words(words)` | Other words people look for it with. |
<!-- end -->

</details>
