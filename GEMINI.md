# sniper - GEMINI.md

This file provides instructional context for Gemini when working on the **sniper** project.

## Project Overview

**sniper** is a Rust-based Terminal User Interface (TUI) application designed to help users identify which processes are occupying specific network ports and provide the ability to terminate them.

### Key Technologies
- **Language:** Rust (Edition 2024)
- **UI Library:** [Ratatui](https://ratatui.rs) for terminal rendering.
- **Async Runtime:** [Tokio](https://tokio.rs) for event handling and concurrency.
- **Terminal Handling:** [Crossterm](https://github.com/crossterm-rs/crossterm) for cross-platform terminal support.
- **Error Handling:** [color-eyre](https://github.com/eyre-rs/eyre) for rich error reporting.

### Architecture
The project follows an event-driven asynchronous pattern:
- **`src/main.rs`**: Entry point. Handles terminal initialization, application startup, and cleanup.
- **`src/app.rs`**: Core application logic. Defines the `App` struct, which maintains state and handles transitions based on events.
- **`src/event.rs`**: Event management. Uses a Tokio-spawned task to bridge terminal events (keys, ticks) into an internal channel.
- **`src/ui.rs`**: Rendering logic. Implements the `Widget` trait for `&App` to define the user interface layout and components.

## Building and Running

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable recommended).

### Commands
- **Run the app:** `cargo run`
- **Build for development:** `cargo build`
- **Build for release:** `cargo build --release` (includes optimizations like LTO and stripping symbols)
- **Run tests:** `cargo test`
- **Check for errors:** `cargo check`
- **Format code:** `cargo fmt`
- **Lint code:** `cargo clippy`

## Development Conventions

### Coding Style
- Follow standard Rust idioms and naming conventions.
- Maintain the "Model-Update-View" separation:
    - Update state in `src/app.rs`.
    - Define events in `src/event.rs`.
    - Handle rendering in `src/ui.rs`.

### Event Handling
- The application uses three types of events defined in `src/event.rs`:
    - `Event::Tick`: Regular intervals for background updates.
    - `Event::Crossterm`: Raw terminal events (key presses, mouse).
    - `Event::App`: Custom high-level application events (e.g., `Quit`, `Increment`).

### Performance
- The `TICK_FPS` in `src/event.rs` is set to 30.0 by default.
- Release builds are optimized for small binary size and performance using `codegen-units = 1`, `lto = true`, and `opt-level = "s"`.
