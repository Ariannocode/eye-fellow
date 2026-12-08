---
name: gaze-calibration-and-smoothing
description: Implements the 9-point gaze calibration collector, MAD outlier rejection, Ridge-regularized polynomial+headpose solver, One-Euro adaptive smoother, and DPI-aware screen bounds clamping. Use when building or debugging src/gaze/.
---

# Gaze Calibration, Ridge Mapping & Adaptive Smoothing

Use this procedure to implement `src/gaze/` cleanly and test it mathematically without requiring a live webcam. Full equations are defined in [02-architecture-and-cv-math.md](../../../for%20antigravity/02-architecture-and-cv-math.md).

## Steps

1. **Implement 9-Point Collector (`src/gaze/calibration.rs`)**
   - Define the 9 normalized target grid positions at `{0.1, 0.5, 0.9} x {0.1, 0.5, 0.9}`.
   - Enforce a `400ms` settle window on entering each target before accepting samples.
   - Collect ~25 valid frames per point where a face is detected and both eyes are open (`EAR > ear_threshold + 0.04`).
   - Apply Median + MAD (`2.5 * MAD`) outlier rejection per point before computing representative `(g_x, g_y, h_x, h_y)` and baseline `EAR_open`.

2. **Implement Ridge Regression Mapper (`src/gaze/mapper.rs`)**
   - Build the 8-element feature vector $\phi = [1, g_x, g_y, g_x^2, g_x g_y, g_y^2, h_x, h_y]$.
   - Solve $(\Phi^T \Phi + \Lambda)\mathbf{w} = \Phi^T \mathbf{y}$ for both X and Y targets in normalized `[0.0, 1.0]` screen coordinates using a pure-Rust `8x8` linear solver (bias element `0` unpenalized; $\lambda \approx 0.05$ on features `1..7`).
   - Compute `quality_score` (`0..100`) and `mean_error_px` via residual / leave-one-out validation.

3. **Implement Adaptive Smoother (`src/gaze/smoother.rs`)**
   - Implement `OneEuroFilter` independently on X and Y with configurable `min_cutoff` (default `0.8 Hz`), `beta` (default `0.015`), and `d_cutoff` (`1.0 Hz`), safely guarding `dt <= 0.0`.
   - Support optional `EMA` mode (`ema_alpha`) as a secondary selectable setting.
   - Apply a configurable fixation hysteresis deadzone (`deadzone_px`, default `4.0` physical px) at low velocity to prevent sub-pixel cursor tremor.

4. **Implement Screen Bounds Mapping (`src/gaze/screen_bounds.rs`)**
   - Query active primary monitor physical dimensions via Win32 DPI-aware metrics.
   - Clamp mapped physical coordinates strictly inside `[origin_x .. origin_x + width - 1]` and `[origin_y .. origin_y + height - 1]`.

## Validation Gate

- Run `cargo test --test calibration_ridge_tests`:
  - Synthetic 9-point grid with Gaussian noise + slight head pose shift: verify RMS error on unseen test targets is bounded and coefficients do not explode at corners.
  - Inject 3 blink/spike outliers into one calibration target: verify MAD filtering rejects them.
  - Test `OneEuroFilter` on a step saccade (+500px jump) followed by ±3px fixation jitter: verify rapid convergence without oscillation during fixation.
