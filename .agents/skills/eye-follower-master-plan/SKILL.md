---
name: eye-follower-master-plan
description: Orchestrates the end-to-end planning, environment readiness checks, phase gating, and milestone execution for the Eye Follower Windows Rust application. Use before starting implementation, reviewing architecture decisions, or transitioning between implementation phases.
---

# Eye Follower Master Plan

Follow this runbook before initiating or advancing any build phase of Eye Follower.

## Authoritative Docs

- Read [00-README.md](../../../for%20antigravity/00-README.md) for current machine readiness and index.
- Read [01-spec-analysis-and-gaps.md](../../../for%20antigravity/01-spec-analysis-and-gaps.md) for the 8 identified technical gaps and Open Decisions (`D1`–`D5`).
- Read [03-crates-and-project-tree.md](../../../for%20antigravity/03-crates-and-project-tree.md) for verified crates, TOML schemas, and target module structure.
- Read [04-implementation-roadmap.md](../../../for%20antigravity/04-implementation-roadmap.md) for the 7-phase roadmap (Phase 0–6) and verification gates.

## Workflow Steps

1. **Confirm Open Decisions (`D1`–`D5`)**
   - Verify with the user or confirm defaults before scaffolding `Cargo.toml` and UI strings:
     - `D1`: UI language in `egui` (retro pixel English recommended vs Persian text shaping + BiDi).
     - `D2`: Overlay cursor behavior (reticle halo around OS cursor vs optional OS `.cur` swap).
     - `D3`: ONNX runtime (`ort` with offline bundled `onnxruntime.dll` vs `tract-onnx`).
     - `D4`: Blink gesture mode (`both_eyes`, `left_wink`, `right_wink`) with `blink_click_enabled = false` default.
     - `D5`: Model asset location (`assets/models/` beside exe).

2. **Execute Phase 0 Prerequisites First**
   - Check toolchain on Windows:
     ```powershell
     rustc --version; cargo --version
     ```
   - Ensure Visual Studio C++ Build Tools (MSVC x64 + Windows 10/11 SDK) and `stable-x86_64-pc-windows-msvc` are installed before creating `Cargo.toml`.
   - Download and verify SHA256 hashes of offline assets (`face_detection_yunet_2023mar.onnx`, `iris_landmark.onnx`, `onnxruntime.dll`, pixel font, and cursor PNGs).

3. **Build Strictly by Phase Order (1 → 6)**
   - Load the subsystem skill corresponding to the active phase:
     - Phase 2 -> `windows-nokhwa-cv-pipeline`
     - Phase 3 -> `gaze-calibration-and-smoothing`
     - Phase 4 -> `win32-cursor-overlay-and-click`
     - Phase 5 -> `retro-pixel-egui-ui`

4. **Enforce Phase Gates**
   - Do not start Phase `N+1` until all unit tests, fixture smoke tests, and manual verification checks for Phase `N` have been executed and observed passing.
