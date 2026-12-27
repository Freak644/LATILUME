"""Run on a second LAN client against the owner's Latilume sample site."""
import argparse
import http.client
import ipaddress
import time
from urllib.parse import urlsplit


def probe(host, port):
    client = http.client.HTTPConnection(host, port, timeout=8)
    try:
        client.request("GET", "/")
        response = client.getresponse()
        return response.status == 200 and b"Hello from my phone." in response.read(48001)
    except (OSError, http.client.HTTPException):
        return False
    finally:
        client.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=["charging", "unplugged", "charging-8h"])
    args = parser.parse_args()
    url = urlsplit(input("Sample site URL (kept out of logs) ").strip())
    try:
        host = ipaddress.IPv4Address(url.hostname)
        port = url.port
    except ValueError:
        parser.error("Expected IPv4 and a port")
    if (url.scheme != "http" or not port or port < 1024 or port == 42561 or
            not host.is_private or host.is_loopback or host.is_unspecified or host.is_reserved):
        parser.error("Use the phone's private LAN URL")
    start = time.monotonic()
    passed = 0
    samples = 481 if args.profile == "charging-8h" else 31
    for minute in range(samples):
        time.sleep(max(0, start + minute * 60 - time.monotonic()))
        before = time.monotonic()
        ok = probe(str(host), port)
        passed += int(ok)
        print(args.profile, minute, "PASS" if ok else "FAIL",
              round((time.monotonic() - before) * 1000), "ms", flush=True)
    print(f"{passed}/{samples} samples passed. Stop hosting on the phone and verify port closure.")
    return int(passed != samples)


if __name__ == "__main__":
    raise SystemExit(main())
