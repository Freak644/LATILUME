# Latilume development checkpoint

- Target v0.2.0 on dev · UTC 2026-12-21T03:26:16Z
- Base b7f2fff6d8adcb9c30f408f9e53f082e873bcb7f. Current HEAD 88e35c13773e786f630e96e970ea77f067a0cadc. Owner confirmed v0.1.0 launch and authorized v0.2.0. Earlier independent recovery drill remains unverified.
- Status — REPAIR READY · Both UI issues addressed together. Android countdown regression, unchanged exact deadline. Wayland keyboard timing, explicit display and OCR.
- Work — consolidated policy, shared Rust LAN engine, desktop and Android adapters, CI, tests and help. Keep ignored roadmap and both skill copies local. Preserve unrelated .gitignore and .serena/ edits and existing refs.
- Next — Create one repair commit and push to dev. If already pushed, inspect the new HEAD runs before further edits.
- Tests — PASS fmt and Clippy, 3 LAN + 3 desktop Rust tests, Vite/Node, npm audit (0), two-agent test, Ubuntu 0.2.0 deb, setup and syntax checks. Repair validation PASS, including three consecutive private Wayland smoke tests. Android changes await hosted verification. See docs/verification/v0.2.0.md.
- Actions — 88e35c1 · 1 implementation, 0 repairs. Setup 50718321402 PASS. Ubuntu 50718321470 checks/pairing PASS, desktop FAIL Devices check, missing deb. Android 50718321506 all ABIs, APK, lint, JVM and API 37 PASS. API 30 FAIL UI idle on pairing countdown. APK 17403561075 and emulators 17404010973/17404051005 expire 2027-01-04.
- Operations — No active jobs. No local Android tools or ADB. Physical testing only for uncovered behavior. No deployment or publication.
