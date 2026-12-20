# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:04:53Z
- Base HEAD 9f2e1f6 · see evidence for tested revisions
- Status IN PROGRESS · hosted Android SDK setup failed.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Configure command-line tools in both hosted jobs, commit and push fix to dev. Check new run SHA.
- Tests — First Ubuntu compile failed before status.rs was written. Rust fmt, 3 tests, Clippy and debug build PASS. See docs/verification/v0.1.0.md.
- Actions — 9f2e1f6 setup 50647675653 PASS. Android 50647675576 FAIL sdkmanager missing. No APK. JVM, lint and API 30/37 pending.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — npm installing desktop dependencies. Owner authorized commits and pushes to dev for CI. No deployments.
