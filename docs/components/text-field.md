---
title: Text field
group: Fields
summary: Takes one line of text, with its label above and its help or error below.
names: [Field, kit::field]
related: [button, dialog]
since: 0.1.0
---

## When to use

- For a short text the user makes up, such as a name, a title or an address.
- For a password, with a state that is `masked`.

## When not to use

- For more than one line, use a text area.
- For an amount, use a number field, which has buttons for one more and one less.
- To choose from a list, use a select, or a combobox when the list is long.
- To search a page, use a search field.

## Example

![A field called Name with a red star, the grey example text Weekend in Oslo, a line of help, and a Save button](images/text-field-example-light.png)

Your view keeps the text in an `InputState` from gpui-kit and listens to its events. The field draws the label and the error.

<!-- code: example -->
```rust
struct Form {
    name: Entity<InputState>,
    wrong: bool,
}

impl Form {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("Weekend in Oslo"));
        // The error goes while the user corrects it.
        cx.subscribe(&name, |form, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                form.wrong = false;
                cx.notify();
            }
        })
        .detach();
        Self { name, wrong: false }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        self.wrong = self.name.read(cx).value().is_empty();
        cx.notify();
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = Field::text("Name", &self.name)
            .required()
            .help("Shown in the list of trips")
            .error(self.wrong.then_some("Give the trip a name"));
        let save = Button::new("save", "Save")
            .primary()
            .on_click(cx.listener(|form, _, _, cx| form.save(cx)));
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(name)
            .child(div().flex().child(save))
    }
}
```
<!-- end -->

## Variants

An icon before the text says what belongs there. A unit after it saves the user from typing it.

![A Website field that starts with a globe, and a Weight field that ends in kg](images/text-field-parts-light.png)

<!-- code: parts -->
```rust
let globe = kit::icon("globe", tokens::ICON, c.fg_muted);
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(Field::text("Website", &site).prefix(globe))
    .child(Field::text("Weight", &weight).suffix("kg"))
```
<!-- end -->

`kit::field` is only the frame, for a control of your own. It has no label, so name the control yourself.

## States

![Three fields: Name with help under it, Email with a red border and an error, and Kind faded](images/text-field-states-light.png)

- **Focus** draws the border in the focus colour. A click on the label focuses the field too.
- **Required** puts a red star after the label.
- **Error** makes the border red and takes the place of the help. It comes with an icon, so it does not depend on colour.
- **Disabled** fades the frame and the text. Where the value still matters, show it as plain text.

## Do and don't

- Do give every field a label. An example in the field goes away when the user types.
- Do check when the user saves, and clear the error while they correct it.
- Do say how to put it right: "Give the trip a name".
- Do keep what was typed when saving fails.
- Don't mark fields as optional and required in the same form. Mark the smaller group.

## Accessibility

- A screen reader says the label, and "required" after it when it is.
- An error is read out when it appears.
- `label_hidden` takes the label off the screen but still reads it out. Use it only where the page already says what the field is.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `Field` | A form control with its label, help and error. Make the state with gpui-kit (`InputState`, `SelectState`, ...), keep it in your view, and listen to its events there. |
| `Field::new(label, control)` | Any other control under a label, such as `Choices` or a row of `Checkbox`es. It shows by itself that it is disabled. |
| `Field::text(label, state)` | A line of text. A state that is `masked` makes it a password field. |
| `Field::area(label, state)` | Text over more lines. The state says how many it shows, with `rows` or `auto_grow`. |
| `Field::number(label, state)` | A number with a button to make it smaller and one to make it larger. The state holds its step and its ends. |
| `Field::code(label, state)` | A code of a few signs, each in its own box. |
| `Field::select(label, state)` | One of a list that opens under the field. A state that is `searchable` has a search field in the list. |
| `Field::combobox(label, state)` | One or several of a long list, found by typing. |
| `Field::date(label, state)` | A day, or a period with `DatePickerState::range`, from a calendar that opens under the field. |
| `Field::slider(label, state)` | A number between two ends, or two of them, by dragging or with the arrow keys. `number_text` writes it. |
| `.label_hidden()` | Leaves the label to the screen reader, where the page says already what the field is. |
| `.help(text)` | A muted line under the field. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.required()` | Must be filled in. |
| `.disabled(disabled)` | Cannot be changed now. |
| `.placeholder(text)` | What a select, combobox or date shows without a choice. Text fields have it in their state. |
| `.prefix(el)` | Something before the text of a text or number field, such as an icon. |
| `.suffix(el)` | Something after the text of a text or number field, such as "kg". |
| `kit::field(c)` | A rounded field around an input, as the search boxes use. |
<!-- end -->
