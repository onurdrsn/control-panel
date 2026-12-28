#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    scripts/install.sh                                                #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: build, install and clean — GUI to ~/.local/bin, app menu entry,   #
#            icons, fonts, privileged helper                                   #
#                                                                              #
# **************************************************************************** #

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local}"
BINDIR="$PREFIX/bin"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
HELPER_DIR="/usr/local/libexec/control-panel"
POLICY_DIR="/usr/share/polkit-1/actions"
OS="$(uname -s)"
KEEP_BUILD="${KEEP_BUILD:-0}"

say() { printf '\033[1;36m»\033[0m %s\n' "$*"; }
ok() { printf '\033[1;32m✓\033[0m %s\n' "$*"; }
die() { printf '\033[1;31m✗\033[0m %s\n' "$*" >&2; exit 1; }

command -v cargo >/dev/null || die "cargo bulunamadı — https://rustup.rs adresinden Rust kurun"
[ "$(id -u)" -ne 0 ] || die "install.sh'yi root olarak değil, kendi kullanıcınızla çalıştırın (gerekince sudo sorulur)"

build() {
    say "Derleniyor (release)…"
    (cd "$ROOT" && cargo build --release --locked -p cp-gui -p cp-helper)
    ok "derleme tamam"
}

install_gui() {
    install -d "$BINDIR"
    install -m 0755 "$ROOT/target/release/control-panel" "$BINDIR/control-panel"
    ok "arayüz: $BINDIR/control-panel"
}

install_fonts() {
    local dir="$DATA/fonts/control-panel"
    [ "$OS" = "Darwin" ] && dir="$HOME/Library/Fonts"
    install -d "$dir"
    install -m 0644 "$ROOT"/assets/fonts/*.ttf "$dir/"
    command -v fc-cache >/dev/null && fc-cache -f "$dir" >/dev/null 2>&1 || true
    ok "yazı tipleri: $dir"
}

# Desktop identity: the window's app id, the .desktop file name and the icon name are the same,
# which is how GNOME/KDE docks find the name ("Security Manager") and icon of the running window.
APP_ID="io.github.onurdrsn.SecurityManager"

# Whether GTK can load SVG icons (gdk-pixbuf loader, or a glycin-based gdk-pixbuf without a cache).
svg_loader() {
    local cache
    cache="$(ls /usr/lib*/gdk-pixbuf-2.0/*/loaders.cache /usr/lib/*/gdk-pixbuf-2.0/*/loaders.cache 2>/dev/null | head -1 || true)"
    [ -z "$cache" ] || grep -q 'image/svg' "$cache"
}

install_linux_desktop() {
    local icons="$DATA/icons/hicolor"
    install -d "$DATA/applications" "$icons/scalable/apps"
    rm -f "$DATA/applications/control-panel.desktop" "$icons/scalable/apps/control-panel.svg" \
        "$icons/256x256/apps/control-panel.png"
    sed "s|@BINDIR@|$BINDIR|g" "$ROOT/packaging/linux/$APP_ID.desktop" >"$DATA/applications/$APP_ID.desktop"
    chmod 0644 "$DATA/applications/$APP_ID.desktop"
    # Bitmaps at every common size: docks never need to rasterise the SVG (some systems lack an
    # SVG pixbuf loader, which leaves a blank dock icon). The SVG is added only when it can be read.
    rm -f "$icons/scalable/apps/$APP_ID.svg"
    if svg_loader; then
        install -m 0644 "$ROOT/assets/icons/control-panel.svg" "$icons/scalable/apps/$APP_ID.svg"
    fi
    for s in 16 24 32 48 64 96 128 192 256 512; do
        install -d "$icons/${s}x${s}/apps"
        install -m 0644 "$ROOT/assets/icons/png/$s.png" "$icons/${s}x${s}/apps/$APP_ID.png"
    done
    touch "$icons"
    command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -f -t "$icons" || true
    ok "uygulama menüsü: $DATA/applications/$APP_ID.desktop (Security Manager)"
}

# A copy for the app's "install / update helper" button (pkexec), used when sudo is not possible here.
stage_helper() {
    local dir="$DATA/control-panel"
    install -d "$dir"
    install -m 0755 "$ROOT/target/release/control-panel-helper" "$dir/control-panel-helper"
    install -m 0644 "$ROOT/packaging/linux/io.github.onurdrsn.control-panel.policy" "$dir/"
}

install_linux_helper() {
    stage_helper
    say "Yetkili yardımcı kuruluyor (sudo şifresi istenebilir)…"
    local policy="$ROOT/packaging/linux/io.github.onurdrsn.control-panel.policy"
    if sudo install -d -o root -g root -m 0755 "$HELPER_DIR" \
        && sudo install -o root -g root -m 0755 "$ROOT/target/release/control-panel-helper" "$HELPER_DIR/" \
        && sudo install -o root -g root -m 0644 "$policy" "$POLICY_DIR/"; then
        ok "yardımcı: $HELPER_DIR/control-panel-helper (root:root 0755) + polkit politikası"
    else
        say "Yardımcı şimdi kurulamadı (sudo). Uygulamayı açınca üstteki “Yardımcıyı kur / güncelle”"
        say "düğmesiyle (yönetici şifresi bir kez sorulur) kurabilirsiniz."
    fi
}

install_macos_app() {
    local app="$HOME/Applications/Security Manager.app"
    rm -rf "$HOME/Applications/Control Panel.app"
    local version
    version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
    install -d "$app/Contents/MacOS" "$app/Contents/Resources"
    sed "s|@VERSION@|$version|g" "$ROOT/packaging/macos/Info.plist" >"$app/Contents/Info.plist"
    install -m 0755 "$ROOT/target/release/control-panel" "$app/Contents/MacOS/control-panel"
    install -m 0755 "$ROOT/target/release/control-panel-helper" "$app/Contents/MacOS/control-panel-helper"
    install -m 0755 "$ROOT/target/release/control-panel-helper" "$BINDIR/control-panel-helper"
    install -m 0644 "$ROOT/assets/icons/control-panel.png" "$app/Contents/Resources/control-panel.png"
    if command -v sips >/dev/null && command -v iconutil >/dev/null; then
        local set="$(mktemp -d)/control-panel.iconset"
        mkdir -p "$set"
        for s in 16 32 128 256; do sips -z $s $s "$ROOT/assets/icons/control-panel.png" --out "$set/icon_${s}x${s}.png" >/dev/null; done
        iconutil -c icns "$set" -o "$app/Contents/Resources/control-panel.icns" || true
    fi
    ok "uygulama: $app (Launchpad / Spotlight)"
}

clean() {
    if [ "$KEEP_BUILD" = "1" ]; then return; fi
    say "Derleme çıktıları temizleniyor…"
    (cd "$ROOT" && cargo clean)
    ok "temizlendi"
}

build
install_gui
install_fonts
case "$OS" in
    Linux) install_linux_desktop; install_linux_helper ;;
    Darwin) install_macos_app ;;
    *) say "Bu işletim sistemi için masaüstü kaydı atlandı: $OS" ;;
esac
clean
case ":$PATH:" in *":$BINDIR:"*) ;; *) say "Not: $BINDIR PATH içinde değil; ~/.profile dosyanıza ekleyin." ;; esac
ok "Kurulum bitti — uygulamalar menüsünden 'Security Manager' veya terminalden: control-panel"
