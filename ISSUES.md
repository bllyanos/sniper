# Issues

- [x] **Non-descriptive process names:** Improved by using `cmdline` to get the executable name instead of the 16-character `comm` field. Now shows `node` instead of `MainThread` for `npx serve`.
- [x] **Full command visibility:** Addressed by adding a details view (press `Enter` on a selected process) that shows the full command line, memory usage, CPU usage, and parent PID.
- [x] **Regression: Arrow Up stopped working:** Fixed by restoring the `KeyCode::Up` and `KeyCode::Char('k')` handlers in `src/app.rs`.
