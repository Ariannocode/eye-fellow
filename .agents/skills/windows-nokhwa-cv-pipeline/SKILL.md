---
name: windows-nokhwa-cv-pipeline
description: Implements the COM-isolated Windows MediaFoundation webcam capture thread (nokhwa) and the two-stage CPU-only ONNX computer vision pipeline (YuNet + MediaPipe Iris Landmark + EAR). Use when implementing capture/, vision/, camera recovery, or CV benchmarks.
---

# Windows Capture & CPU-Only ONNX CV Pipeline

Use this procedure to build `src/capture/` and `src/vision/` without OpenCV or GPU dependencies. Refer to [02-architecture-and-cv-math.md](../../../for%20antigravity/02-architecture-and-cv-math.md) for equations and thread layout.

## Steps

1. **Build 1-Slot Drop-Oldest Frame Handoff (`src/capture/frame_slot.rs`)**
   - Implement a zero-queue overwrite slot (`LatestFrameSlot`) holding at most 1 pre-allocated RGB buffer plus a generation counter and timestamp.
   - Never accumulate webcam frames in an unbounded queue; overwrite unconsumed frames so the tracker always processes the newest frame.

2. **Isolate `nokhwa` in Dedicated COM MTA Thread (`src/capture/camera_thread.rs`)**
   - On thread entry, call `CoInitializeEx(None, COINIT_MULTITHREADED)` before calling `nokhwa::nokhwa_initialize()`.
   - Request `640x480` MJPEG (target FPS from config) via `ApiBackend::MediaFoundation`.
   - Map Windows access/privacy errors distinctly (`CameraError::PermissionDenied` vs `CameraError::NotFound` vs `CameraError::Disconnected`) so UI can offer `ms-settings:privacy-webcam`.
   - Add a 1500ms frame watchdog and exponential backoff (`0.5s -> 1s -> 2s -> 5s`) to recover automatically from USB unplug or Windows Sleep/Wake.

3. **Configure Offline `ort` Runtime (`src/vision/ort_runtime.rs`)**
   - Load `onnxruntime.dll` from the executable's directory (no internet download at runtime).
   - Cap intra-op threads (e.g., 2–4 threads) to keep low-end laptops responsive and quiet.
   - Keep `ort::Session` owned exclusively by the single worker thread (`T3`) — never wrap inference inside a global mutex.

4. **Implement Stage 1: YuNet (`src/vision/yunet.rs`)**
   - Reuse a pre-allocated `320x240` resized RGB/BGR NCHW buffer.
   - Decode anchor boxes, apply confidence threshold (`> 0.6`) and NMS, pick primary face bbox + 5 landmarks (`P_re, P_le, P_nose, P_rm, P_lm`), and map coordinates back to `640x480`.

5. **Implement Stage 2: Roll-Aligned Eye Crop & Iris/EAR (`src/vision/eye_crop.rs`, `iris_landmark.rs`, `ear.rs`)**
   - Compute inter-ocular distance $D_{\text{eye}}$ and roll angle $\theta = \text{atan2}(P_{le}.y - P_{re}.y, P_{le}.x - P_{re}.x)$.
   - Sample two roll-aligned `64x64` RGB eye crops (width $\approx 0.9 \cdot D_{\text{eye}}$, min `48px`) using pure-Rust bilinear sampling (respecting mirror convention between left/right eye).
   - Run `iris_landmark.onnx` per eye to extract 71 eyelid/contour points and 5 iris points.
   - Compute per-eye `EAR`, average normalized iris-in-eye vector `(g_x, g_y)`, and head-pose proxy `(h_x, h_y)`.
   - Benchmark `iris_landmark.onnx` against `face_landmark_with_attention.onnx` as fallback if low-light noise is excessive.

## Validation Gate

- Run headless fixture tests (`tests/pipeline_smoke_tests.rs`) against static face photos (open eyes, closed eyes, left/right gaze):
  - Assert `EAR(closed) < 0.19` and `EAR(open) > 0.25`.
  - Assert `g_x` flips sign cleanly between left-gaze and right-gaze fixtures.
  - Benchmark CPU frame latency (`cargo test --release` or bench target) and verify total CV time `< 25 ms/frame`.
