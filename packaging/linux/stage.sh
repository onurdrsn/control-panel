#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    packaging/linux/stage.sh                                          #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/28                                                        #
#   Project: control-panel                                                     #
#   Purpose: lay out the release binaries as a /usr tree (for .deb / .rpm)     #
#            or as an AppDir (for .AppImage)                                   #
#                                                                              #
# **************************************************************************** #
#
# usage: stage.sh usr <dir>      → <dir>/usr/bin, /usr/libexec, /usr/share…
#        stage.sh appdir <dir>   → AppRun + desktop file + icon + usr/…
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APP_ID="io.github.onurdrsn.SecurityManager"
POLICY="io.github.onurdrsn.control-panel.policy"
BIN="${BIN:-$ROOT/target/release}"
mode="${1:?usr | appdir}"
out="${2:?output directory}"

common() {
    local usr="$1" bindir="$2"
    install -Dm0755 "$BIN/control-panel" "$usr/bin/control-panel"
    install -Dm0755 "$BIN/control-panel-helper" "$usr/libexec/control-panel/control-panel-helper"
    install -d "$usr/share/applications"
    sed "s|@BINDIR@/|${bindir}|g" "$ROOT/packaging/linux/$APP_ID.desktop" >"$usr/share/applications/$APP_ID.desktop"
    install -Dm0644 "$ROOT/assets/icons/control-panel.svg" "$usr/share/icons/hicolor/scalable/apps/$APP_ID.svg"
    for s in 16 24 32 48 64 96 128 192 256 512; do
        install -Dm0644 "$ROOT/assets/icons/png/$s.png" "$usr/share/icons/hicolor/${s}x${s}/apps/$APP_ID.png"
    done
    install -Dm0644 "$ROOT/README.md" "$usr/share/doc/control-panel/README.md"
    install -Dm0644 "$ROOT/LICENSE" "$usr/share/doc/control-panel/LICENSE"
}

case "$mode" in
    usr)
        # Distribution packages own /usr: the polkit action points at the packaged helper.
        common "$out/usr" "/usr/bin/"
        install -d "$out/usr/share/polkit-1/actions"
        sed "s|/usr/local/libexec/|/usr/libexec/|" "$ROOT/packaging/linux/$POLICY" >"$out/usr/share/polkit-1/actions/$POLICY"
        ;;
    appdir)
        # An AppImage cannot install root files itself: the app offers to copy the bundled helper and
        # policy to /usr/local (one password prompt), so the policy keeps the /usr/local path.
        common "$out/usr" ""
        install -Dm0644 "$ROOT/packaging/linux/$POLICY" "$out/usr/libexec/control-panel/$POLICY"
        sed -i '/^TryExec=/d' "$out/usr/share/applications/$APP_ID.desktop"
        cp "$out/usr/share/applications/$APP_ID.desktop" "$out/$APP_ID.desktop"
        cp "$ROOT/assets/icons/png/256.png" "$out/$APP_ID.png"
        ln -sf "$APP_ID.png" "$out/.DirIcon"
        cat >"$out/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export APPDIR="${APPDIR:-$HERE}"
exec "$HERE/usr/bin/control-panel" "$@"
RUN
        chmod 0755 "$out/AppRun"
        ;;
    *) echo "usage: stage.sh usr|appdir <dir>" >&2; exit 2 ;;
esac
echo "staged ($mode): $out"
