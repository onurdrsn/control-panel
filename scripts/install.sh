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

install_linux_desktop() {
    install -d "$DATA/applications" "$DATA/icons/hicolor/scalable/apps" "$DATA/icons/hicolor/256x256/apps"
    sed "s|@BINDIR@|$BINDIR|g" "$ROOT/packaging/linux/control-panel.desktop" >"$DATA/applications/control-panel.desktop"
    chmod 0644 "$DATA/applications/control-panel.desktop"
    install -m 0644 "$ROOT/assets/icons/control-panel.svg" "$DATA/icons/hicolor/scalable/apps/control-panel.svg"
    install -m 0644 "$ROOT/assets/icons/control-panel.png" "$DATA/icons/hicolor/256x256/apps/control-panel.png"
    command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" || true
    command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$DATA/icons/hicolor" || true
    ok "uygulama menüsü: $DATA/applications/control-panel.desktop"
}

install_linux_helper() {
    say "Yetkili yardımcı kuruluyor (sudo şifresi istenebilir)…"
    sudo install -d -o root -g root -m 0755 "$HELPER_DIR"
    sudo install -o root -g root -m 0755 "$ROOT/target/release/control-panel-helper" "$HELPER_DIR/control-panel-helper"
    sudo install -o root -g root -m 0644 "$ROOT/packaging/linux/io.github.onurdrsn.control-panel.policy" "$POLICY_DIR/"
    ok "yardımcı: $HELPER_DIR/control-panel-helper (root:root 0755) + polkit politikası"
}

install_macos_app() {
    local app="$HOME/Applications/Control Panel.app"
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
ok "Kurulum bitti — uygulamalar menüsünden 'Control Panel' veya terminalden: control-panel"
