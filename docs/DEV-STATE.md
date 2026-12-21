# Latilume development checkpoint

- Target v0.4.0 on testing · UTC 2026-12-21T09:10:30Z
- Base 52efca88b2df277555dab8e0b2684a7a6c8822aa on dev (v0.3.0 PASS setup 50726493878 Ubuntu 50726493885 Android 50726493933). HEAD 179aa3b4164775757d59ead93c272b6775d61ead.
- Status — 1 implementation, 0 repairs. Setup 50762561761, Ubuntu 50762561801, Android 50762561721. All PASS. Draft PR #1 to dev. PR setup 50763886998, Ubuntu 50763887189, Android 50763887186. Testing deb 17421740202 and APK 17420414434 verified. Expire 2027-01-04. PR 37.2 failed twice at initial inbound channel setup. Repair ready, local checks passed.
- Work — R04/R05 on testing. Tracked planning updates included. Preserve unrelated .gitignore and .serena/ edits. Only final evidence updates stay local.
- Next — Push consolidated test repair to testing. Await all branch and PR jobs.
- Verification — Local PASS setup, syntax, 6 Rust shared + 4 desktop tests, fmt/Clippy, Node/Vite, npm audit (0), deb, two-agent CLI and private Wayland home/Devices/planner. See docs/verification/v0.4.0.md.
- Outstanding — Physical C20 Wi-Fi discovery, locked 30-minute probes charging and unplugged after hosted CI. R01 independent recovery cases remain unverified. No local Android tools. No deployment or merge approval.
