# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:25:09Z
- Base HEAD d0d40d8 · see evidence for tested revisions
- Status IN PROGRESS · API 30 landscape check failed after launch, memory and privacy checks.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Use WindowManager rotation and wait for a fresh UI hierarchy in the requested orientation. Commit and push on dev, verify new SHA.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. Node file and two-agent checks PASS. npm audit clear. Early Vite ETXTBSY recovered after install. Ubuntu deb build and release harness PASS. Wayland and disposable recovery rehearsal PASS. Independent fresh-session drill pending. See docs/verification/v0.1.0.md.
- Actions — Android FAIL before build at 9f2e1f6 #50647675576 (missing SDK manager), 8247bb8 #50647879572 (obsolete tools), 1d9138f #50648098744 (platform ID). Setup checks PASS. eef5202 #50648632730 and 8868d25 #50648875406 APK, lint and JVM PASS, API 30/37 FAIL. 8868d25 Ubuntu #50648875430 ShellCheck SC2034 FAIL. Ubuntu desktop PASS incl. installed Wayland, CLI and removal. d0d40d8 setup 50649532752 PASS, Ubuntu 50649532708 checks and desktop PASS, Android 50649532799 APK PASS (artifact 17375089722, expires 2027-01-03). API 37 PASS, API 30 FAIL on rotation.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — No device access. Preserve separate Serena changes. Owner authorized commits and pushes to dev for CI. No deployments.
