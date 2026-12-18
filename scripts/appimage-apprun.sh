#!/usr/bin/env bash
# Puts AppRun in cargo-packager's tool cache with mode 0755, before `cargo packager -f appimage` (R-NF-1).
#
# cargo-packager 0.11.8 downloads AppRun only when the cache lacks it, and saves it with mode 0764 (0744 after the
# usual umask); its script copies it into the AppDir with that mode. appimagetool's builds since November 2026 refuse
# an AppRun that group and others cannot run ("needs at least mode 0755"), so the AppImage failed. Same URL as
# cargo-packager's src/package/appimage/mod.rs; compare it when cargo-packager is updated.
set -euo pipefail

arch=$(uname -m)
dir="${XDG_CACHE_HOME:-$HOME/.cache}/.cargo-packager/AppImage"
file="$dir/AppRun-$arch"

mkdir -p "$dir"
if [ ! -s "$file" ]; then
    curl -fsSL --retry 3 -o "$file.part" \
        "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/AppRun-$arch"
    mv "$file.part" "$file"
fi
chmod 0755 "$file"
