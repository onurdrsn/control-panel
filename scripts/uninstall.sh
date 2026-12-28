#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    scripts/uninstall.sh                                              #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: remove every file installed by scripts/install.sh (GUI, menu      #
#            entry, icons, fonts, helper, policy)                              #
#                                                                              #
# **************************************************************************** #

set -euo pipefail

PREFIX="${PREFIX:-$HOME/.local}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"

rm -f "$PREFIX/bin/control-panel" "$PREFIX/bin/control-panel-helper"
APP_ID="io.github.onurdrsn.SecurityManager"
rm -f "$DATA/applications/control-panel.desktop" "$DATA/applications/$APP_ID.desktop"
rm -f "$DATA/icons/hicolor/scalable/apps/control-panel.svg" "$DATA/icons/hicolor/256x256/apps/control-panel.png"
rm -f "$DATA/icons/hicolor/scalable/apps/$APP_ID.svg" "$DATA"/icons/hicolor/*/apps/"$APP_ID.png"
rm -rf "$DATA/control-panel" "$DATA/fonts/control-panel" "$HOME/Applications/Control Panel.app" "$HOME/Applications/Security Manager.app"
if [ "$(uname -s)" = "Linux" ]; then
    sudo rm -rf /usr/local/libexec/control-panel
    sudo rm -f /usr/share/polkit-1/actions/io.github.onurdrsn.control-panel.policy
    command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" || true
fi
echo "✓ Security Manager kaldırıldı"
