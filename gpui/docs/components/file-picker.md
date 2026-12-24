---
title: File picker
group: Fields
summary: Takes files from a drop or from the system's dialog.
names: [FilePicker]
also: [file upload, dropzone, file input, attachment]
related: [text-field, tag, progress]
since: 0.2.0
---

## Example

![A dashed box that says Choose tickets or drop them here, with a line under it about the kind of file](images/file-picker-example-light.png)

<details>
<summary>Code</summary>

<!-- code: example -->
```rust
FilePicker::new("tickets", "Choose tickets or drop them here")
    .help("PDF, up to 10 MB each")
    .many()
    .on_pick(|paths, _, _| println!("{} files", paths.len()))
```
<!-- end -->

</details>

## Variants

### With files

The box does not keep the files. Show them under it, each with a way to remove it.

![The dashed box, and under it Train to Oslo.pdf and Opera.pdf, each with its size and a cross](images/file-picker-chosen-light.png)

<details>
<summary>Code</summary>

<!-- code: chosen -->
```rust
let picker = FilePicker::new("more", "Choose more tickets or drop them here")
    .help("PDF, up to 10 MB each")
    .many();
let files = [("Train to Oslo.pdf", "1.2 MB"), ("Opera.pdf", "840 kB")].map(|(name, size)| {
    kit::still_row(name)
        .child(file_icon::icon(name, false, false))
        .child(kit::lines(name, None, &c))
        .child(kit::meta(size, c.fg_muted))
        .child(IconButton::new(name, format!("Remove {name}"), "close"))
        .into_any_element()
});
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_12)
    .child(picker)
    .child(kit::list(files.into(), kit::ROW_PAD, &c))
```
<!-- end -->

</details>

## States

### Wrong and disabled

Say what is wrong with the file with `error`. The box says by itself when a drop has a folder or too many files.

![A box with an error mark and the reason in red, and a faded one](images/file-picker-states-light.png)

<details>
<summary>Code</summary>

<!-- code: states -->
```rust
div()
    .flex()
    .flex_col()
    .gap(tokens::SPACE_16)
    .child(FilePicker::new("wrong", "Choose a ticket or drop it here").error(Some("tickets.zip is not a PDF")))
    .child(
        FilePicker::new("off", "Choose a ticket or drop it here")
            .help("Book the trip first")
            .disabled(true),
    )
```
<!-- end -->

</details>

## When to use

- To add files to something, such as tickets to a trip

## When not to use

- To open a file as a page, use a [button](button.md).

## Do and don't

- Do say in `help` which files fit, and how large.
- Do check each file in `on_pick`. Any file can be chosen.
- Don't take away the files that fit when one does not.

## Keyboard

| Key | What it does |
| --- | --- |
| <kbd>Tab</kbd> | Moves to the box. |
| <kbd>Enter</kbd> | Opens the system's dialog. |

## Accessibility

People who cannot drag a file press the box, so say both in the label.

## API

<details>
<summary>API</summary>

<!-- api -->
### FilePicker

Takes files from a drop or from the system's dialog, and hands their paths to `on_pick`. The app reads the files and shows which ones it has. The box says when a part of a drop was left out.

| Name | What it does |
| --- | --- |
| `FilePicker::new(id, label)` | Takes one file. The label says what for, and that it can be dropped. |
| `.help(text)` | A muted line under the label, such as which files fit. An error or what a drop left out takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.many()` | Takes several at once. |
| `.folders()` | Takes folders, and no files. |
| `.disabled(disabled)` | Cannot be used now. |
| `.on_pick(pick)` | Gets the paths. Check what kind of files they are: a drop can be anything. |
<!-- end -->

</details>
