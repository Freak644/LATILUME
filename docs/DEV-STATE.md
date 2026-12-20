# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:14:15Z
- Base HEAD eef5202 · see evidence for tested revisions
- Status IN PROGRESS · first hosted APK built and uploaded. Ubuntu code and workflow ready.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Push Ubuntu app and CI to dev. Compare new SHA, inspect both platforms and collect artifacts. Run disposable recovery checks.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. Node file and two-agent checks PASS. npm audit clear. Early Vite ETXTBSY recovered after install. Ubuntu deb build and release harness PASS. Wayland CI and fresh-session drill pending. See docs/verification/v0.1.0.md.
- Actions — Android FAIL before build at 9f2e1f6 #50647675576 (missing SDK manager), 8247bb8 #50647879572 (obsolete tools), 1d9138f #50648098744 (platform ID). Setup checks PASS. eef5202 #50648632730 JVM, lint, debug APK, zero permissions and artifact upload PASS. API 30/37 pending.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — Hosted emulators running. No local device access. Owner authorized commits and pushes to dev for CI. No deployments.
