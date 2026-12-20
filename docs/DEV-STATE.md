# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:20:25Z
- Base HEAD 8868d25 · see evidence for tested revisions
- Status IN PROGRESS · Android emulator automation fixes. ShellCheck unused variables fixed.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Harden UI and launch measurements, push hosted smoke test fixes to dev, verify both runs.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. Node file and two-agent checks PASS. npm audit clear. Early Vite ETXTBSY recovered after install. Ubuntu deb build and release harness PASS. Wayland and disposable recovery rehearsal PASS. Independent fresh-session drill pending. See docs/verification/v0.1.0.md.
- Actions — Android FAIL before build at 9f2e1f6 #50647675576 (missing SDK manager), 8247bb8 #50647879572 (obsolete tools), 1d9138f #50648098744 (platform ID). Setup checks PASS. eef5202 #50648632730 and 8868d25 #50648875406 APK, lint and JVM PASS, API 30/37 FAIL. 8868d25 Ubuntu #50648875430 ShellCheck SC2034 FAIL. Ubuntu desktop PASS incl. installed Wayland, CLI and removal.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — Disposable copy removed. No deployment. Owner authorized commits and pushes to dev for CI. No deployments.
