# Latilume development checkpoint

- Target v0.1.0 on dev · UTC 2026-12-20T16:02:26Z
- Base 96f5bb5872a9911644a9d3a125e7683f380e06b1 · local working tree only
- Status IN PROGRESS · Android sources and workflow ready. Desktop scaffold and cached Rust dependency build underway.
- Work covers AGENTS.md, the resume skill, desktop/, android/, tests/, scripts/, app CI, README and verification. Preserve pre-existing setup files, .gitignore edits and local refs.
- Next — Adjust setup CI for local-only roadmap and skill. Commit and push Android sources, instructions and CI to dev. Verify run SHA and inspect failures.
- Tests — Android JVM, lint, APK and API 30/37 pending. Ubuntu build in progress. See docs/verification/v0.1.0.md.
- Actions — CI PENDING. gh run list returned [] for dev. No tested SHA or artifacts.
- Android builds and tests only on hosted Actions. No local Android tooling installs. Hardware — defer C20 until CI leaves a hardware-specific gap. No device access required.
- Operations — Cargo and npm only. Roadmap and skill remain local by owner instruction. Owner authorized commits and pushes to dev for CI. No deployments.
