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


def home():
    for _ in range(8):
        shell("uiautomator", "dump", "/data/local/tmp/home.xml")
        tree = ET.fromstring(shell("cat", "/data/local/tmp/home.xml"))
        labels = {node.get("text"): node for node in tree.iter() if node.get("package") == package}
        required = {"Local only", "This phone", "Memory", "Device storage"}
        if required <= labels.keys():
            assert sum("available of" in text for text in labels) == 2
            return labels
        time.sleep(1)
    raise AssertionError("Private home screen missing")


def tap(node):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", node.get("bounds")))
    shell("input", "tap", str((x1+x2)//2), str((y1+y2)//2))


def launch():
    result = shell("am", "start", "-W", "-n", package + "/.MainActivity")
    assert "Status: ok" in result
    return result


out = Path("evidence")
out.mkdir(exist_ok=True)
assert shell("getprop", "ro.kernel.qemu").strip() == "1"
assert shell("getprop", "ro.build.version.sdk").strip() == os.environ["API"]
assert "Success" in adb("install", "apk/app-debug.apk")
shell("settings", "put", "system", "accelerometer_rotation", "0")
shell("settings", "put", "system", "user_rotation", "0")
shell("am", "force-stop", package)
cold = launch()
startup = int(re.search(r"TotalTime:\s*(\d+)", cold)[1])
labels = home()
assert labels["Show system name"].get("checked") == "false"
tap(labels["Refresh"])
home()
time.sleep(15)
pss = int(re.search(r"TOTAL PSS:\s*(\d+)", shell("dumpsys", "meminfo", package))[1])
assert pss > 0
metrics = f"api={os.environ['API']} cold_start_ms={startup} idle_15s_pss_kib={pss}"
print(metrics)
(out / "metrics.txt").write_text(metrics + "\n")
(out / "home.png").write_bytes(subprocess.check_output(["adb", "-s", serial, "exec-out", "screencap", "-p"]))
tap(home()["Show system name"])
time.sleep(1)
shell("input", "keyevent", "KEYCODE_HOME")
shell("am", "force-stop", package)
launch()
assert home()["Show system name"].get("checked") == "false"
shell("settings", "put", "system", "user_rotation", "1")
time.sleep(2)
assert "Local only" in home()
shell("settings", "put", "system", "user_rotation", "0")
shell("input", "keyevent", "KEYCODE_SLEEP")
time.sleep(2)
shell("input", "keyevent", "KEYCODE_WAKEUP")
shell("wm", "dismiss-keyguard")
home()
assert "Success" in adb("uninstall", package)
