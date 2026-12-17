# DeftEdit

A lightweight, offline-first native code editor built with Rust and Slint.

## Current status

M2 editor foundation in progress:
- Native desktop UI using Slint's software renderer
- Open and save UTF-8 text files using a manually entered path
- Basic status messages
- Initial line-number gutter that updates as text changes

The current gutter is a first implementation and does not yet synchronize its scroll position with the editor. Syntax highlighting, tabs, snippets, native file dialogs, and a dedicated text engine remain planned.

## Requirements

- Rust stable toolchain
- Windows 10 x64 (initial target)

## Build and run

```powershell
cargo run
```

Release build:

```powershell
cargo build --release
```

## Offline behavior

The application itself makes no network requests. Cargo needs network access the first
time to download dependencies unless they are already cached. Once dependencies are
cached, builds can use:

```powershell
cargo build --offline
```

## Project layout

```text
DeftEdit/
├── Cargo.toml
├── build.rs
├── src/main.rs
└── ui/main.slint
```

## License

A project license will be selected before the first public release. Third-party
dependency licenses must be reviewed separately.
