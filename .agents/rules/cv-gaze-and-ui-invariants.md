---
trigger: model_decision
description: Enforce computer vision pipeline, calibration math, blink-click state machine, and retro pixel egui invariants when designing or editing Eye Follower modules.
---

# CV, Gaze Math, ClickEngine & Retro UI Invariants

1. **Two-Stage Eye Landmark Pipeline (Never YuNet-Only EAR):**
   - YuNet outputs only 5 facial keypoints (1 point per eye center) and CANNOT compute Eye Aspect Ratio (EAR) or iris-in-socket gaze offset.
   - Always pair face detection (`face_detection_yunet_2023mar.onnx`) with secondary eye/iris contour landmarks (`iris_landmark.onnx` via roll-aligned `64x64` eye crops, or benchmarked `face_landmark_with_attention.onnx`).
   - Include a head-pose proxy alongside normalized iris-in-eye vectors so minor head movement does not break calibration.

2. **Calibration & Smoothing Correctness:**
   - Calibration targets must include a settle delay (~400ms), open-eye validation, and MAD outlier filtering before fitting.
   - Use Ridge-regularized 2nd-order polynomial regression (`8x8` system with bias unpenalized) rather than unregularized quadratic least squares on 9 points.
   - Default to a velocity-adaptive `OneEuroFilter` with small fixation deadzone; keep fixed-alpha `EMA` only as a configurable secondary mode.

3. **ClickEngine Safety (Anti-Midas Touch & No Infinite Rapid Clicks):**
   - `blink_click_enabled` defaults to `false` on first run and must be toggleable from the system tray menu.
   - Maintain a short pre-blink lookback ring buffer (~150–200ms) and freeze `SendInput` cursor updates as soon as `EAR` drops sharply, dispatching clicks at the frozen pre-blink coordinate.
   - Enforce a strict one-shot state machine: `Open -> PreBlinkFreeze -> Armed -> Dispatched -> WaitForReopen -> Cooldown` (plus `RestTimeout` if closed > `max_hold_ms`). Never transition `Dispatched` directly back to `Open/Tracking` while the eyelid is still closed.

4. **Retro Pixel UI Standards (`egui` / `eframe`):**
   - Enforce `TextureOptions::NEAREST` on all pixel sprites, dither canvases, and cursors; set `Rounding::ZERO` and integer `pixels_per_point` scaling.
   - Never call `ctx.request_repaint()` unconditionally every frame while minimized/hidden to the system tray (only wake via event triggers or bounded slow intervals when visible).
   - `egui` does not natively support RTL/Arabic-Persian shaping; do not pass unshaped Persian strings to `egui` widgets without an explicit shaping + BiDi + glyph-verified font pipeline (follow Decision `D1`).
