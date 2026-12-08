---
trigger: always_on
description: Mandatory Windows 10/11 systems programming, COM threading, DPI awareness, overlay, and persistence safety rules for Eye Follower.
---

# Windows Systems & Safety Rules

1. **COM Apartment Isolation (`RPC_E_CHANGED_MODE` Prevention):**
   - `winit`/`eframe` runs on the main UI thread (`STA`).
   - `nokhwa` (MediaFoundation) MUST run inside its own dedicated native OS capture thread that initializes `CoInitializeEx(None, COINIT_MULTITHREADED)` before opening any camera. Never construct or poll `nokhwa::Camera` on the UI thread.

2. **Per-Monitor DPI Awareness v2:**
   - Declare `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2` both in `resources/app.manifest` and immediately at startup via `SetProcessDpiAwarenessContext`.
   - Always compute `SendInput` normalized `[0, 65535]` coordinates from physical monitor/virtual-desktop pixels and set a consistent `dwExtraInfo` marker on injected mouse events.

3. **Zero-Focus-Steal Lightweight Overlay:**
   - Do NOT spawn a fullscreen GPU `eframe` window just to draw the live tracking cursor.
   - Use a small Win32 layered popup (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`) updated via `UpdateLayeredWindow` with premultiplied `BGRA` pixels (`AC_SRC_ALPHA`).
   - If optional OS cursor replacement (`SetSystemCursor`) is ever enabled, backup the original cursor and guarantee restoration via both RAII `Drop` and panic hooks so a crash never leaves the user's Windows cursor hidden or corrupted.

4. **Single-Owner Threading & Bounded Frame Handoff:**
   - Never hold a mutex around ONNX model inference (`[[LOCK: model]]` is forbidden). A single dedicated worker thread owns the ONNX sessions, calibration state, smoother, and `ClickEngine`.
   - Use a 1-slot drop-oldest frame handoff (`LatestFrameSlot` or bounded capacity-1 overwrite) between camera capture and CV worker so stale frames never queue up.

5. **Atomic TOML Persistence & Clean Shutdown:**
   - Write `config.toml`, `calibration.toml`, and `stats.toml` atomically (`write temp -> sync_all -> rename`). If a config file fails parsing, rename it to `*.corrupt.bak` before regenerating defaults.
   - Never store serialized JSON blobs inside TOML string fields; use native TOML tables and typed arrays.
   - On exit, stop tracking, close the camera stream cleanly, destroy the overlay window, and unregister global hotkeys.
