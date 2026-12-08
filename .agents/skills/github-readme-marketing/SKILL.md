---
name: github-readme-marketing
description: Crafts high-conversion, honest open-source product positioning, GitHub READMEs, release notes, and milestone backup commits for Eye Follower. Use when updating README.md, preparing GitHub releases, or backing up verified milestones to the remote repository.
---

# GitHub Product Marketing, README & Release Backup

Use this skill whenever updating public documentation (`README.md`, `assets/README.md`) or backing up a verified milestone to `https://github.com/Ariannocode/eye-fellow`.

## Positioning & Messaging Pillars

1. **Clear 1-Sentence Hook (Above the Fold):**
   - Lead with the user outcome and core differentiators: *"Hands-free Windows 10/11 mouse control powered by your webcam — 100% offline, CPU-only Rust, zero cloud, retro pixel UI."*
2. **Trust & Privacy Differentiators:**
   - Emphasize **Offline by Design**: no network calls, no telemetry, no accounts, no GPU runtime required, bundled `onnxruntime.dll` + ONNX models.
   - Address **Anti-Midas Touch Safety**: blink-to-click defaults to `OFF`, requires sustained hold, uses pre-blink cursor freeze, and toggles directly from the system tray.
3. **Honesty & Accuracy (Never Overclaim):**
   - Clearly reflect the current build status (e.g., `Phase 0–1 Scaffold` vs `v0.1 Alpha` vs `Release`).
   - Never claim a binary, feature, or test suite passes unless it was actually compiled and verified after the latest edit.
4. **Scannable Structure for GitHub Visitors:**
   - **Hero & Status Badge** -> **Why Eye Follower** (3–4 bullet differentiators) -> **How It Works** (compact pipeline summary) -> **Retro Pixel UX & Safety** -> **Roadmap Status** -> **Build & Run Prerequisites** -> **Privacy & Security Notes** (UAC/antivirus transparency for `SendInput`).
   - Reserve dedicated `<!-- SCREENSHOT / GIF PLACEHOLDER -->` slots for Phase 5+ visual demos (Calibration Wizard, Settings Panel, Reticle Overlay).

## README Inventory

- [README.md](../../../README.md) — Main GitHub storefront & quick-start guide.
- [assets/README.md](../../../assets/README.md) — Asset index, font licensing (`OFL.txt`), and link to model checksums.
- [assets/models/README_MODELS.md](../../../assets/models/README_MODELS.md) — Exact ONNX model & `onnxruntime.dll` versions, sources, and SHA256 hashes.
- [for antigravity/00-README.md](../../../for%20antigravity/00-README.md) — Engineering & architecture documentation index.

## Milestone Git Backup Checklist

After each verified phase gate (`Phase 1`, `Phase 2`, ..., `Phase 6`):
1. Update the **Roadmap / Status** section in `README.md` to reflect only verified capabilities.
2. Verify `git status` contains no `target/`, `logs/`, `*.tmp`, or `*.corrupt.bak` files.
3. Commit with a conventional message (`feat(phase-2): ...` or `chore: ...`) and optionally tag (`v0.1.0-phase2`).
4. Push to `origin main` (`https://github.com/Ariannocode/eye-fellow.git`).
