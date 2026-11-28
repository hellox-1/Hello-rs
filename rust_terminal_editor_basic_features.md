# Rust Terminal Editor --- Basic Feature Roadmap

> **Goal:** Build a usable, keyboard-driven text editor that runs
> entirely in the terminal.
>
> **Scope:** This document covers the first implementation phase only.
> Focus on reliable editing before adding language intelligence, Git,
> debugging, plugins, or AI.

## 1. Minimum viable editor

The first release should let a user open a text file, move around, edit
its contents, and save the result without losing data.

### 1.1 Terminal lifecycle

-   [ ] Enter terminal raw mode when the editor starts.
-   [ ] Switch to an alternate screen if supported.
-   [ ] Read keyboard events.
-   [ ] Handle terminal resize events.
-   [ ] Restore terminal state on normal exit.
-   [ ] Restore terminal state after errors or panics.
-   [ ] Show a useful error if the terminal is unsupported.

**Done when:** Opening and closing the editor never leaves the user's
terminal in raw mode or with a broken display.

### 1.2 Open and save files

-   [ ] Open a file passed as a command-line argument.
-   [ ] Start with an empty buffer when no file is supplied.
-   [ ] Display the current file name.
-   [ ] Save with `Ctrl+S`.
-   [ ] Support Save As.
-   [ ] Create a new file if the target path does not exist.
-   [ ] Show clear errors for permission and filesystem failures.
-   [ ] Warn before discarding unsaved changes.
-   [ ] Track whether the buffer has unsaved modifications.

**Done when:** A user can create, edit, save, close, and reopen a text
file with its contents intact.

### 1.3 Text buffer

-   [ ] Store text as lines or use a suitable text-buffer data
    structure.
-   [ ] Insert characters at the cursor.
-   [ ] Delete characters before and after the cursor.
-   [ ] Insert and delete lines.
-   [ ] Handle empty files and empty lines.
-   [ ] Support UTF-8 text without corrupting multi-byte characters.
-   [ ] Keep cursor positions valid after every edit.
-   [ ] Track buffer modifications.

**Implementation note:** Consider `ropey` for a scalable text buffer.
Avoid treating a UTF-8 byte offset as a character index.

### 1.4 Cursor and navigation

-   [ ] Move left, right, up, and down.
-   [ ] Move to the start and end of a line.
-   [ ] Move to the first and last line of the file.
-   [ ] Support Home and End keys.
-   [ ] Support Page Up and Page Down.
-   [ ] Keep the cursor visible while scrolling.
-   [ ] Handle short lines when moving vertically.
-   [ ] Display the current line and column.

**Done when:** The cursor can navigate the entire document without going
outside valid text positions.

### 1.5 Basic editing

-   [ ] Insert normal text.
-   [ ] Insert a newline with Enter.
-   [ ] Delete with Backspace and Delete.
-   [ ] Support Tab insertion.
-   [ ] Support configurable tab width.
-   [ ] Cut, copy, and paste selected text (after selection is
    implemented).
-   [ ] Support undo and redo.
-   [ ] Provide a clear unsaved-change indicator.

### 1.6 Basic selection

-   [ ] Select text using keyboard shortcuts.
-   [ ] Select a range across multiple lines.
-   [ ] Extend and shrink the selection.
-   [ ] Delete selected text.
-   [ ] Copy and cut selected text.
-   [ ] Replace selected text when typing.

### 1.7 Basic terminal interface

-   [ ] Main text editing area.
-   [ ] Line-number gutter.
-   [ ] Status bar.
-   [ ] Current file name in the interface.
-   [ ] Cursor line and column in the status bar.
-   [ ] Modified/unsaved indicator.
-   [ ] Simple message area for errors and status messages.
-   [ ] Scroll the document when it exceeds the terminal height.
-   [ ] Redraw correctly after terminal resize.
-   [ ] Handle terminals with small dimensions.

### 1.8 Basic search

-   [ ] Open a search prompt with `Ctrl+F`.
-   [ ] Find the next occurrence.
-   [ ] Find the previous occurrence.
-   [ ] Highlight the current match.
-   [ ] Show a message when no match is found.
-   [ ] Support case-sensitive search initially.
-   [ ] Add replace after basic search is reliable.

### 1.9 Command-line interface

-   [ ] Launch the editor with no arguments.
-   [ ] Open a file: `rune file.txt`.
-   [ ] Open a file at a line: `rune file.txt:25`.
-   [ ] Display help with `--help`.
-   [ ] Display version with `--version`.
-   [ ] Return a non-zero exit code when startup fails.

Replace `rune` with the final name of your editor.

## 2. Suggested keyboard shortcuts

Keep the first shortcut set small and consistent. Make it configurable
later.

  Shortcut                Action
  ----------------------- ---------------------------
  Arrow keys              Move cursor
  `Home` / `End`          Start / end of line
  `PageUp` / `PageDown`   Scroll by page
  `Enter`                 Insert newline
  `Backspace`             Delete previous character
  `Delete`                Delete next character
  `Ctrl+S`                Save
  `Ctrl+O`                Open file
  `Ctrl+F`                Search
  `Ctrl+Z`                Undo
  `Ctrl+Y`                Redo
  `Ctrl+A`                Select all
  `Ctrl+C`                Copy selection
  `Ctrl+X`                Cut selection
  `Ctrl+V`                Paste
  `Ctrl+Q`                Quit

Terminal emulators can interpret some key combinations differently. Test
shortcuts on the terminals you intend to support.

## 3. Suggested Rust dependencies

Start with a small dependency set. Add libraries only when a feature
needs them.

  Crate             Purpose
  ----------------- --------------------------------------------------------
  `ratatui`         Terminal UI rendering
  `crossterm`       Terminal events, raw mode, cursor and screen control
  `clap`            Command-line argument parsing
  `ropey`           Text buffer and efficient editing of larger files
  `thiserror`       Structured errors
  `anyhow`          Application-level error reporting
  `unicode-width`   Correct terminal display width for Unicode text
  `arboard`         System clipboard support (optional for the first pass)

Use `cargo add <crate>` to add dependencies as needed. Check current
crate documentation and compatibility before choosing versions.

## 4. Recommended implementation order

Build and test one layer at a time.

1.  **Terminal shell:** initialize the terminal, read events, draw a
    basic screen, and restore terminal state.
2.  **Static editor view:** render a sample document with line numbers
    and a status bar.
3.  **Text buffer:** implement insertion, deletion, newline handling,
    and valid cursor positions.
4.  **Navigation:** connect keyboard events to cursor movement and
    scrolling.
5.  **File I/O:** open, save, Save As, and handle filesystem errors.
6.  **Editing workflow:** add selection, clipboard, undo, and redo.
7.  **Search:** add find-next and find-previous.
8.  **CLI polish:** add file arguments, line-number opening, help, and
    version output.
9.  **Testing:** test editing, saving, Unicode, resizing, and error
    paths.

## 5. First-release acceptance checklist

The basic editor is ready when all of these work:

-   [ ] `rune` starts in the terminal.
-   [ ] `rune notes.txt` opens the requested file.
-   [ ] A new file can be created and saved.
-   [ ] Text can be inserted, deleted, and edited.
-   [ ] Cursor navigation works across lines.
-   [ ] Long files scroll correctly.
-   [ ] Unicode text is not corrupted.
-   [ ] Undo and redo work.
-   [ ] Search finds text in the current file.
-   [ ] Unsaved changes are not silently discarded.
-   [ ] Terminal resize does not break the interface.
-   [ ] Exiting restores the terminal correctly.
-   [ ] File errors are reported without crashing the editor.

## 6. Keep these out of the first phase

Do not start with these. Add them after the basic editor is stable.

-   Syntax highlighting and Tree-sitter
-   LSP and autocomplete
-   Git integration
-   Integrated terminal and task runner
-   Debugging / DAP
-   Plugin system
-   AI features
-   Multi-file tabs and complex split layouts
-   Remote development and collaboration
-   Advanced refactoring and code intelligence

## 7. Suggested initial project structure

Keep the first version simple. Split into more crates only when the
boundaries become clear.

``` text
rune/
├── Cargo.toml
├── src/
│   ├── main.rs          # CLI entry point and startup
│   ├── app.rs           # Application state and event loop
│   ├── terminal.rs      # Terminal setup and cleanup
│   ├── editor.rs        # Editor state and editing operations
│   ├── buffer.rs        # Text buffer
│   ├── cursor.rs        # Cursor position and movement
│   ├── input.rs         # Keyboard event handling
│   ├── ui.rs            # Rendering and layout
│   ├── file_io.rs       # Opening and saving files
│   ├── search.rs        # Basic search
│   └── error.rs         # Error types and reporting
└── tests/
    ├── buffer_tests.rs
    ├── cursor_tests.rs
    └── file_io_tests.rs
```

## 8. Engineering principles

-   Keep the text buffer independent from the TUI.
-   Keep rendering separate from editing logic.
-   Represent cursor positions consistently and validate them after
    edits.
-   Handle UTF-8 and terminal display width deliberately.
-   Do not block the event loop with slow filesystem or search
    operations.
-   Test buffer operations independently of the terminal.
-   Restore terminal state on every exit path.
-   Prefer small, working increments over implementing many features at
    once.

------------------------------------------------------------------------

**First milestone target:** A reliable single-file terminal editor with
text insertion/deletion, cursor navigation, scrolling, open/save,
undo/redo, basic search, and safe terminal cleanup.
