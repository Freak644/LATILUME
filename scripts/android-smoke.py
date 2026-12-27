"""Hosted, disposable emulator only. Never collect a phone's UI or logcat."""
import http.client
import ftplib
import os
import re
import socket
import subprocess
import tempfile
import time
import xml.etree.ElementTree as ET
from pathlib import Path

serial = os.environ.get("ANDROID_SERIAL", "")
if os.environ.get("GITHUB_ACTIONS") != "true" or not re.fullmatch(r"emulator-\d+", serial):
    raise SystemExit("Requires a GitHub Actions emulator")
package = "org.latilume.app"


def adb(*args):
    return subprocess.check_output(["adb", "-s", serial, *args], timeout=60).decode()


def shell(*args):
    return adb("shell", *args)


def screen():
    # Keep transient UI content on the disposable emulator and in memory only.
    path = f"/data/local/tmp/latilume-{time.monotonic_ns()}.xml"
    try:
        shell("uiautomator", "dump", path)
        if shell(f"test -s {path} && echo ready || true").strip():
            return ET.fromstring(shell("cat", path))
    finally:
        shell("rm", "-f", path)
    time.sleep(1)
    return None


def home(landscape=False, show_name=False):
    required = {"local only", "memory"}
    if not show_name:
        required.add("this phone")
    if not landscape:
        required.update({"device storage", "show system name", "refresh"})
    for _ in range(8):
        tree = screen()
        if tree is None:
            continue
        if tree.get("rotation") not in (("1", "3") if landscape else ("0", "2")):
            time.sleep(1)
            continue
        labels = {
            node.get("text", "").strip().casefold(): node
            for node in tree.iter() if node.get("package") == package
        }
        if required <= labels.keys():
            if not landscape:
                assert sum("available of" in text for text in labels) == 2
                assert labels["show system name"].get("checked") == str(show_name).lower()
            return labels
        time.sleep(1)
    raise AssertionError(f"Home did not settle with required controls (landscape={landscape})")


def tap(node):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", node.get("bounds")))
    shell("input", "tap", str((x1 + x2) // 2), str((y1 + y2) // 2))


def rotate(value):
    # Android releases expose different WindowManager verbs. Verify the
    # resulting orientation in home() even if the command returned success.
    shell("settings", "put", "system", "user_rotation", value)
    shell(f"wm user-rotation lock {value} || wm set-user-rotation lock {value}")


def launch():
    result = shell("am", "start", "-W", "-n", package + "/.MainActivity")
    assert "Status: ok" in result
    return result


def devices(*required):
    for _ in range(12):
        tree = screen()
        if tree is None:
            time.sleep(1)
            continue
        nodes = [node for node in tree.iter() if node.get("package") == package]
        labels = {node.get("text", "").strip().casefold(): node for node in nodes}
        for node in nodes:
            if node.get("class") == "android.widget.EditText":
                hint = (node.get("hint") or "").strip().casefold()
                if hint:
                    labels[hint] = node
                labels.setdefault("search tools", node)
                labels["field"] = node
            if node.get("class") == "android.widget.Spinner":
                labels["network selector"] = node
        missing = [r for r in required if r not in labels]
        if not missing:
            return labels
        time.sleep(1)
    raise AssertionError("Missing device controls: " + ", ".join(missing))


def type_in(field, value):
    tap(field)
    # Send only the fixture IPv4 address or a transient numeric code via stdin.
    # Never put verification digits in command arguments or assertion output.
    assert re.fullmatch(r"[0-9.]+", value)
    subprocess.run(
        ["adb", "-s", serial, "shell", "-T"],
        input=f"input text {value}\ninput keyevent 66\n".encode(),
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True, timeout=15,
    )


def forwarded_host():
    # Console redir targets the virtual Ethernet guest. Outbound pairing
    # also works on Wi-Fi, so successful pairing alone cannot verify this.
    ethernet = "10.0.2.15"
    controls = devices("set up as a host")
    if ethernet not in controls:
        tap(controls["network selector"])
        tap(devices(ethernet)[ethernet])
    tap(devices("set up as a host", ethernet)["set up as a host"])
    devices("host · " + ethernet, "allow hosting")


def hosting(control):
    tap(devices("stop lan")["stop lan"])
    forwarded_host()
    tap(devices("share files")["share files"])
    write = "allow uploads, rename and restore"
    tap(devices(write)[write])
    tap(devices("share folder")["share folder"])
    devices("sharing inbox", "stop sharing")
    tap(devices("allow hosting")["allow hosting"])
    tap(devices("allow session")["allow session"])
    devices("lan hosting · ready")
    for rule in ("tcp:42562:42561", "tcp:18081:18080"):
        result = adb("emu", "redir", "add", rule)
        assert "KO:" not in result, "Emulator console rejected TCP redirection"
    control.sendall(b"S")
    assert control.recv(5, socket.MSG_WAITALL) == b"alive"
    devices("lan hosting · running")
    shell("input", "keyevent", "KEYCODE_BACK")
    devices("lan hosting enabled")
    shell("input", "keyevent", "KEYCODE_HOME")
    time.sleep(2)
    client = http.client.HTTPConnection("127.0.0.1", 18081, timeout=10)
    client.request("GET", "/")
    response = client.getresponse()
    assert response.status == 200 and b"Latilume fixture" in response.read()
    client.close()
    control.sendall(b"T")
    assert control.recv(5, socket.MSG_WAITALL) == b"ended"
    launch()
    tap(devices("devices")["devices"])
    tap(devices("stop lan")["stop lan"])
    devices("lan access is off.")
    time.sleep(2)
    assert "Success" in adb("install", "-r", "apk/app-debug.apk")
    launch()
    tap(home()["devices"])
    tap(devices("my shared folders")["my shared folders"])
    devices("done", "folder · projects")
    tap(devices("folder · inbox")["folder · inbox"])
    devices("verified.txt")
    tap(devices("done")["done"])
    tap(devices("use this device as a controller")["use this device as a controller"])
    print("PASS: encrypted file, reinstall preservation, explicit hosting, independent HTTP fetch and remote stop")


def pair_on_runner(legacy=False):
    with tempfile.TemporaryDirectory() as directory, socket.socket(socket.AF_UNIX) as listener:
        listener.bind(directory + "/control")
        listener.listen(1)
        listener.settimeout(60)
        proc = subprocess.Popen(
            ["cargo", "test", "--locked", "--offline", "--manifest-path", "lan/Cargo.toml",
             "--features", "emulator-test", "--lib", "tests::emulator_peer", "--", "--exact"],
            env={**os.environ, "PAIRING_FIXTURE": directory},
        )
        try:
            control, _ = listener.accept()
            with control:
                control.settimeout(90)
                assert control.recv(5, socket.MSG_WAITALL) == b"ready"
                type_in(devices("field")["field"], "10.0.2.2")
                tap(devices("pair")["pair"])
                other_code = control.recv(6, socket.MSG_WAITALL).decode()
                view = devices("field", "confirm")
                own_code = next(text for text in view if re.fullmatch(r"[0-9]{6}", text))
                control.sendall(own_code.encode())
                type_in(view["field"], other_code)
                tap(devices("confirm")["confirm"])
                assert control.recv(5, socket.MSG_WAITALL) == b"saved"
                tap(devices("use address", "revoke")["use address"])
                tap(devices("reconnect")["reconnect"])
                assert control.recv(5, socket.MSG_WAITALL) == b"again"
                if legacy:
                    control.sendall(b"L")
                    tap(devices("stop lan")["stop lan"])
                    devices("lan access is off.", "revoke")
                else:
                    hosting(control)
                    tap(devices("revoke")["revoke"])
                    devices("device trust revoked.", "no paired devices yet.")
            assert proc.wait(timeout=15) == 0
        finally:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=10)


def exercise_workspace():
    tap(home()["tools"])
    # On API 30 the nav tap sometimes fails to bring ToolsActivity forward;
    # fall back to an explicit activity launch if the screen does not settle.
    for _ in range(5):
        tree = screen()
        if tree is not None:
            nodes = [n for n in tree.iter() if n.get("package") == package]
            if any(n.get("text", "").strip().casefold() == "all tools" for n in nodes):
                break
        time.sleep(1)
    else:
        shell("am", "start", "-n", package + "/.ToolsActivity")
        time.sleep(2)
    tools = devices("all tools", "search tools", "files", "ftp server")
    tap(tools["files"])
    devices("done", "folder · inbox", "folder · projects")
    shell("input", "keyevent", "KEYCODE_BACK")
    tap(devices("home")["home"])
    home()
    print("PASS: compact Tools navigation and local Files")


def exercise_inventory():
    tap(home()["inventory"])
    controls = devices("deployment estimate", "hardware inventory")
    summary = next(label for label in controls if "temporary peak" in label)
    for label in ("fits current capacity", "download · 0 mb", "lan copy · 5 mb",
                  "temporary peak · 12 mb", "final size · 5 mb", "expected ram · 64 mb",
                  "estimated transfer time · unknown"):
        assert label in summary, "Missing deployment estimate field"
    assert any("available ram" in text and "lan permission" in text for text in controls)
    shell("input", "keyevent", "KEYCODE_BACK")
    home()
    print("PASS: local hardware inventory and offline estimate")


def background_ftp():
    # The disposable emulator uses a random in-app password. Never read it.
    tap(devices("set up as a host", "10.0.2.15")["set up as a host"])
    tap(devices("ftp server")["ftp server"])
    tap(devices("trust lan and start")["trust lan and start"])
    devices("stop ftp")
    assert "KO:" not in adb("emu", "redir", "add", "tcp:22121:2121")
    shell("input", "keyevent", "KEYCODE_BACK")
    devices("lan hosting enabled")
    shell("input", "keyevent", "KEYCODE_HOME")
    time.sleep(3)
    assert "FtpService" in shell("dumpsys", "activity", "services", package)
    with ftplib.FTP(timeout=8) as external:
        assert external.connect("127.0.0.1", 22121).startswith("220")
        try:
            external.login()
        except ftplib.error_perm:
            pass
        else:
            raise AssertionError("Anonymous login accepted")
    launch()
    tap(devices("devices")["devices"])
    tap(devices("stop ftp")["stop ftp"])
    devices("ftp server")
    tap(devices("stop lan")["stop lan"])
    devices("lan access is off.")
    print("PASS: foreground FTP survives Home, blocks anonymous login and stops")


def exercise_devices():
    if int(os.environ["API"]) >= 33:
        shell("pm", "grant", package, "android.permission.POST_NOTIFICATIONS")
    tap(home()["devices"])
    if int(os.environ["API"]) >= 37:
        denied = devices("allow local network access", "lan access is off.")
        assert "set up as a host" not in denied
        shell("input", "keyevent", "KEYCODE_BACK")
        home()
        shell("pm", "grant", package, "android.permission.ACCESS_LOCAL_NETWORK")
        tap(home()["devices"])
    tap(devices("set up as a host", "use this device as a controller", "use both")["set up as a host"])
    tap(devices("open pairing")["open pairing"])
    tap(devices("cancel pairing")["cancel pairing"])
    tap(devices("stop lan")["stop lan"])
    tap(devices("use this device as a controller")["use this device as a controller"])
    pair_on_runner()
    tap(devices("stop lan")["stop lan"])
    devices("lan access is off.", "no paired devices yet.")
    background_ftp()
    shell("input", "keyevent", "KEYCODE_BACK")
    home()
    print("PASS: opt-in roles, pairing with Linux, reconnect, revoke and stop")


out = Path("evidence")
out.mkdir(exist_ok=True)
assert shell("getprop", "ro.kernel.qemu").strip() == "1"
assert shell("getprop", "ro.build.version.sdk").strip() == os.environ["API"]
# Only on the disposable emulator, before launch or any pairing.
shell("svc", "wifi", "disable")
for _ in range(30):
    if "10.0.2.15/" in shell("ip", "-4", "addr", "show"):
        break
    time.sleep(1)
else:
    raise AssertionError("Emulator console redirection requires guest Ethernet")
assert "Success" in adb("install", "apk/app-debug.apk")
shell("wm", "size", "1080x2200")
shell("wm", "density", "360")
shell("settings", "put", "system", "accelerometer_rotation", "0")
rotate("0")
time.sleep(3)
shell("am", "force-stop", package)
start = time.monotonic()
cold = launch()
elapsed = round((time.monotonic() - start) * 1000)
total = re.search(r"TotalTime:\s*(\d+)", cold)
startup = total[1] if total else "unavailable"
tap(home()["refresh"])
home()
time.sleep(15)
memory = shell("dumpsys", "meminfo", package)
reading = re.search(r"TOTAL PSS:\s*(\d+)", memory) or re.search(r"(?m)^\s*TOTAL\s+(\d+)", memory)
assert reading and int(reading[1]) > 0, "Missing process memory reading"
metrics = (
    f"api={os.environ['API']} android_total_ms={startup} "
    f"host_am_start_wait_ms={elapsed} idle_15s_pss_kib={reading[1]}"
)
print(metrics)
(out / "metrics.txt").write_text(metrics + "\n")
(out / "home.png").write_bytes(subprocess.check_output(["adb", "-s", serial, "exec-out", "screencap", "-p"]))
tap(home()["show system name"])
home(show_name=True)
shell("input", "keyevent", "KEYCODE_HOME")
shell("am", "force-stop", package)
launch()
home()
rotate("1")
time.sleep(2)
home(landscape=True)
rotate("0")
home()
shell("input", "keyevent", "KEYCODE_SLEEP")
time.sleep(2)
shell("input", "keyevent", "KEYCODE_WAKEUP")
shell("wm", "dismiss-keyguard")
home()
exercise_workspace()
exercise_inventory()
exercise_devices()
assert "Success" in adb("uninstall", package)


def stored_identity():
    launch()
    tap(home()["devices"])
    devices("lan access is off.", "revoke")
    # Compare only in memory. Never print or archive private app data.
    result = shell("run-as", package, "sha256sum", "no_backup/pairing/devices.json")
    return result.split()[0]


assert "Success" in adb("install", "previous/app-debug.apk")
if int(os.environ["API"]) >= 37:
    shell("pm", "grant", package, "android.permission.ACCESS_LOCAL_NETWORK")
launch()
tap(home()["devices"])
tap(devices("controller")["controller"])
pair_on_runner(legacy=True)
shell("am", "force-stop", package)
before = stored_identity()
assert "Success" in adb("install", "-r", "apk/app-debug.apk")
if stored_identity() != before:
    raise AssertionError("Upgrade changed the phone identity")
assert "Success" in adb("install", "-r", "-d", "previous/app-debug.apk")
if stored_identity() != before:
    raise AssertionError("Rollback changed the phone identity")
assert "Success" in adb("uninstall", package)
print("PASS: v0.4.0 upgrade, debug rollback and identity preservation")
