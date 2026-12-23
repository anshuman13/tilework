---
title: Command palette
group: Over the page
summary: Finds and runs any command of the app by typing a part of its name.
names: [CommandPalette, Command]
related: [menu, combobox, keyboard-hint]
since: 0.2.0
---

## When to use

- In an app with more commands than its pages can show.
- To go to a page, a document or a setting without the pointer. The usual keys are ⌘K or ⇧⌘P.

## When not to use

- As the only way to do something. Each command also has a button or a menu item.
- To pick a value in a form. That is a combobox.

## Example

![The palette over the page with New trip, Export as PDF, two pages to go to and Settings, some with their keys](images/command-palette-example-light.png)

<!-- code: example -->
```rust
#[derive(Default)]
struct Trips {
    finds: bool,
    did: SharedString,
}

impl Trips {
    fn finds(&mut self, finds: bool, cx: &mut Context<Self>) {
        self.finds = finds;
        cx.notify();
    }
}

impl Render for Trips {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = Button::new("find", "Find a command").on_click(cx.listener(|trips, _, _, cx| trips.finds(true, cx)));
        let trips = cx.entity();
        let palette = self.finds.then(|| {
            let command = |label: &'static str, icon: &'static str| {
                let trips = trips.clone();
                Command::new(label, icon, move |_, cx| {
                    trips.update(cx, |trips, cx| {
                        trips.did = label.into();
                        cx.notify();
                    });
                })
            };
            let close = trips.clone();
            CommandPalette::new("commands", move |_, cx| {
                close.update(cx, |trips, cx| trips.finds(false, cx))
            })
            .command(command("New trip", "add").group("Trips").keys("secondary-n"))
            .command(command("Export as PDF", "file").group("Trips").words(["print", "save"]))
            .command(command("Go to Map", "globe").group("Go to").keys("secondary-2"))
            .command(command("Go to Bills", "credit-card").group("Go to").keys("secondary-3"))
            .command(command("Settings", "settings-gear").group("App").keys("secondary-,"))
        });
        div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_12)
            .child(open)
            .child(self.did.clone())
            .children(palette)
    }
}
```
<!-- end -->

## Do and don't

- Do start with a verb: Export as PDF.
- Do show the keys of a command. That is how people learn them.
- Do give `words` for other names people know, such as print for Export as PDF.
- Don't list a command that can't run now.
- Don't delete anything from here without a confirm dialog.

## Accessibility

- The field has the focus as it opens. It goes back to where it was when the palette closes.
- The arrow keys move over the commands while you type, Enter runs one and Escape closes.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `CommandPalette` | Finds and runs any command of the app by typing a part of its name. Draw it with `children` for as long as it is open: it takes the focus, gives it back when it is gone, and starts empty each time. |
| `CommandPalette::new(id, close)` | An empty palette. `close` runs when the user leaves it or picks a command: stop drawing it then. |
| `.placeholder(text)` | What the field says before anything is typed. |
| `.command(command)` | One more command. |
| `.commands(commands)` | Several more commands. |
| `Command` | Something to do or to go to, in a `CommandPalette`. |
| `Command::new(label, icon, act)` | A command with a codicon, or none when `icon` is empty. `act` runs after the palette is closed. |
| `.group(group)` | The heading it stands under. Commands of one group stand together, where the first of them is. |
| `.keys(keys)` | The keys that do the same, such as "secondary-n", as `kbd` takes them. Bind them in the app. |
| `.words(words)` | Other words people look for it with. |
<!-- end -->
