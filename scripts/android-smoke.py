"""Hosted, disposable emulator only. Never collect a phone's UI or logcat."""
import os
import re
import subprocess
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


def home(landscape=False, show_name=False):
    required = {"local only", "memory"}
    if not show_name:
        required.add("this phone")
    if not landscape:
        required.update({"device storage", "show system name", "refresh"})
    for _ in range(8):
        path = f"/data/local/tmp/latilume-{time.monotonic_ns()}.xml"
        shell("uiautomator", "dump", path)
        if not shell(f"test -s {path} && echo ready || true").strip():
            time.sleep(1)
            continue
        tree = ET.fromstring(shell("cat", path))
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


out = Path("evidence")
out.mkdir(exist_ok=True)
assert shell("getprop", "ro.kernel.qemu").strip() == "1"
assert shell("getprop", "ro.build.version.sdk").strip() == os.environ["API"]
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
assert "Success" in adb("uninstall", package)
