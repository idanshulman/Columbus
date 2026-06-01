# Implementation Plan: Columbus File Explorer

## 1. Technology Stack
*   **Language:** Rust (Provides memory safety, excellent concurrency for background file loading, and modern tooling).
*   **GUI Framework:** Slint (Provides a declarative, CSS-like approach to UI design, compiling to native code for blazing fast performance).
*   **Build System:** Cargo (Rust's default package manager).

## 2. Architecture & Design
*   **Data Models (The Bridge):** We will use Slint's `Rc<VecModel>` in Rust. This model will hold the state of the active file views (the "panes"). When Rust modifies this model (e.g., adding a new split view, or updating the files in a directory), the Slint UI will reactively and automatically update.
*   **Dynamic Split Views:** Instead of a complex window-docking engine, we will use a dynamic horizontal layout. The user can open multiple folders, and they will be rendered side-by-side as distinct widgets within the main window, allocating space evenly.
*   **Platform Abstraction:** We will use Rust's standard library (`std::fs` and `std::path`) for file system operations, which inherently supports both Windows and Linux. Any OS-specific features (like launching a file in its default Windows app using `ShellExecuteW` or `windows-rs`) will be hidden behind Rust's `#[cfg(target_os = "windows")]` conditional compilation to ensure the codebase remains clean and ready for Linux later.

## 3. Aesthetics & UI
*   **Theme:** Strictly Dark Mode for the initial release to ensure a sleek, modern look. We will design the `.slint` color palette with variables so adding a light theme later is trivial.
*   **Layout:** A top control bar (path, actions), and a main flexible area that renders the dynamic split views.

## 4. Execution Steps
*   **Step 1: Initialization.** Run `cargo init` to create the project structure. Set up `Cargo.toml` with `slint`, `slint-build`, and `walkdir` (for fast recursive file fetching if needed).
*   **Step 2: Build Script.** Create a `build.rs` file so Cargo knows how to compile the `.slint` UI files into Rust code.
*   **Step 3: UI Skeleton (`ui/main.slint`).** Define the Dark Theme palette and the basic layout structure, including the `for` loop that will render our dynamic file view "panes".
*   **Step 4: Rust Backend (`src/main.rs`).** 
    *   Define the Rust structs for `FileInfo` and `PaneState`.
    *   Implement the directory reading logic.
    *   Bridge the Rust data to the Slint UI using `slint::ModelRc`.
*   **Step 5: Interactions.** Implement the callback logic so double-clicking a folder updates the path, and clicking a "Split View" button adds a new pane to the model.
*   **Step 6: Update Documentation.** Write these architectural decisions into the `AGENTS.md` file for future context.