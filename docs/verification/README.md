# Verification records

Use the local Latilume-Roadmap.md and AGENTS.md. The 30 numbered slots are the entire plan. Each phase contains four minor versions and its next major gate. The historical labels beside R01–R60 refer to the former plan. Never create evidence files for a former label based on that column alone.

| Phase | Slots | Planned versions |
|---|---|---|
| Foundation | 01–05 | v0.1.0, v0.2.0, v0.3.0, v0.4.0, v1.0.0 |
| File and storage ecosystem | 06–10 | v1.1.0, v1.2.0, v1.3.0, v1.4.0, v2.0.0 |
| Server and computing ecosystem | 11–15 | v2.1.0, v2.2.0, v2.3.0, v2.4.0, v3.0.0 |
| Remote interaction | 16–20 | v3.1.0, v3.2.0, v3.3.0, v3.4.0, v4.0.0 |
| Multimedia ecosystem | 21–25 | v4.1.0, v4.2.0, v4.3.0, v4.4.0, v5.0.0 |
| Production readiness | 26–30 | v5.1.0, v5.2.0, v5.3.0, v5.4.0, v6.0.0 |

## Evidence for each authorized delivery

- Maintain one cumulative Markdown record per version across sessions. Cite previous evidence and repeat relevant regressions. Retain earlier results, including the original dev-only history through v0.3.0. Do not backfill unobserved results.
- List slot, assigned requirement IDs, acceptance cases, date, platform, OS, device class, commands, expected and observed results, duration, resource use, security checks, cleanup and outstanding limitations. Include runnable UI and integration journeys, failure handling, permission denial and regression coverage. For R59 distinguish the two mandatory parts.
- Record local validation before pushing. Track the testing base, implementation SHA, repair count, every CI job, attempt and artifact, failed or missing outputs, links, checksums and expiry. Collect all failures after every required job settles. Separate same-SHA infrastructure retries from consolidated repairs. Never commit checkpoints or trigger CI solely to record results.
- Use PASS, FAIL, CI PENDING, WAITING FOR DEVICE or UNSUPPORTED with evidence per capability. Keep mandatory gaps open. Collect sanitized logs only. Use one focused physical checklist for behavior left unverified after hosted CI.
- Record final full-suite results on testing, approval, PR, squash SHA and verified integration on dev. Snapshot only the approved verified v3, v4 and v5 integration commits. Require the complete platform, upgrade, rollback and recovery matrix at each major gate. No promotion before v6 review.

## Squash integration after slot 04

Run the full suite on testing and retain required PR checks targeting dev. Pushes to dev do not start another suite. Compare the squash commit's Git tree with the exact passing testing tree. If identical, record equivalence and reuse the testing runs and artifacts under their original SHA. Do not trigger, wait for or poll duplicate dev workflows, download artifacts again, or run local debug, build or `.cache` checks after that merge. If the trees differ or evidence is missing, leave integration unverified, investigate and verify the changed tree through testing before acceptance.
