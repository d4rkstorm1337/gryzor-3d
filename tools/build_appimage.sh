#!/usr/bin/env bash
# Construit GRYZOR-3D-x86_64.AppImage (Linux x86_64) dans dist/.
# Dépendances : cargo, python3 + Pillow (icône), curl, binutils (strip), zip non requis.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_NAME="GRYZOR-3D"
APP_ID="gryzor-3d"
BIN="gryzor-3d"
ARCH="x86_64"
APP_DIR="$ROOT/target/appimage/${APP_NAME}.AppDir"
OUT_DIR="$ROOT/dist"
OUT="$OUT_DIR/${APP_NAME}-${ARCH}.AppImage"
TOOLS_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/${APP_ID}-appimage"
APPIMAGETOOL_URL="https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-${ARCH}.AppImage"

echo "[appimage] icône..."
if [ ! -f "$ROOT/assets/icon.png" ]; then
  python3 "$ROOT/tools/gen_icon.py"
fi

echo "[appimage] build release Rust..."
(cd "$ROOT" && cargo build --release)

echo "[appimage] préparation de l'AppDir..."
rm -rf "$APP_DIR"
mkdir -p \
  "$APP_DIR/usr/bin" \
  "$APP_DIR/usr/lib" \
  "$APP_DIR/usr/share/${APP_ID}" \
  "$APP_DIR/usr/share/icons/hicolor/512x512/apps"

install -Dm755 "$ROOT/target/release/$BIN" "$APP_DIR/usr/bin/$BIN"
# Allège le binaire sans toucher au binaire Cargo d'origine.
strip --strip-unneeded "$APP_DIR/usr/bin/$BIN" || true

# Assets du jeu : le binaire les résout via $APPDIR/usr/share/gryzor-3d/assets
# (ou ../share/gryzor-3d/assets par rapport à l'exécutable).
cp -a "$ROOT/assets" "$APP_DIR/usr/share/${APP_ID}/assets"

# Bibliothèques non système à embarquer (on laisse glibc, les pilotes et le loader Vulkan système).
while IFS= read -r lib; do
  [ -n "$lib" ] || continue
  base="$(basename "$lib")"
  case "$base" in
    libc.so.*|libm.so.*|ld-linux*|libpthread.so.*|libdl.so.*|librt.so.*|libresolv.so.*|libutil.so.*|libvulkan.so.*|libGL*.so.*|libEGL.so.*|libdrm.so.*)
      continue
      ;;
  esac
  cp -L "$lib" "$APP_DIR/usr/lib/$base"
done < <(ldd "$ROOT/target/release/$BIN" | awk '/=> \// {print $3}')

# Icône 512x512.
cp "$ROOT/assets/icon.png" "$APP_DIR/${APP_ID}.png"
cp "$ROOT/assets/icon.png" "$APP_DIR/usr/share/icons/hicolor/512x512/apps/${APP_ID}.png"

cat > "$APP_DIR/AppRun" <<EOF
#!/bin/sh
set -e
HERE="\${APPDIR:-\$(dirname "\$(readlink -f "\$0")")}"
export APPDIR="\$HERE"
export GRYZOR_ASSETS="\$HERE/usr/share/${APP_ID}/assets"
if [ -d "\$HERE/usr/lib" ]; then
  export LD_LIBRARY_PATH="\$HERE/usr/lib\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
fi
exec "\$HERE/usr/bin/${BIN}" "\$@"
EOF
chmod +x "$APP_DIR/AppRun"

cat > "$APP_DIR/${APP_ID}.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=GRYZOR 3D - Jungle Strike
Comment=Run & gun 3D hommage à Gryzor/Contra (Rust, Bevy, Vulkan, raster HQ + ray tracing)
Exec=${BIN}
Icon=${APP_ID}
Terminal=false
Categories=Game;ActionGame;ArcadeGame;
StartupWMClass=GRYZOR 3D — Jungle Strike (Rust · Bevy · Vulkan)
EOF

echo "[appimage] récupération d'appimagetool..."
mkdir -p "$TOOLS_DIR"
TOOL_APPIMAGE="$TOOLS_DIR/appimagetool-${ARCH}.AppImage"
TOOL_RUN="$TOOLS_DIR/squashfs-root/AppRun"
if [ ! -x "$TOOL_RUN" ]; then
  # Réutilise un appimagetool déjà extrait dans le cache d'un autre projet si présent.
  OTHER="$(find "${XDG_CACHE_HOME:-$HOME/.cache}" -maxdepth 3 -path '*/appimagetool-x86_64.AppImage/squashfs-root/AppRun' 2>/dev/null | head -n 1 || true)"
  if [ -n "$OTHER" ]; then
    cp -a "$(dirname "$(dirname "$OTHER")")" "$TOOLS_DIR/"
  else
    if [ ! -x "$TOOL_APPIMAGE" ]; then
      curl -fsSL "$APPIMAGETOOL_URL" -o "$TOOL_APPIMAGE"
      chmod +x "$TOOL_APPIMAGE"
    fi
    (cd "$TOOLS_DIR" && "$TOOL_APPIMAGE" --appimage-extract >/dev/null)
  fi
fi

mkdir -p "$OUT_DIR"
rm -f "$OUT"
echo "[appimage] génération de $OUT..."
ARCH="$ARCH" "$TOOL_RUN" --no-appstream "$APP_DIR" "$OUT"
chmod +x "$OUT"
echo "[appimage] OK : $OUT ($(du -h "$OUT" | cut -f1))"
