# Latilume

## v1 workspace

On Ubuntu, **All tools** lists implemented and planned tools. Press **Ctrl+K** to search. Pin a tool to show it on Overview. **Settings → Advanced network settings** exposes interface and role selection while LAN is off. On Android, **Home**, **Devices**, **Files** and **Tools** are available from the bottom bar.

Pair a controller in **Devices**, then review its file access on the host. On Ubuntu open **Permissions → Approved libraries**. On Android choose **Allow shared storage access** and then **Volume permissions** for that controller. Start with read access. Select file changes, deletion, exclusions or future SD cards only where offered and needed. **Remember for this controller** saves the scope on the host. Ubuntu uses the active NetworkManager profile when available. Android checks the current OS network connection and boot. Review grants after the network identity changes. A host without an identifiable network offers session-only access. Pause Android sharing in the notification or use **Stop LAN**. Remove trust with **Devices → Revoke**.

In Ubuntu **Files**, open the paired host and select **Connect / refresh**. Open an approved volume before queuing a file. Keyboard copy, cut and paste work between focused file panes. In **FTP Server**, each paired host reports its own status. A remote request requires fresh confirmation on the host. The host retains its local Stop control.



### Reveal the power you already own.

🌐 An open-source, cross-platform ecosystem for turning
your existing computers and smartphones into personal
infrastructure.

🚧 Currently under development.

## v1.0.0 · encrypted multi-host files and LAN hosting

### Transfer files between Ubuntu and Android

1. Pair the devices as described below. On the phone with LAN off, open **Devices → My shared folders**. Choose **Inbox** or **Projects** to import a document using Android’s picker. Tap a file to export it. Files in these two folders are private app data. Uninstalling or resetting the app erases them.
2. On Android choose **Devices → Set up as a host → Share files** under the intended controller. Check the device ID. Select one folder and a quota in decimal MB. Sharing starts read-only. Uploads, rename and restore need write permission. Replacing files and moving them to trash also need the trash permission. Staged files and trash use quota. Hosting and pairing grant no file access.
3. Keep the phone on Devices. In Ubuntu choose **Devices → Use this device as a controller**, reconnect if the phone address changed, then select **Files → Choose local folder**. Choose a dedicated folder without private documents. The two panes show filesystem capacity and free space separately from the phone’s quota. Use **Connect / refresh** to check current access, **Reload roots** to return to the top, and **Up** to go back one level. Links, special files, reserved names, invalid UTF-8 and very large directories can prevent operations.
4. Sort by name or size. Enter a name, then choose **New folder** or **Rename** on the intended item. Use **Upload**, **Download**, **Move** or drag an item across panes. The destination is the folder displayed in the opposite pane when queued. Conflicts default to Skip. Keep both creates a different name. Replace permits overwriting matching files after verification. Extra files in an existing destination folder prevent a verified move.
5. Set the bandwidth limit in KiB/s before starting the queue. Pause or cancel between blocks. Transfers use the authenticated encrypted channel, staged writes and SHA-256 checks. Completed files in a cancelled folder operation remain. Cancelling discards the current partial when connected. A move sends the original to reversible trash only after checking the complete destination and rechecking the source. **Restore** requires the old name to be free. Keep a separate backup.
6. The Ubuntu queue stores relative names, device and folder IDs and progress locally. After interruption, grant the same phone folder, reopen the same Ubuntu folder and select **Resume / retry**. A changed source can require cancelling and starting again. Clear finished entries. If quota is exhausted, cancel partial uploads or regrant with enough space. Do not edit staging files while transferring.
7. **Stop sharing** or leaving Devices ends phone file access. **Stop LAN** also ends hosting. Close the Ubuntu workspace to release its folder. A v0.4.0 peer can pair and host but cannot grant file access. Upgrade both ends if the file channel is denied.

### Work with several hosts

On each Android host, grant native access as above. On Ubuntu select Host or Hybrid and use **Share a folder with this device** under the trusted controller. Choose a dedicated folder in the system picker. Desktop grants default to read only with a 500 MB quota. **Stop sharing** revokes the grant.

On the Ubuntu controller open **Files** for each device. You can open eight or more panels concurrently. Each panel has its own listings, paths, access status, errors and queue. Select **Connect / refresh** to retry an interrupted panel. If the address changed, reconnect the device first. Changing the left pane switches queues. Return to the same pair of hosts to resume saved transfers.

For a cross-host transfer, choose another trusted host in **Left pane** and refresh. The controller relays bounded blocks over two authenticated, encrypted native sessions. Select the destination folder, queue a copy or move and start the queue. Leave the controller running until verification completes. Individual devices can refuse writes or revoke access independently. File operations never require FTP.

### Offer a folder to an external FTP client

**FTP sends credentials, filenames and contents unencrypted.** Use only on an isolated trusted LAN with a unique temporary password. The integrated server is off by default. It never requests router port forwarding. Do not forward its ports. Anyone with the credentials on that LAN can use the granted permissions.

1. On the host open **Devices**, select a trusted local IPv4 interface and choose **Host** or **Hybrid**. On Ubuntu open **FTP Server → Select FTP folder**. On Android open **FTP server**, allow notifications and select Inbox or Projects. To share a whole user volume, choose **Allow shared storage access**, review Android’s special-access setting, then select Internal shared storage or the mounted SD card in the FTP dialog. Inbox and Projects also support individual imports and exports without whole-volume permission.
2. Choose a username, password of 12–128 bytes, port (default 2121) and limit (1–16 clients). Usernames accept letters, digits, underscore, dot and hyphen. Anonymous access is disabled. Leave write access off unless the client may replace and permanently delete data. FTP writes have no native trash or native share quota. Use a dedicated folder and keep backups.
3. Accept the warning and start. To request activation from Ubuntu use **Files → Request unencrypted FTP access**. The paired request displays the requester on the host for two minutes. The host must approve locally by starting the server. The request cannot choose credentials, grant access or start the server unattended.
4. Enter the displayed address in a standard external FTP client. Use passive mode, binary transfers and the configured credentials. The firewall must allow the control port and negotiated passive connections from the same LAN client. The client must support REST for offset recovery. Resume uploads with the same filename and unchanged source, or restart from zero. A clean end of the data stream is treated as transfer completion. Verify important copies independently.
5. Watch client IDs, direction and byte counts, review the bounded event log or choose **Disconnect**. Use **Stop FTP** at any time. Start again with the current settings or change them. **Stop LAN** also closes all grants. Closing the desktop application stops its server. Android keeps a visible foreground notification with a Stop action while serving. Notification or network permission loss, changing networks, low memory, force-stop and OS termination can interrupt service. Reopen Devices to start again.

The Ubuntu package includes its native server and uses Zenity for the folder picker. See the [dependency inventory](docs/dependencies.md). Run `cargo test --locked --manifest-path lan/Cargo.toml` with Python 3 installed for disposable loopback interoperability and multi-host tests.

### Upgrade and recovery

Export important phone files, restore wanted trash, finish or cancel pending transfers, stop LAN access and close both apps first. Install the verified Ubuntu package over the existing one. Android permits an in-place upgrade only with a matching signer. The disposable runner debug key can change between builds. If the system requires uninstalling first, export everything before removal and pair again afterwards. For rollback reinstall the verified earlier Ubuntu package using apt’s `--allow-downgrades` option or uninstall and reinstall an earlier Android test build after exporting. v0.4.0 has no shared-folder UI. Never copy the private identity between devices.

### Local overview

Open Latilume to see available memory and storage. Bars show the **available** fraction. Storage refers to the filesystem containing your home directory on Ubuntu and the app data directory on Android. Select **Refresh** to take another reading. An inaccessible resource shows **Unavailable**. Check that the filesystem is mounted and try again.

Leave **Show system name** unchecked to use “This computer” or “This phone.” Turning it on reads the system name for display on this device only. Turn it off to hide the name again. No account, pairing, network service, background agent or sharing permission is required. An approved Android hosting session continues independently of the controller and Devices screen.

### Host a page from Ubuntu

1. Install matching builds. Pair the two devices once using the steps below. Use a trusted private IPv4 network without client isolation. The bundled Rust server requires no separate runtime, Termux or debugging setup.
2. On the phone select **Devices → Set up as a host** on the right interface. Under the trusted controller choose **Allow hosting**. Enable notifications if requested, then press **Allow hosting** again. Check the controller identity and choose **Allow session**. Keep the notification visible. This grants that controller permission to serve one static page at a time until the session ends.
3. On Ubuntu select **Web Hosting → Website** under the paired phone. If its address changed, reconnect using the new address first. Review the sample or select one standalone UTF-8 HTML file up to 48,000 bytes. Inline CSS and embedded data images work. Scripts, external assets and forms are blocked. Do not include secrets.
4. Review the payload size and port, then press **Start site**. The phone checks memory before consent. The minimum free RAM check is 4 MB, not a measured peak. The encrypted control connection verifies the selected peer and page integrity. No download or disk staging is required. The browser URL serves **unencrypted public HTTP to clients on the selected subnet**. Never forward it to the internet.
5. Fetch the displayed URL from another LAN client. Status includes listener health, requests served and recent events. A running listener alone cannot prove external reachability. Close Ubuntu and leave the phone app. Reopen the controls and press **Refresh status** to reconnect. Repeating Start with identical content and port is safe.
6. **Stop site** on Ubuntu clears the page and leaves the grant ready. **Stop LAN** or **Stop hosting** in the phone notification clears the page, ends the grant and closes LAN access. Revoke the controller on the phone to remove trust too. Removing a peer on Ubuntu alone cannot stop an independent phone job.

For a busy port choose another between 1024 and 65535 except 42561. Stop the current site before replacing it. On network loss check the phone and reauthorize if needed. A lost response can leave a site running. Check status before retrying. Process death, reboot and OS restrictions can end the in-memory session. There is no automatic restart. Test screen-off operation on the target before relying on it. The user-started [special-use foreground service](https://developer.android.com/develop/background-work/services/fgs/service-types) requires review before store distribution.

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

**Stop LAN** closes the listener and cancels pairing. Desktop page navigation keeps LAN and open file panels active. Android foreground sharing services keep their visible notification while active. A separately authorized Android hosting session stays active until ended. Trust survives restarts. **Revoke** removes a peer locally even with LAN access off. Remove the old entry on both devices before pairing again. Trust grants no file, shell, control, microphone or camera permissions.

If discovery is blocked, try the manual address. Guest networks, client isolation and host firewalls can prevent connections. Discovery uses an anonymous UDP query and response on port 42561. Pairing and reconnect use TCP on that port. Keep it on the local network. Do not forward this port. On Android, a denied permission can be changed in system settings.

The shared Rust library uses Noise XX via snow. The app derives the codes locally from the handshake and exchanges encrypted decisions. It keeps a private identity key and trusted public keys with last addresses in the app data directory. Never share that directory or include it in diagnostics. To reset this device, stop and close Latilume, then clear Android app storage or remove only the Ubuntu app’s `pairing` directory under `$XDG_DATA_HOME/org.latilume.desktop` (normally `~/.local/share/org.latilume.desktop`). This removes all trust and requires pairing again.

### Ubuntu x86-64

From a successful **Ubuntu** run on `testing` for the verified version, extract the `ubuntu-amd64-<commit>` artifact. From the extracted directory run

```sh
sha256sum -c SHA256SUMS
sudo apt install ./Latilume_1.0.0_amd64.deb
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

See [the active checkpoint](docs/DEV-STATE.md) and [v1.0.0 evidence](docs/verification/v1.0.0.md). A successful setup check verifies repository layout only.
