# Latilume development checkpoint

- Target v1.0.0 on testing · UTC 2026-12-27
- Base HEAD 26c4040 on testing · dev 3ecd3ca73cc92632e80ea9886dea31b3289b64e3. Committed and pushed to testing: 7f2832a (v1.0.0 redesign) then 26c4040 (gitignore .serena artifacts). origin/testing in sync at 26c4040. Working tree clean.
- Stage — Local desktop navigation, network overview, file permissions and encrypted volume listing implemented. Android navigation, all-files and foreground native sharing source added. Local release and smoke passed on intermediate tree. Added phone source/destination file selection, native relay copy and verified move. Expanded Rust coverage for encrypted grants, 10,000 entries and excluded descendants. Tool search opened Files, FTP Server and All tools at both sizes. Network-specific grants, opt-in automatic access, synchronous Stop, hosting consent and file tabs are in the working tree.
- Work — v1.0.0 redesign on testing, PR #2. Preserve local edits, old evidence, 30 slots and Windows/macOS. Keep private inputs and skills ignored. No merge or version advance.
- Next — Verify grant persistence and isolation, mobile storage and service controls, desktop presentation and workflow regressions. All local checks pass: cargo test 12/12, fmt clean, clippy clean, Node 7/7. Committed and pushed to testing. CI PENDING on redesign SHA.
- Verification — Baseline testing and PR PASS. Redesign CI PENDING, 0 commits. See docs/verification/v1.0.0.md.
- Pending — C20 locked foreground access, FTP and website with Ubuntu closed, charging and unplugged, recovery, eight-hour probe. R01 independent recovery. Android and cross-platform builds hosted only. No duplicate dev runs after identical squash.
