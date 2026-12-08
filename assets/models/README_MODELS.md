# Offline Models & Runtime Assets (`assets/models/`)

All models and runtime binaries in this directory are bundled locally for 100% offline CPU-only execution on Windows 10/11 x64.

## Inventory & SHA256 Checksums

| File | Version / Variant | Size (bytes) | SHA256 | Source |
|---|---|---:|---|---|
| `face_detection_yunet_2023mar.onnx` | YuNet 2023-Mar (FP32) | 232,589 | `8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4` | OpenCV Zoo (`opencv/opencv_zoo`, `models/face_detection_yunet/face_detection_yunet_2023mar.onnx`) |
| `iris_landmark.onnx` | MediaPipe Iris Landmark (FP32) | 2,627,277 | `1298780b3c203331d4c6b6e1e2ae6e31c29bdbef6fee777ce72d9a5849df0da7` | `seppe-intelliprove/face-detection-onnx` (`fdlite/data/iris_landmark.onnx`) |
| `onnxruntime.dll` | ONNX Runtime CPU x64 `v1.32.0` | 20,602,168 | `348c3d29d6995eee37e3451825eaddb7ea7400be3afda6ca2286b12bc775f042` | Microsoft ONNX Runtime GitHub Release `v1.32.0` (`onnxruntime-win-x64-1.32.0.zip`, `lib/onnxruntime.dll`) |

## Font Assets (`assets/fonts/`)

| File | License | Size (bytes) | SHA256 | Source |
|---|---|---:|---|---|
| `Silkscreen-Regular.ttf` | SIL OFL 1.1 | 32,220 | `c845473330b94c2079ce9af01c51ac8ba2d99c24f4d14c039843bbb8e642ebd8` | Google Fonts (`google/fonts`, `ofl/silkscreen/Silkscreen-Regular.ttf`) |
| `Silkscreen-Bold.ttf` | SIL OFL 1.1 | 30,632 | `768476aa712d4f5c3e18d3bce80f980a8bd3f72b7094d22ec5e768df3acfed61` | Google Fonts (`google/fonts`, `ofl/silkscreen/Silkscreen-Bold.ttf`) |
| `OFL.txt` | SIL OFL 1.1 | 4,394 | `86c5e9c9382cdcc5948704fdfe60f2aa164a719746931219a42736ecd9cefbd3` | Google Fonts (`google/fonts`, `ofl/silkscreen/OFL.txt`) |

## Notes for Build & Packaging
- `onnxruntime.dll` (`v1.32.0`, Windows x64 CPU) is stored at `assets/models/onnxruntime.dll` and should be copied next to the compiled `eye_follower.exe` (via `build.rs` / release packaging) for `ort` dynamic loading (`load-dynamic`).
- To re-verify checksums on Windows PowerShell:
  ```powershell
  Get-ChildItem -Recurse -File assets | Get-FileHash -Algorithm SHA256
  ```
