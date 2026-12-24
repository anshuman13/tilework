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

## States

The box also says when a drop has a folder or too many files.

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

- A button, to open a file as a page

## Do and don't

- Do say in `help` which files fit, and how large.
- Do check each file in `on_pick`. Any file can be chosen.

## Keyboard

Tab reaches the box, and Enter opens the system's dialog.

## API

<details>
<summary>API</summary>

<!-- api -->
| Name | What it does |
| --- | --- |
| `FilePicker` | Takes files from a drop or from the system's dialog, and hands their paths to `on_pick`. The app reads the files and shows which ones it has. The box says when a part of a drop was left out. |
| `FilePicker::new(id, label)` | Takes one file. The label says what for, and that it can be dropped. |
| `.help(text)` | A muted line under the label, such as which files fit. An error or what a drop left out takes its place. |
| `.error(text)` | What is wrong, or `None`. It makes the frame red. |
| `.many()` | Takes several at once. |
| `.folders()` | Takes folders, and no files. |
| `.disabled(disabled)` | Cannot be used now. |
| `.on_pick(pick)` | Gets the paths. Check what kind of files they are: a drop can be anything. |
<!-- end -->

</details>
