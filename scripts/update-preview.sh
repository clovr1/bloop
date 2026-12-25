#!/bin/sh
# Installs or updates the newest preview build of Bloop on Windows (run it in Git Bash):
#     sh scripts/update-preview.sh
# or, without the repository:
#     curl -fsSL https://raw.githubusercontent.com/clovr1/bloop/v2-visual-motion/scripts/update-preview.sh | sh
# It closes the running preview, downloads the newest build from the "preview" pre-release, puts it in %LOCALAPPDATA%\BloopPreview and starts it.
# Your settings stay (they live in %APPDATA%\DynamicIsland). Nothing here touches an installed, released Bloop.
set -e
dir="${LOCALAPPDATA:-$HOME/AppData/Local}/BloopPreview"
exe="$dir/Bloop-preview.exe"
url="https://github.com/clovr1/bloop/releases/download/preview/Bloop-preview.exe"
mkdir -p "$dir"
echo "Closing the running preview (if any)..."
taskkill //F //IM Bloop-preview.exe >/dev/null 2>&1 || true
sleep 1
echo "Downloading the newest build..."
curl -fL --retry 3 -o "$exe.new" "$url"
mv -f "$exe.new" "$exe"
echo "Starting it..."
if command -v cygpath >/dev/null 2>&1; then w="$(cygpath -w "$exe")"; else w="$exe"; fi
cmd //c start "" "$w"
echo "Done: $w"
