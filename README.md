# Latilume

### Reveal the power you already own.

🌐 An open-source, cross-platform ecosystem for turning
your existing computers and smartphones into personal
infrastructure.

🚧 Currently under development.

## v0.1.0 · local device overview

Open Latilume to see available memory and storage. Bars show the **available** fraction. Storage refers to the filesystem containing your home directory on Ubuntu and the app data directory on Android. Select **Refresh** to take another reading. An inaccessible resource shows **Unavailable**. Check that the filesystem is mounted and try again.

Leave **Show system name** unchecked to use “This computer” or “This phone.” Turning it on reads the system name for display on this device only. Turn it off to hide the name again. No account, pairing, network service, background agent or sharing permission is required. Closing the app ends the session.

### Ubuntu x86-64

From a successful **Ubuntu** run on `dev`, extract the `ubuntu-amd64-<commit>` artifact. From the extracted directory run

```sh
sha256sum -c SHA256SUMS
sudo apt install ./Latilume_0.1.0_amd64.deb
latilume
```

You can also use the applications menu. Run `latilume status` for a local JSON snapshot with the system name hidden. Close the window and use `sudo apt remove latilume` to uninstall.

For desktop development use Node 24, stable Rust, WebKitGTK 4.1, GTK 3 and the build dependencies listed in [Ubuntu CI](.github/workflows/ubuntu.yml).

```sh
cd desktop
npm ci
npm test
npm run tauri -- dev
```

To package, use `npm run tauri -- build --bundles deb`. Look in `src-tauri/target/release/bundle/deb/`. Run `cargo test --locked` in `desktop/src-tauri` and `python3 tests/two_agents.py desktop/src-tauri/target/release/latilume` from the repo root. The harness starts two independent CLI processes with temporary home directories and tests recovery from missing storage.

### Android 11 and later

Build and test with [Android CI](.github/workflows/android.yml) on GitHub-hosted runners. Check the run's commit and the two emulator results. The `android-debug-<commit>` artifact contains the test APK, commit and SHA-256 checksum. The separate emulator artifacts contain the private home screenshot, cold launch duration and app memory after 15 seconds idle. Download within 14 days. No local Android development tools are needed.

For an authorized device test, verify the extracted artifact with `sha256sum -c SHA256SUMS` before transferring the APK. Open the verified file in Android's installer. If you temporarily enable installation from that source, disable it afterwards. Use Settings → Apps → Latilume → Uninstall to remove it. A different CI debug signing key may require uninstalling the earlier test build first. This version keeps no user projects. These are test packages only.

### Verification

See [the active checkpoint](docs/DEV-STATE.md) and [v0.1.0 evidence](docs/verification/v0.1.0.md). A successful setup check verifies repository layout only.
