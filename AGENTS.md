# Eye Follower — Project Constitution (`AGENTS.md`)

This workspace builds **Eye Follower**, an offline, CPU-only Windows 10/11 desktop eye-gaze mouse controller in Rust with a retro pixel-art UI.

## Authoritative Reference Docs
Before designing, modifying, or implementing any module, read the planning docs in `for antigravity/`:
- `for antigravity/00-README.md` — Index and environment readiness status.
- `for antigravity/01-spec-analysis-and-gaps.md` — Critical flaws identified, fixes, and open decisions (`D1`–`D5`).
- `for antigravity/02-architecture-and-cv-math.md` — 4-thread topology, 2-stage CV math, Ridge calibration, One-Euro smoothing, latched `ClickEngine`.
- `for antigravity/03-crates-and-project-tree.md` — Crate stack, TOML schemas, and target module tree.
- `for antigravity/04-implementation-roadmap.md` — 7-phase roadmap (Phase 0–6) and mandatory verification gates.

## Hard Project Boundaries
1. **Target Platform & Constraints:** Windows 10/11 x64 only. Pure CPU execution — **no GPU runtime requirements, no OpenCV, no database, no network calls, no telemetry, no accounts/auth**.
2. **Offline Guarantee:** Bundle ONNX Runtime binaries (`onnxruntime.dll`) and `.onnx` models locally alongside the executable at build/package time. Never depend on runtime internet downloads.
3. **Do Not Start Coding Until Approved:** If open decisions `D1`–`D5` are unresolved or Phase 0 toolchain checks (`rustc`, `cargo`, MSVC C++ Build Tools) fail, resolve them before editing or generating Rust source files.
4. **Phase Gate Discipline:** Complete phases 0 through 6 in order. Never skip a phase's unit/fixture verification gate before moving to the next phase.
5. **Performance Discipline:** Zero per-frame heap allocations (`Vec::new` / buffer reallocations) inside the hot capture, CV, smoothing, and overlay loops; reuse pre-allocated buffers.

## Workspace Rules & Skills Routing
- Always obey `.agents/rules/windows-systems-and-safety.md`.
- Load the relevant project skill before implementing a subsystem:
  - Planning/orchestration & phase gates -> `.agents/skills/eye-follower-master-plan/SKILL.md`
  - Webcam capture (`nokhwa`) & ONNX CV (`ort`, YuNet + Iris) -> `.agents/skills/windows-nokhwa-cv-pipeline/SKILL.md`
  - 9-point calibration, Ridge regression, One-Euro smoothing -> `.agents/skills/gaze-calibration-and-smoothing/SKILL.md`
  - Win32 `SendInput`, `ClickEngine`, `UpdateLayeredWindow` overlay, tray/hotkeys -> `.agents/skills/win32-cursor-overlay-and-click/SKILL.md`
  - Retro pixel-art `egui`/`eframe` UI, pixel fonts, Bayer dithering, TOML settings -> `.agents/skills/retro-pixel-egui-ui/SKILL.md`
