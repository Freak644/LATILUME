# Latilume

Keep the roadmap and resume skill local and ignored. Read Latilume-Roadmap.md, docs/DEV-STATE.md, applicable verification records and .agents/skills/latilume-resume/SKILL.md before starting work. Plan or answer questions without starting development unless asked.

## One version at a time through v6

Use the existing project on `dev` for implementation, testing and integration. Update the apps in place and retain earlier capabilities, tests and evidence. No separate testing branch, per-version branches or routine PRs. Preserve published history. Never force-push or rewrite published commits. Follow the owner's current commit and push instructions. If the owner explicitly requests PR delivery, use one PR per version and squash only after all required checks pass and the owner approves.

1. Complete the entire authorized scope locally, including unit and integration tests, regression coverage, documentation and configuration. Run all available local checks within the Android restrictions. Checkpoint frequently on disk. Never commit or push individual features, small edits or progress notes just to trigger CI.
2. When ready, create one implementation commit and push it to `dev`. Run the full GitHub Actions suite. Keep independent platform jobs separate, with `fail-fast: false` for every matrix. Wait for every required job to finish. Collect all build and test failures, crashes, lint findings and missing or failed artifacts before starting repairs. Investigate blocked, skipped and cancelled checks too.
3. Rerun transient infrastructure failures on the same SHA. Investigate every genuine issue, fix all known issues locally, add regression tests and repeat local validation. Push one consolidated repair commit only when needed, then verify the entire suite again. Target at most two commits per version. Allow further consolidated repairs for genuine remaining failures. Never skip, disable or weaken tests to meet the target.
4. Before work, long operations or side effects and after small edit groups, tests, interruptions and CI changes, atomically update `docs/DEV-STATE.md`. Record the stage, commit count, local edits, exact SHA, run IDs, outstanding jobs, failures, artifacts and next safe action. Append sanitized evidence to the version record. On resume reconcile files, Git status, history and existing runs for the exact SHA. Reattach to active jobs, reuse valid results and continue from the last verified step without repeating work or unnecessary pushes.
5. Keep main absent until owner review of v6. Never recreate it or change unrelated existing refs. Only snapshot milestone/v3, milestone/v4 and milestone/v5 with explicit authorization after all required checks pass on the exact dev commit. Never auto-merge, tag or publish. Request physical devices only for specific gaps after hosted CI.

Never count the setup workflow as an application test. Require explicit consent for each shared capability. Keep secrets and identifying device data out of logs and fixtures.

## Android on GitHub Actions

Build and test Android APKs on GitHub-hosted runners. Configure dependencies there, upload the APK as a workflow artifact, inspect failed job logs and fix failures on dev. Record every build result and pending test in docs/DEV-STATE.md with sanitized evidence in the version record. If a push is unauthorized or Actions is unavailable, record CI PENDING and continue independent work.

Do not install the Android SDK, NDK, Android Studio, Gradle or emulator packages locally without explicit owner approval. This includes temporary downloads, Gradle wrapper bootstrapping and automated setup scripts. Use local ADB only for necessary physical Android tests after CI identifies a hardware gap.
