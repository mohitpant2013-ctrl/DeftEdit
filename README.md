# DeftEdit

A lightweight, offline-first native desktop text editor built with Rust and Slint.

## Current status

The first desktop-editor UI upgrade is in progress. The current branch includes:

- OLED-inspired dark application layout
- File, Edit, Selection, Find, View, Goto, Tools, Project, Preferences, and Help menu headings
- Hover-highlighted menu tabs, dropdown entries, and toolbar actions
- Compact New / Open / Save toolbar
- Current-file path shown as subdued text instead of an editable path box
- Tab strip with an unsaved-change indicator
- Native open and Save As dialogs through rfd
- Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+F, and Ctrl+H handling while the editor has focus
- New, open, save, and save-as file workflows
- Dirty-state tracking and save-state indicator
- Line-number gutter
- Status bar with encoding, tab-size, and language selector
- Adjustable editor font size
- Word-wrap toggle state
- Find and replace panels (UI foundation; editor selection/replacement engine still pending)
- Undo/redo menu and toolbar affordances (full menu wiring still pending)
- Menu entries for common editing and file operations
- Native folder picker and lightweight folder explorer sidebar
- Ctrl+B explorer visibility toggle
- Toggleable line-number gutter
- Reopen most recently opened/saved file during the current session
- Automatic language label detection from common file extensions
- Local-only runtime; no network calls

The editor still uses Slint's standard TextEdit. A dedicated text engine is needed for reliable cursor/line-column reporting, syntax highlighting, multi-cursor editing, robust find/replace, and multi-tab document management. Those are not claimed as complete yet.

## Open-source references

The feature direction is informed by MIT-licensed projects such as [micro](https://github.com/micro-editor/micro) and [Lux Edit](https://github.com/lcajigasm/lux-edit). DeftEdit's current implementation is written for its own Rust + Slint architecture; no source files from those projects have been copied into this repository.

When incorporating third-party code in the future, preserve its required license and copyright notices in the repository.

## Requirements

- Rust stable toolchain
- Windows 10 x64 (initial target)

## Build and run

    cargo run

Release build:

    cargo build --release

## Offline behavior

The application itself makes no network requests. Cargo needs network access the first time to download dependencies unless they are already cached. Once dependencies are cached, builds can use:

    cargo build --offline

## Project layout

    DeftEdit/
    ├── Cargo.toml
    ├── build.rs
    ├── src/main.rs
    └── ui/main.slint

## Licensing

The project license will be selected before the first public release. Third-party dependency licenses must be reviewed separately.


## Added editing utilities

The Format menu now provides 25 whole-document operations: trim leading/trailing whitespace, trim document, remove/collapse blank lines, remove duplicate lines, sort ascending/descending/case-insensitive, reverse lines, upper/lower/toggle case, convert tabs and spaces, indent/unindent, join lines, add/remove final newline, duplicate document, number lines, remove trailing blank lines, ensure a final blank line, and deduplicate+sort. Tools also includes document statistics (lines, words, characters, bytes) and clear-document.


## Additional text transformation batch

The Case, Lines, and Whitespace menus add 30 more local text operations: title/sentence case, snake/kebab/camel/Pascal/constant naming conversion, word sorting/reversal/deduplication, line-length sorting, first/last line duplication/removal, adjacent-line swapping, line prefixes/suffix punctuation, tab expansion, whitespace removal, delimiter conversion, quote wrapping/stripping, and bracket removal. These transformations operate on the full current document.


## Developer tools and offline snippet packs

- 50+ additional text utilities are exposed through the More 1 and More 2 menus, including line filtering/deduplication, comment stripping, Markdown list formatting, quote conversion, whitespace cleanup, text encoding conversions, character/word statistics, and text wrapping.
- Dedicated Python, Java, C, Rust, and Shell menus provide reusable starter snippets.
- Each language menu includes a keyword catalog action. Selecting it appends the language's keyword list to the current document; it does not replace existing content.
- Snippet templates append to the current document. They are starter templates, not a full language server or context-aware completion engine.
- All snippet and keyword data is bundled locally; no runtime network access is used.
