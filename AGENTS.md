# Latilume

Keep the roadmap and resume skill local and ignored. Read Latilume-Roadmap.md, docs/DEV-STATE.md, applicable verification records and .agents/skills/latilume-resume/SKILL.md before starting work. Plan or answer questions without starting development unless asked.

Work on dev through v6. Keep main absent until v6 review. Do not recreate it during development. Only snapshot milestone/v3, milestone/v4 and milestone/v5 after their exact commits pass the required checks and the owner authorizes the operation. Never auto-publish. Respect the current user's instructions for commits and pushes.

Work on one authorized version at a time. Before edits or long operations, save intent in docs/DEV-STATE.md. Update it after small edit groups, tests and interruptions. Record reproducible results in docs/verification/<version>.md. Preserve unrelated work. Compare real files, Git status and the CI run SHA before continuing. Never treat this setup workflow as an application test.

Use CI first for platform coverage. Request physical hardware only for remaining behavior that CI cannot establish. Require explicit authorization for each shared capability. Keep secrets and identifying device data out of logs and fixtures.

## Android on GitHub Actions

Build and test Android APKs on GitHub-hosted runners. Configure dependencies there, upload the APK as a workflow artifact, inspect failed job logs and fix failures on dev. Record every build result and pending test in docs/DEV-STATE.md with sanitized evidence in the version record. If a push is unauthorized or Actions is unavailable, record CI PENDING and continue independent work.

Do not install the Android SDK, NDK, Android Studio, Gradle or emulator packages locally without explicit owner approval. This includes temporary downloads, Gradle wrapper bootstrapping and automated setup scripts. Use local ADB only for necessary physical Android tests after CI identifies a hardware gap.
