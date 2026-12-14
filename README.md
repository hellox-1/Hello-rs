# Hello-rs

A lightweight desktop text editor written in Rust, with a dark interface
inspired by modern code editors.

## Run

```sh
cargo run -- [file]
```

The application opens in a window titled **Hello-rs**. Open a file from the
toolbar or pass its path when launching. Use the toolbar or keyboard shortcuts:

- `Ctrl+O`: Open
- `Ctrl+S`: Save
- `Ctrl+Shift+S`: Save As
- `Ctrl+N`: New file

The editor prompts before discarding unsaved changes.

## Updates

Hello-rs checks the project's GitHub Releases when it starts. If a newer
version is available, the editor shows a notice with a link to that release.
You can also check manually using **Check for updates**. Updates are not
installed automatically; download and run the release installer for your
operating system.