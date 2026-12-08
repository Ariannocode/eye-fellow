---
name: win32-cursor-overlay-and-click
description: Implements DPI-aware Win32 SendInput cursor control, the pre-blink cursor freeze and latched ClickEngine state machine, the UpdateLayeredWindow transparent TopMost pixel overlay, and system tray/global hotkey bridging. Use when building src/control/, src/overlay/, or src/ui/{tray,hotkeys}.rs.
---

# Win32 Cursor Control, ClickEngine & Layered Overlay

Use this procedure to implement `src/control/`, `src/overlay/`, and Windows shell integration safely. Refer to [02-architecture-and-cv-math.md](../../../for%20antigravity/02-architecture-and-cv-math.md).

## Steps

1. **DPI-Aware `SendInput` Controller (`src/control/cursor_controller.rs`)**
   - Ensure `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` is set at startup and declared in `resources/app.manifest`.
   - Normalize physical pixels using virtual desktop origin & extents (`SM_XVIRTUALSCREEN`, `SM_YVIRTUALSCREEN`, `SM_CXVIRTUALSCREEN`, `SM_CYVIRTUALSCREEN`) into `[0, 65535]`.
   - Dispatch `MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE | MOUSEEVENTF_VIRTUALDESK` and `MOUSEEVENTF_LEFTDOWN | MOUSEEVENTF_LEFTUP` with a custom `dwExtraInfo` signature.

2. **Latched `ClickEngine` with Pre-Blink Freeze (`src/control/click_engine.rs`)**
   - Support `trigger_mode`: `both_eyes`, `left_wink`, `right_wink`, and honor `blink_click_enabled` (default `false`).
   - Keep a 10-frame lookback ring buffer `(timestamp, smooth_xy, ear)`.
   - On rapid negative `EAR` slope, enter `PreBlinkFreeze`, freeze `SendInput` cursor movement, and snapshot stable `frozen_xy` from ~100–140ms earlier.
   - Enforce state transitions: `Open -> PreBlinkFreeze -> Armed -> Dispatched -> WaitForReopen -> Cooldown` (plus `RestTimeout` if closed `> max_hold_ms`). Never allow rapid-fire clicks while eyes stay shut.

3. **Zero-Focus-Steal `UpdateLayeredWindow` Overlay (`src/overlay/`)**
   - Create a small popup window (`~96x96` px centered on cursor) with `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` and `WS_POPUP`.
   - Render crisp pixel cursor/reticle sprites, blink-charge arc/bar, and brief status badges (`PAUSED`, `NO FACE`) into a `32-bit` top-down DIB section (`BGRA` with **premultiplied alpha**).
   - Push updates via `UpdateLayeredWindow` with `AC_SRC_ALPHA` and `ULW_ALPHA`.

4. **System Tray & Global Hotkeys (`src/ui/tray.rs`, `hotkeys.rs`)**
   - Forward `tray-icon` and `global-hotkey` events via `crossbeam_channel` to the main app and wake `egui::Context::request_repaint()` only on arrival.
   - Include a direct "Toggle Blink Click" item in the tray right-click menu.
   - Intercept window close (`X`) to hide to tray (`ViewportCommand::Visible(false)`) rather than exiting; reserve full shutdown for the tray "Quit" action or quit hotkey.

## Validation Gate

- Run `cargo test --test click_engine_tests` verifying:
  - Natural brief blink (`100ms`) produces 0 clicks.
  - Sustained blink (`400ms`) produces **exactly 1 click** at `frozen_xy`, even while held closed.
  - Sudden downward iris artifact right before eye closure does NOT pull the click target down.
  - Rest eyes closed (`> 1200ms`) resets safely without spurious clicks after reopen.
- Manually verify at `125%` and `150%` Windows display scaling that overlay center aligns 1:1 with actual OS cursor and does not steal focus from foreground apps (Notepad/browser).
