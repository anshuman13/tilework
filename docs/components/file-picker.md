---
title: File picker
group: Fields
summary: Takes files from a drop or from the system's dialog.
names: [FilePicker]
related: [text-field, tag, progress]
since: 0.2.0
---

## When to use

- To add files to something, such as tickets to a trip.

## When not to use

- To open a file as a page, use a button.

## Example

![A dashed box that says Choose tickets or drop them here, with a line under it about the kind of file](images/file-picker-example-light.png)

The picker hands over the paths. The app shows the files, here as tags.

<!-- code: example -->
```rust
struct Booking {
    tickets: Vec<PathBuf>,
}

impl Render for Booking {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let booking = cx.entity();
        let names = self.tickets.iter().filter_map(|path| path.file_name());
        let tags = names.enumerate().map(|(i, name)| {
            let take = cx.listener(move |booking, _, _, cx| {
                booking.tickets.remove(i);
                cx.notify();
            });
            Tag::new(i, name.to_string_lossy().into_owned()).on_remove(take)
        });
        let tags = div().flex().flex_wrap().gap(tokens::SPACE_8).children(tags);
        let picker = FilePicker::new("tickets", "Choose tickets or drop them here")
            .help("PDF, up to 10 MB each")
            .many()
            .on_pick(move |paths, _, cx| {
                booking.update(cx, |booking, cx| {
                    booking.tickets.extend_from_slice(paths);
                    cx.notify();
                });
            });
        div().flex().flex_col().gap(tokens::SPACE_12).child(picker).child(tags)
    }
}
```
<!-- end -->

## States

![A box for a folder, one with an error in red, and a faded one](images/file-picker-states-light.png)

- **Drop** fills the box while files are over it.
- **Error** takes the place of the help.
- **Disabled** takes no drop and no click.

## Do and don't

- Do say in `help` which files fit, and how large.
- Do check each file in `on_pick`.

## Accessibility

- Tab reaches the box, and Enter opens the system's dialog.
- An error is read out when it appears.

## API

<!-- api -->
| Name | What it does |
| --- | --- |
| `FilePicker` | Takes files from a drop or from the system's dialog, and hands their paths to `on_pick`. The app reads the files and shows which ones it has. |
| `FilePicker::new(id, label)` | Takes one file. The label says what for, and that it can be dropped. |
| `.help(text)` | A muted line under the label, such as which files fit. An error takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.many()` | Takes several at once. |
| `.folders()` | Takes folders, and no files. |
| `.disabled(disabled)` | Cannot be used now. |
| `.on_pick(pick)` | Gets the paths. Check what kind of files they are: a drop can be anything. |
<!-- end -->
