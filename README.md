# Eye Follower

**Hands-free Windows 10/11 desktop mouse control powered by your regular webcam — 100% offline, CPU-only Rust, zero cloud, with a crisp retro pixel-art UI.**

> **Project Status:** `Phase 0–1 Scaffold (Pre-Release)`
> Architecture, offline ONNX assets, Cargo workspace scaffold, DPI manifest, atomic TOML config store, and single-instance/logging infrastructure are in place.
> Active CV/gaze/UI implementation begins once the MSVC C++ Build Tools prerequisite is installed on the target dev machine.

---

## Why Eye Follower?

- **100% Offline & Private:** Zero network calls, zero telemetry, zero accounts. Webcam frames never leave your RAM.
- **CPU-Only, No GPU Required:** Built in Rust using `nokhwa` (Windows MediaFoundation) and `ort` (ONNX Runtime CPU x64) — no CUDA, no Python runtime, and no OpenCV installation needed.
- **Real OS Cursor Control:** Moves and clicks the native Windows cursor via DPI-aware Win32 `SendInput`, paired with a lightweight `UpdateLayeredWindow` pixel reticle overlay that never steals window focus.
- **Anti-Midas-Touch Blink Clicking:** Blink-to-click is **disabled by default** on first run, requires a sustained hold (not an accidental blink), freezes cursor drift right before eyelid closure, and can be toggled anytime from the system tray.
- **Retro Pixel-Art Aesthetic:** Crisp bitmap/pixel typography (`Silkscreen`), nearest-neighbor scaling, dark-neon CRT palettes, and a 9-point pixel calibration wizard.

---

## How It Works (Architecture)

1. **Capture (`nokhwa` / MediaFoundation):** Isolated COM MTA capture thread delivers `640×480` frames through a 1-slot drop-oldest buffer so cursor latency never builds up.
2. **2-Stage CPU Vision (`ort`):**
   - **Stage 1:** `face_detection_yunet_2023mar.onnx` locates the face and 5 coarse keypoints.
   - **Stage 2:** Roll-aligned `64×64` eye crops feed `iris_landmark.onnx` to extract 71 eyelid contour landmarks (for **EAR** blink detection) and 5 sub-pixel iris landmarks.
3. **Calibration & Smoothing:** A 9-point wizard fits a **Ridge-regularized** 2nd-order polynomial + head-pose compensation model, smoothed in real time by a velocity-adaptive **One-Euro Filter**.
4. **Control & Overlay:** `SendInput` drives the Windows cursor while a tiny click-through `UpdateLayeredWindow` popup renders the pixel reticle and blink-charge indicator.

---

## Documentation & Repo Map

| Path | Purpose |
|---|---|
| [README.md](./README.md) | Project overview, features, and build prerequisites |
| [assets/README.md](./assets/README.md) | Bundled pixel fonts, cursor sprites, and offline ONNX assets |
| [assets/models/README_MODELS.md](./assets/models/README_MODELS.md) | Exact ONNX model & `onnxruntime.dll` versions, sources, and SHA256 checksums |
| [for antigravity/00-README.md](./for%20antigravity/00-README.md) | Deep engineering analysis, math specs, crate matrix, and 7-phase roadmap |

---

## Build Prerequisites (Windows 10/11 x64)

1. **Visual Studio 2022 Build Tools** (*Desktop development with C++* / MSVC + Windows 10/11 SDK)
2. **Rust Toolchain** (`stable-x86_64-pc-windows-msvc`)
3. Offline assets are already bundled in `assets/models/` and `assets/fonts/` (no runtime downloads required).

```powershell
# Verify toolchain & run Phase 1 unit tests (after MSVC Build Tools are installed)
cargo test
```

---

## Roadmap

- [x] **Phase 0:** Offline ONNX models (`YuNet` + `Iris Landmark`), `onnxruntime.dll` (`v1.32.0` CPU x64), and `Silkscreen` OFL font bundled & SHA256-verified
- [x] **Phase 1:** Cargo scaffold, `PerMonitorV2` DPI manifest, atomic TOML config store, daily rolling logs, and single-instance mutex
- [ ] **Phase 2:** COM-isolated `nokhwa` capture + CPU ONNX YuNet/Iris pipeline
- [ ] **Phase 3:** 9-point Ridge calibration & One-Euro adaptive smoother
- [ ] **Phase 4:** DPI-aware `SendInput`, latched `ClickEngine`, and `UpdateLayeredWindow` overlay
- [ ] **Phase 5:** Retro pixel `egui` Settings panel, Calibration Wizard, System Tray & Hotkeys
- [ ] **Phase 6:** Low-spec laptop profiling, USB/sleep recovery tests, and portable ZIP release

---

## Privacy & Windows Security Notes

- **Camera Access:** Uses standard Windows camera permissions (`Settings > Privacy & security > Camera`).
- **UAC / Secure Desktop:** By Windows security design, `SendInput` cannot interact with elevated UAC prompts or the lock screen unless running with appropriate system privileges.
- **Offline Binary:** `onnxruntime.dll` is loaded locally from the application folder (`ort` `load-dynamic`); nothing is fetched from the internet at runtime.

---

## License

Licensed under the [MIT License](./LICENSE) — Copyright (c) 2026 [Ariannocode](https://github.com/Ariannocode).
All copies or substantial portions of this software must retain the copyright and attribution notice.

