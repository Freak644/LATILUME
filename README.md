# Latilume

### Reveal the power you already own.

🌐 An open-source, cross-platform ecosystem for turning
your existing computers and smartphones into personal
infrastructure.

🚧 Currently under development.

## v0.3.0 · hardware inventory and deployment estimates

Open Latilume to see available memory and storage. Bars show the **available** fraction. Storage refers to the filesystem containing your home directory on Ubuntu and the app data directory on Android. Select **Refresh** to take another reading. An inaccessible resource shows **Unavailable**. Check that the filesystem is mounted and try again.

Leave **Show system name** unchecked to use “This computer” or “This phone.” Turning it on reads the system name for display on this device only. Turn it off to hide the name again. No account, pairing, network service, background agent or sharing permission is required. Closing the app ends the session.

### Plan a deployment

Open **Inventory** on Android or **Inventory & deployment estimate** on Ubuntu (Ctrl+I). Check the target device locally. Inventory stays on that device even after pairing. Closing the planner discards the example and edits. Nothing downloads or installs.

The sample site uses 5 MB of LAN copy, 2 MB of extra workspace, 5 MB installed and a 64 MB RAM budget. These are editable assumptions. Enter whole decimal MB and optional effective Mbps per path. Choose the ABI of the required runtime. On Android use the ABI of the running companion process. Press **Calculate estimate** on Android. Ubuntu updates as you type.

- Temporary peak includes the download and LAN copy staged together with extra workspace and the final files. For example, 3000 MB downloaded, 500 MB copied, 500 MB of workspace and 6000 MB installed require 10000 MB free. No traffic is generated.
- Estimated transfer time adds the two sequential transfers, each rounded up to seconds (MB × 8 ÷ Mbps). At 80 and 40 Mbps the example takes 400 seconds before installation. A missing required speed gives Unknown. Link estimates describe the default network and do not measure actual throughput.
- Incompatible runtime ABI, insufficient peak space or insufficient available RAM block the plan. Missing capacity leaves it undecided. Check permissions separately before any future deployment. Free space or RAM can change after refresh.
- Android reads network state with ACCESS_NETWORK_STATE and reports LAN permission, battery, charging and OS thermal status. Ubuntu checks home write access, default interface speed, battery status and CPU package temperature where available. Unknown indicates a missing reading. Neither platform probes other devices.

### Pair two devices

1. Open **Devices** on each machine. Both must be on the same trusted private IPv4 subnet. On Android 17 or later, allow local network access when you choose to use it. You can deny it and keep using the home screen.
2. Select the Wi-Fi or Ethernet address for this network. Pick **Host** on the receiving device and **Controller** on the other. **Hybrid** supports both directions. Roles last only for this session.
3. On the host select **Open pairing**. It accepts one request for two minutes. On the controller select **Find hosts** and choose the host address, or enter the IPv4 address shown by the host. Select **Pair**.
4. Look at both screens. Enter the six digits from the other screen on each device and press **Confirm** on both within two minutes. The two codes are directional. Cancel if you cannot verify the other screen. A wrong or expired code ends the attempt. Open pairing again to retry.
5. Check **Trusted devices** for the new entry. To reconnect later, enable the same roles, select **Use address** or find or enter the host’s new IP, then select **Reconnect**. Verification uses the paired key. The address is only a hint. A successful check ends after verification.

**Stop LAN** closes the listener and cancels pairing. Returning home also stops LAN access. On Android, leaving the Devices activity stops networking, including when the activity is recreated. Trust survives restarts. **Revoke** removes a peer locally even with LAN access off. Remove the old entry on both devices before pairing again. Trust grants no file, shell, control, microphone or camera permissions.

If discovery is blocked, try the manual address. Guest networks, client isolation and host firewalls can prevent connections. Discovery uses an anonymous UDP query and response on port 42561. Pairing and reconnect use TCP on that port. Keep it on the local network. Do not forward this port. On Android, a denied permission can be changed in system settings.

The shared Rust library uses Noise XX via snow. The app derives the codes locally from the handshake and exchanges encrypted decisions. It keeps a private identity key and trusted public keys with last addresses in the app data directory. Never share that directory or include it in diagnostics. To reset this device, stop and close Latilume, then clear Android app storage or remove only the Ubuntu app’s `pairing` directory under `$XDG_DATA_HOME/org.latilume.desktop` (normally `~/.local/share/org.latilume.desktop`). This removes all trust and requires pairing again.

### Ubuntu x86-64

From a successful **Ubuntu** run on `dev`, extract the `ubuntu-amd64-<commit>` artifact. From the extracted directory run

```sh
sha256sum -c SHA256SUMS
sudo apt install ./Latilume_0.3.0_amd64.deb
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

From the repository root run `cargo test --locked --manifest-path lan/Cargo.toml` for pairing, discovery, changed addresses, expiry, denied peers and revocation using loopback sockets. Run `cargo clippy --locked --manifest-path lan/Cargo.toml --all-targets -- -D warnings` for lint. The optional emulator test feature requires a disposable hosted peer and is driven by Android CI.

### Android 11 and later

Build and test with [Android CI](.github/workflows/android.yml) on GitHub-hosted runners. Check the run's commit and both emulator results. The hosted native jobs package arm64-v8a, armeabi-v7a, x86 and x86_64 libraries. The emulators use x86_64. Android builds and tests stay on hosted runners. The `android-debug-<commit>` artifact contains the test APK, commit and SHA-256 checksum. The separate emulator artifacts contain the private home screenshot, cold launch duration and app memory after 15 seconds idle. Download within 14 days. No local Android development tools are needed.

For an authorized device test, verify the extracted artifact with `sha256sum -c SHA256SUMS` before transferring the APK. Open the verified file in Android's installer. If you temporarily enable installation from that source, disable it afterwards. Use Settings → Apps → Latilume → Uninstall to remove it. A different CI debug signing key may require uninstalling the earlier test build first. Uninstalling deletes the device identity and paired devices. Revoke old trust on other devices. These are test packages only.

### Verification

See [the active checkpoint](docs/DEV-STATE.md) and [v0.3.0 evidence](docs/verification/v0.3.0.md). A successful setup check verifies repository layout only.
