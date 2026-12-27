#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    scripts/fonts.sh                                                  #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: download Inter and JetBrains Mono, verify SHA-256, strip          #
#            private-use glyphs into assets/fonts                              #
#                                                                              #
# **************************************************************************** #

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/assets/fonts"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

INTER_URL="https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip"
INTER_SHA="9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e"
MONO_URL="https://github.com/JetBrains/JetBrainsMono/releases/download/v2.304/JetBrainsMono-2.304.zip"
MONO_SHA="6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf"

# Everything except the Private Use Area (U+E000-U+F8FF), where the icon font lives.
UNICODES="U+0000-DFFF,U+F900-FFFF"

sha256() {
    if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

fetch() { # url sha file
    echo "  indiriliyor: $1"
    curl -fsSL --retry 3 -o "$3" "$1"
    local got
    got="$(sha256 "$3")"
    if [ "$got" != "$2" ]; then
        echo "HATA: $3 SHA-256 uyuşmuyor: $got" >&2
        exit 1
    fi
}

subset() { # input output
    "$PY" -m fontTools.subset "$1" --output-file="$2" --unicodes="$UNICODES" --layout-features='*' \
        --name-IDs='*' --name-languages='*' --notdef-outline --recommended-glyphs --glyph-names
}

echo "» Python fontTools ortamı hazırlanıyor"
python3 -m venv "$WORK/venv"
PY="$WORK/venv/bin/python"
"$PY" -m pip install --quiet fonttools brotli

fetch "$INTER_URL" "$INTER_SHA" "$WORK/inter.zip"
fetch "$MONO_URL" "$MONO_SHA" "$WORK/mono.zip"
unzip -q -o "$WORK/inter.zip" -d "$WORK/inter"
unzip -q -o "$WORK/mono.zip" -d "$WORK/mono"

mkdir -p "$OUT"
for w in Regular Medium SemiBold Bold; do
    subset "$WORK/inter/extras/ttf/Inter-$w.ttf" "$OUT/Inter-$w.ttf"
done
for w in Regular Bold; do
    subset "$WORK/mono/fonts/ttf/JetBrainsMono-$w.ttf" "$OUT/JetBrainsMono-$w.ttf"
done
cp "$WORK/inter/LICENSE.txt" "$OUT/Inter-LICENSE.txt"
cp "$WORK/mono/OFL.txt" "$OUT/JetBrainsMono-OFL.txt"
echo "✓ yazı tipleri güncellendi: $OUT"
