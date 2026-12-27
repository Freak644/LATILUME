#!/usr/bin/env bash
# Run only inside a private headless compositor on a disposable runner.
set -euo pipefail
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR=$(mktemp -d)
export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
export GDK_BACKEND=wayland WEBKIT_DISABLE_DMABUF_RENDERER=1
size="${LATILUME_SMOKE_SIZE:-1366x768}"
[[ "$size" =~ ^[0-9]+x[0-9]+$ ]]
printf 'output * mode --custom %s@60Hz\n' "$size" > "$XDG_RUNTIME_DIR/sway.conf"
sway -c "$XDG_RUNTIME_DIR/sway.conf" &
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
read_screen() {
  local path="$XDG_RUNTIME_DIR/$1"
  grim "$path.png"
  # Font and contrast differences can split cards into separate text blocks.
  for mode in 3 6 11; do
    tesseract "$path.png" stdout --psm "$mode" 2>/dev/null
  done > "$path.txt"
}
latilume &
app=$!
for _ in {1..20}; do
  sleep 1
  kill -0 "$app"
  read_screen home
  if grep -qi 'This computer' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Local only' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Memory' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'Home storage' "$XDG_RUNTIME_DIR/home.txt" &&
     grep -qi 'available' "$XDG_RUNTIME_DIR/home.txt"; then
    cp "$XDG_RUNTIME_DIR/home.png" evidence/ubuntu-home.png
    cp "$XDG_RUNTIME_DIR/home.png" "evidence/ubuntu-home-$size.png"
    # Let Wayland attach the virtual keyboard before navigating to Devices.
    # Keep it attached until WebKit receives the key releases.
    wtype -s 500 -M ctrl -k k -m ctrl -s 200 Devices -s 200 -k Tab -s 200 -k Return
    for _ in {1..10}; do
      sleep 1
      read_screen devices
      if grep -qi 'Private by default' "$XDG_RUNTIME_DIR/devices.txt" &&
         grep -qi 'Trusted devices' "$XDG_RUNTIME_DIR/devices.txt"; then
        cp "$XDG_RUNTIME_DIR/devices.png" "evidence/ubuntu-devices-$size.png"
        for title in Files "FTP Server" "All tools"; do
          wtype -s 500 -M ctrl -k k -m ctrl -s 200 -M ctrl -k a -m ctrl -s 120 "$title" -s 300 -k Return -s 300
          if [[ "$title" == "All tools" ]]; then
            expected="Filter tools"
          else
            expected="Set up LAN access"
          fi
          sleep 0.5
          read_screen tool
          grep -qi "$expected" "$XDG_RUNTIME_DIR/tool.txt"
          if [[ "$title" == Files ]]; then grep -qi "Accessible volumes" "$XDG_RUNTIME_DIR/tool.txt"; fi
          if [[ "$title" == "FTP Server" ]]; then grep -qi "FTP off" "$XDG_RUNTIME_DIR/tool.txt"; fi
          slug=${title// /-}
          cp "$XDG_RUNTIME_DIR/tool.png" "evidence/ubuntu-$slug-$size.png"
        done
        kill "$app"
        wait "$app" || true
        # Start a clean home view for the independent planner shortcut.
        latilume &
        app=$!
        for _ in {1..15}; do
          sleep 1
          kill -0 "$app"
          read_screen restart
          if grep -qi 'This computer' "$XDG_RUNTIME_DIR/restart.txt"; then
            wtype -s 500 -M ctrl -s 120 -k i -s 120 -m ctrl -s 300
            for _ in {1..8}; do
              sleep 1
              read_screen planner
              if grep -qi 'Hardware inventory' "$XDG_RUNTIME_DIR/planner.txt" &&
                 grep -qi 'Temporary peak' "$XDG_RUNTIME_DIR/planner.txt" &&
                 grep -qi 'Fits current capacity' "$XDG_RUNTIME_DIR/planner.txt"; then
                kill "$app"
                exit 0
              fi
            done
            break
          fi
        done
        echo "Could not verify hardware inventory and deployment estimate" >&2
        exit 1
      fi
    done
    echo "Could not verify the default Devices view" >&2
    exit 1
  fi
done
echo "The installed app did not show the private home and resource cards" >&2
exit 1
