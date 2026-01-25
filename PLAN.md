# sniper - Implementation Plan

This document outlines the roadmap and application flow for implementing the **sniper** tool.

## Objective
Transform the current template into a functional TUI application that identifies processes listening on network ports and allows the user to terminate them.

## Implementation Phases

### Phase 1: Data Acquisition & Modeling
- **Identify Data Source:** Determine how to fetch port-to-process mappings.
    - *Linux:* Parse `/proc/net/tcp`, `/proc/net/udp` and correlate with `/proc/[pid]/fd`. Alternatively, wrap `ss -tulpn` or `lsof`.
    - *Alternative:* Use a crate like `sysinfo` for process management and a custom parser for network info.
- **Data Structures:**
    - `ProcessInfo`: Struct to hold PID, Process Name, Port, Protocol (TCP/UDP), and State (LISTEN).
    - `App` State Update: Replace `counter` with `Vec<ProcessInfo>` and a `TableState` for selection.

### Phase 2: UI Development
- **Main View:** A `Table` widget displaying:
    - Protocol | Port | PID | Process Name
- **Search/Filter:** Add an input field to filter by port number or process name.
- **Status Bar:** Show system info and keyboard shortcuts (e.g., `[K] Kill`, `[R] Refresh`, `[/] Filter`).
- **Modals:**
    - Confirmation dialog before killing a process.
    - Error dialog for permission issues (e.g., needing `sudo`).

### Phase 3: Event & Logic Handling
- **Refresh Logic:** Implement manual refresh (`R` key) and periodic background refresh via `Event::Tick`.
- **Navigation:** Use arrow keys or `j`/`k` to navigate the table.
- **Process Termination:** 
    - Implement `kill_process(pid)` using `std::process` or the `sysinfo` crate.
    - Handle `sudo` requirements or display "Permission Denied".

---

## Application Flow

1. **Initialization:**
    - Initialize `Ratatui` terminal.
    - Fetch initial list of listening ports and processes.
    - Start the `EventTask` for key listeners and ticks.

2. **The Loop:**
    - **Render:**
        - Draw the table of processes.
        - Highlight the selected row.
        - Show the filter query if active.
    - **Event Handling:**
        - **Tick:** Fetch updated port data every N seconds to detect new/closed connections.
        - **Key Input:**
            - `Up/Down` / `j/k`: Move selection.
            - `Enter` or `k`: Trigger "Kill" sequence for selected process.
            - `/`: Enter filter mode.
            - `r`: Manual refresh.
            - `Esc` / `q`: Quit.

3. **Kill Sequence:**
    - User selects process and hits `k`.
    - App displays a confirmation prompt: "Kill [Process Name] (PID: [PID])? [y/n]".
    - If `y`:
        - Execute kill command.
        - Flash success/error message in the status bar.
        - Trigger immediate refresh.

4. **Shutdown:**
    - Restore terminal state.
    - Exit process.

## Future Enhancements
- Sort table by Port or PID.
- Display process details (CPU/Memory usage).
- "Deep Scan" to show established connections, not just listeners.
