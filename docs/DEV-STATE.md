# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:12:01Z
- Base HEAD 1d9138f · see evidence for tested revisions
- Status IN PROGRESS · Ubuntu deb built. Android SDK package names corrected.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Push command-line tools and platform fix to dev. Inspect Android retry. Add desktop Wayland CI.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. Node file and two-agent checks PASS. npm audit clear. Early Vite ETXTBSY recovered after install. Ubuntu deb build and release harness PASS. Wayland CI and fresh-session drill pending. See docs/verification/v0.1.0.md.
- Actions — Android 9f2e1f6 #50647675576 FAIL missing sdkmanager, 8247bb8 #50647879572 FAIL setup-android. Both setup workflows PASS. No APK, JVM, lint or emulator results. 1d9138f setup 50648098798 PASS, Android 50648098744 FAIL wrong API 37 package ID.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — Local package in desktop/src-tauri/target/release/bundle/deb/. Owner authorized commits and pushes to dev for CI. No deployments.
