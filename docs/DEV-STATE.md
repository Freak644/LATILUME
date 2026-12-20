# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:06:52Z
- Base HEAD 8247bb8 · see evidence for tested revisions
- Status IN PROGRESS · setup action requested an unavailable legacy tools package. Desktop Vite attempt while npm unpacked esbuild failed ETXTBSY.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Specify platform-tools explicitly in both CI jobs and push fix. Retry Vite after npm exits.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. Node file and two-agent checks PASS. See docs/verification/v0.1.0.md.
- Actions — Android 9f2e1f6 #50647675576 FAIL missing sdkmanager, 8247bb8 #50647879572 FAIL setup-android. Both setup workflows PASS. No APK, JVM, lint or emulator results.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — npm still installing. No local Android tools. Owner authorized commits and pushes to dev for CI. No deployments.
