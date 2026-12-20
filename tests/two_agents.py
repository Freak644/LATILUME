"""Exercise two real, separate local status processes without sharing device data."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def start(binary, root):
    return subprocess.Popen(
        [binary, "status"], env={**os.environ, "HOME": str(root)},
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
    )


def result(process):
    output, errors = process.communicate(timeout=10)
    assert process.returncode == 0 and not errors
    status = json.loads(output)
    assert set(status) == {"name", "memory", "storage"}
    assert status["name"] == "This computer"
    assert status["memory"]["total"] > 0
    return status["storage"]


with tempfile.TemporaryDirectory() as scratch:
    root = Path(scratch)
    peer = root / "peer"
    first = start(sys.argv[1], root)
    second = start(sys.argv[1], peer)
    assert first.pid != second.pid
    assert result(second) is None
    assert result(first)["total"] > 0
    peer.mkdir()
    assert result(start(sys.argv[1], peer))["total"] > 0
    print("PASS: isolated status, unavailable storage and recovery")
