# Columbus Project Guidance

## Project Vision
- **Goal**: A minimal, powerful file explorer.
- **Core Principles**: Free, open-source, extendable, and blazing fast.

## Technology Stack
- **Backend/Logic**: Rust (Edition 2024)
- **UI Framework**: Slint (Declarative UI framework, v1.16.1)
- **Filesystem Traversal**: Standard library `std::fs`. *(Note: Consider introducing the `walkdir` crate later on for recursive directory operations like searching)*

## Project Structure
- `src/main.rs`: Core Rust application logic. Manages directory reading, pane state, and Slint window integration.
- `ui/main.slint`: Slint UI definition for the main window, components, and layout. Uses a dark theme by default.
- `build.rs`: Build script for compiling `.slint` files into Rust code via `slint-build`.

## Developer Workflows & Commands
- **Build**: `cargo build`
- **Run**: `cargo run`
- **Test**: `cargo test` (Standard Rust testing)
- **Format/Lint**: `cargo fmt` and `cargo clippy`

## Architectural Notes
- The UI is designed to support **Split Views** (multiple side-by-side panes).
- State (`PaneState` and `FileInfo`) is shared between Rust and Slint using Slint's `SharedString` and `VecModel`.
- The application natively reads from the user's home directory (resolving via `USERPROFILE` or `HOME` environment variables) upon startup.