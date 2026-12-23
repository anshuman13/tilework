---
title: Saving
group: Patterns
summary: Decides whether a change works at once or waits for Save.
related: [button, switch, dialog, note, changed-elsewhere]
since: 0.2.0
---

## When to use

| The change | How it is saved |
| --- | --- |
| Stands on its own and is easy to turn back | at once |
| Is one of several that belong together | with Save |
| Costs money, or other people see it | with Save, or a button that says what happens |
| Is a long text | by itself as the user types, with a line that says when |

Take one way for the whole page. A page where some things save at once and others wait makes people lose work.

## How it works

### With Save

![A card with the field Name, and at its foot Not saved yet, with Discard and a filled Save](images/saving-form-light.png)

<!-- code: form -->
```rust
struct Profile {
    name: Entity<InputState>,
    saved: SharedString,
}

impl Profile {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let saved = SharedString::from("Kim");
        let name = cx.new(|cx| InputState::new(window, cx).default_value(saved.clone()));
        cx.subscribe(&name, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { name, saved }
    }
}

impl Render for Profile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let changed = self.name.read(cx).value() != self.saved;
        let drop = cx.listener(|profile, _: &ClickEvent, window, cx| {
            let saved = profile.saved.clone();
            profile.name.update(cx, |name, cx| name.set_value(saved, window, cx));
            cx.notify();
        });
        let save = cx.listener(|profile, _: &ClickEvent, _, cx| {
            profile.saved = profile.name.read(cx).value();
            cx.notify();
        });
        // The bar is there only while there is something to save.
        let bar = changed.then(|| {
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .p(tokens::SPACE_12)
                .border_t_1()
                .border_color(c.border)
                .child(div().flex_1().text_color(c.fg_muted).child("Not saved yet"))
                .child(Button::new("drop", "Discard").quiet().on_click(drop))
                .child(Button::new("save", "Save").primary().on_click(save))
        });
        kit::card(&c)
            .child(div().p(tokens::SPACE_16).child(Field::text("Name", &self.name)))
            .children(bar)
    }
}
```
<!-- end -->

The bar shows as soon as something differs from what is saved. Discard brings the old values back. While it saves, set `loading`
on the button and change its text to "Saving…". When that is done the bar goes, which says enough; add no message.

### At once

![A card with two switches. The day before a trip is on, When a price changes is off](images/saving-at-once-light.png)

<!-- code: at-once -->
```rust
struct Reminders {
    on: [bool; 2],
}

impl Render for Reminders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::of(cx).c;
        let names = ["The day before a trip", "When a price changes"];
        let rows = names.into_iter().enumerate().map(|(i, name)| {
            let set = cx.listener(move |reminders, on, _, cx| {
                // Save here, and set it back with a toast when that fails.
                reminders.on[i] = *on;
                cx.notify();
            });
            kit::still_row(name)
                .child(div().flex_1().child(Switch::new(name, name, self.on[i]).on_change(set)))
                .into_any_element()
        });
        kit::group(
            kit::section("Remind me", &c),
            kit::list(rows.collect(), kit::ROW_PAD, &c),
        )
    }
}
```
<!-- end -->

Show the new state in the same moment and save behind it. If saving fails, set it back and say so in a toast with Retry.

### The word on the button

- "Save" for changes to something that is there.
- "Save trip" or "Add trip" for something new.
- "Apply" for what changes the view and is not kept, such as filters.
- Say what happens when it is more than saving: "Send", "Book", "Publish".

### Leaving with changes

Keep the changes as a draft if you can. If you cannot, ask with `kit::dialog`: "Leave without saving?", with "Discard changes" on
the button.

### Changed somewhere else

When the same text was changed on another device, show `kit::changed` under the field. Never let the last one win in silence.

## Do and don't

- Do make Save the one `primary` button of the page.
- Do save with ⌘S or Ctrl+S too, on a page people edit a lot.
- Don't put an icon in Save. The word is enough.
- Don't make Save green. Green says that something went well, and nothing has happened yet.
- Don't say "Saved" in a dialog that has to be closed.

## Accessibility

- The bar comes after the fields, so Tab reaches Save from the last one.
- Leave the focus where it was after saving.
