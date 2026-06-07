# Columbus Project Guidance

## Project Vision
- **Goal**: A minimal, powerful file explorer.
- **Core Principles**: Free, open-source, extendable, and blazing fast.

## Technology Stack
- **Backend/Logic**: Rust (Edition 2024)
- **UI Framework**: Slint (Declarative UI framework, v1.16.1)
- **Filesystem Traversal**: Standard library `std::fs`. *(Note: Consider introducing the `walkdir` crate later on for recursive directory operations like searching)*
- **OS Integration**: `windows` crate for native Win32 APIs, `image` crate for image/icon buffers.

## Project Structure
- `src/main.rs`: Core Rust application logic. Manages directory reading, pane state, and Slint window integration.
- `src/pal/`: Platform Abstraction Layer (PAL). Provides cross-platform traits for native OS features like file icons, thumbnails, and metadata (with a Windows-specific implementation via Win32 APIs).
- `src/fs_manager/`: Thread pool manager for running background operations (e.g., asynchronously fetching file icons) without blocking the UI.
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
- **PAL Design & Purpose**: The Platform Abstraction Layer (`src/pal`) isolates OS-specific APIs. It defines common traits (`IconProvider`, `MetadataProvider`, `ThumbnailProvider`) to keep the core application cross-platform, allowing different backend implementations for Windows, Linux, and macOS without coupling the UI to OS specifics.
- **Async Operations**: Heavy I/O tasks like loading native OS icons are dispatched to the `FsManager` thread pool. Callbacks then push results back to the Slint UI thread (`slint::invoke_from_event_loop`), preventing UI freezes during directory traversal.