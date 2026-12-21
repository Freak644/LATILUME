#!/usr/bin/env bash
# Run only inside a private headless compositor on a disposable runner.
set -euo pipefail
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR=$(mktemp -d)
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
export GDK_BACKEND=wayland WEBKIT_DISABLE_DMABUF_RENDERER=1
sway -c /dev/null &
compositor=$!
trap 'kill "$compositor" 2>/dev/null || true' EXIT
export WAYLAND_DISPLAY=wayland-1
for _ in {1..40}; do
  for socket in "$XDG_RUNTIME_DIR"/wayland-*; do
    if [[ -S "$socket" ]]; then
      export WAYLAND_DISPLAY="${socket##*/}"
      break 2
    fi
  done
  sleep .25
done
test -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY"
latilume &
app=$!
for _ in {1..20}; do
  sleep 1
  kill -0 "$app"
  grim "$XDG_RUNTIME_DIR/home.png"
  tesseract "$XDG_RUNTIME_DIR/home.png" "$XDG_RUNTIME_DIR/home" 2>/dev/null
  if grep -qi 'This computer' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Local only' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Memory' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Home storage' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'available' "$XDG_RUNTIME_DIR/home.txt"; then
    cp "$XDG_RUNTIME_DIR/home.png" evidence/ubuntu-home.png
    # Exercise the installed Devices view without enabling LAN access.
    wtype -k Tab -k Return
    for _ in {1..10}; do
      sleep 1
      grim "$XDG_RUNTIME_DIR/devices.png"
      tesseract "$XDG_RUNTIME_DIR/devices.png" "$XDG_RUNTIME_DIR/devices" 2>/dev/null
      if grep -qi 'Private by default' "$XDG_RUNTIME_DIR/devices.txt" &&
         grep -qi 'Trusted devices' "$XDG_RUNTIME_DIR/devices.txt"; then
        kill "$app"
        exit 0
      fi
    done
    echo "Could not verify the default Devices view" >&2
    exit 1
  fi
done
echo "The installed app did not show the private home and resource cards" >&2
exit 1
