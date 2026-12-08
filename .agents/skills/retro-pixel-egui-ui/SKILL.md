---
name: retro-pixel-egui-ui
description: Configures eframe/egui for crisp retro pixel-art rendering (pixel fonts, nearest-neighbor textures, integer scaling, Bayer 4x4 dithering, dark-neon palettes), builds the 9-point calibration wizard, live-validated TOML settings tabs, and privacy error modal. Use when working on src/ui/ or src/config/.
---

# Retro Pixel UI (`egui`) & Settings Store

Use this procedure to build `src/ui/` and `src/config/` with authentic pixel-art crispness and low idle CPU usage. Refer to [01-spec-analysis-and-gaps.md](../../../for%20antigravity/01-spec-analysis-and-gaps.md) and [03-crates-and-project-tree.md](../../../for%20antigravity/03-crates-and-project-tree.md).

## Steps

1. **Enforce Crisp Pixel Rendering (`src/ui/theme.rs`)**
   - Check Decision `D1` before writing UI strings (retro pixel English recommended because `egui` lacks native Arabic/Persian shaping & BiDi).
   - Load embedded/bundled pixel TTF font (`PressStart2P` or `Silkscreen`) via `egui::FontDefinitions`.
   - Set integer scaling (`ctx.set_pixels_per_point(ui_scale as f32)`), `Rounding::ZERO` on frames/buttons/windows, `1px`/`2px` high-contrast bevel strokes, and load all sprites/patterns with `TextureOptions::NEAREST`.
   - Provide dark/neon retro palettes (`cyber_crt`, `amber_phosphor`, `gameboy_night`).

2. **Implement Ordered Bayer Dithering (`src/ui/dither.rs`)**
   - Generate a small procedural `TextureHandle` (`TextureOptions::NEAREST`) using a 4x4 Bayer threshold matrix for retro background gradients, animated scanline shimmer, and calibration transition wipes.
   - Animate dithering at a capped rate (e.g., `20–30 FPS` via `request_repaint_after`) **only while a UI window is actually visible**.

3. **Build Settings Panel & Live Validation (`src/ui/settings_panel.rs`, `src/config/`)**
   - Organize 5 clear tabs: `General`, `Blink Click`, `Appearance`, `Hotkeys`, `About / Profile`.
   - Validate numeric ranges (`ear_threshold`, `blink_hold_ms`, `one_euro_min_cutoff`, `deadzone_px`, `target_fps`) before persisting; highlight invalid fields inline without crashing or overwriting valid TOML.
   - On valid change, send immediate runtime update message to `T3` and perform atomic TOML write (`tmp -> sync_all -> rename`).

4. **Build 9-Point Calibration Wizard (`src/ui/calibration_wizard.rs`)**
   - Launch a borderless fullscreen `egui` viewport (`ViewportCommand::Fullscreen(true)`) during calibration only.
   - Render animated pixel crosshairs at each of the 9 targets with a retro progress bar (settle -> sampling -> locked) and `Esc` abort handling.
   - Display calibration `quality_score` + `mean_error_px` upon completion and allow retrying weak points or full recalibration.

5. **Build Camera Permission / Device Error Modal (`src/ui/permission_modal.rs`)**
   - When `CameraError::PermissionDenied` arrives, show clear guidance and an interactive button that opens Windows Camera Privacy settings via `ShellExecuteW` on `ms-settings:privacy-webcam`, plus a "Retry Camera" button.

## Validation Gate

- Run `cargo test` for `config::validation` and atomic `config::store` round-trip + corrupt-file recovery.
- Inspect the rendered Settings window and Calibration Wizard visually on Windows at `100%` and `150%` scaling: confirm sharp pixel edges (no blurry bilinear text/sprites), clean palette switching, and near-zero CPU usage when minimized/hidden to tray.
