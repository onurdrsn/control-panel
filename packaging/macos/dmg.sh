#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    packaging/macos/dmg.sh                                            #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/28                                                        #
#   Project: control-panel                                                     #
#   Purpose: wrap the release binaries in "Security Manager.app" and a         #
#            drag-to-Applications disk image (.dmg)                            #
#                                                                              #
# **************************************************************************** #
#
# usage: BIN=<dir with control-panel + control-panel-helper> dmg.sh <version> <out.dmg>
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN="${BIN:-$ROOT/target/release}"
version="${1:?version}"
out="${2:?output .dmg}"
work="$(mktemp -d)"
app="$work/Security Manager.app"

install -d "$app/Contents/MacOS" "$app/Contents/Resources"
sed "s|@VERSION@|$version|g" "$ROOT/packaging/macos/Info.plist" >"$app/Contents/Info.plist"
[ -z "${MSIX_PUBLISHER_NAME:-}" ] ||
    plutil -insert NSHumanReadableCopyright -string "© $MSIX_PUBLISHER_NAME" "$app/Contents/Info.plist"
install -m 0755 "$BIN/control-panel" "$BIN/control-panel-helper" "$app/Contents/MacOS/"

set_dir="$work/control-panel.iconset"
mkdir -p "$set_dir"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" "$ROOT/assets/icons/png/512.png" --out "$set_dir/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    [ "$d" -le 512 ] && sips -z "$d" "$d" "$ROOT/assets/icons/png/512.png" --out "$set_dir/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$set_dir" -o "$app/Contents/Resources/control-panel.icns"
rm -rf "$set_dir"

# Unsigned build: an ad-hoc signature lets Apple Silicon run it after "Open" in Finder.
codesign --force --deep --sign - "$app"

ln -s /Applications "$work/Applications"
hdiutil create -volname "Security Manager" -srcfolder "$work" -ov -format UDZO "$out"
rm -rf "$work"
echo "dmg: $out"
