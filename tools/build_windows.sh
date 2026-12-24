#!/usr/bin/env bash
# Compile GRYZOR 3D pour Windows x64 (MSVC via cargo-xwin) et prépare
# dist/GRYZOR-3D-windows-x64/ + dist/GRYZOR-3D-windows-x64.zip.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT_DIR="$ROOT/dist"
PKG_NAME="GRYZOR-3D-windows-x64"
PKG_DIR="$OUT_DIR/$PKG_NAME"
ZIP_PATH="$OUT_DIR/$PKG_NAME.zip"
TARGET="x86_64-pc-windows-msvc"
EXE="$ROOT/target/$TARGET/release/gryzor-3d.exe"

if ! command -v cargo-xwin >/dev/null 2>&1 && [ ! -x "${HOME}/.cargo/bin/cargo-xwin" ]; then
  echo "[windows] cargo-xwin manquant : cargo install cargo-xwin --locked" >&2
  exit 1
fi
CARGO_XWIN="$(command -v cargo-xwin || echo "${HOME}/.cargo/bin/cargo-xwin")"

echo "[windows] build release $TARGET..."
# CRT statique pour un exe autonome (pas de VCRUNTIME140.dll / UCRT à installer).
(
  cd "$ROOT"
  RUSTFLAGS="-C target-feature=+crt-static" "$CARGO_XWIN" build --release --target "$TARGET"
)

if [ ! -f "$EXE" ]; then
  echo "[windows] binaire introuvable : $EXE" >&2
  exit 1
fi

echo "[windows] préparation de $PKG_DIR..."
rm -rf "$PKG_DIR" "$ZIP_PATH"
mkdir -p "$PKG_DIR"
cp "$EXE" "$PKG_DIR/GRYZOR-3D.exe"
cp -a "$ROOT/assets" "$PKG_DIR/assets"

cat > "$PKG_DIR/LISEZMOI.txt" <<'EOF'
GRYZOR 3D - JUNGLE STRIKE - Windows x64
======================================

Lancement : double-cliquer sur GRYZOR-3D.exe.
Le dossier "assets" doit rester à côté de GRYZOR-3D.exe.

Prérequis : Windows 10/11 64 bits, carte graphique avec pilote Vulkan à jour
(NVIDIA / AMD / Intel récent). Le CRT Visual Studio est lié statiquement :
aucun runtime VC++ à installer.

Le jeu démarre en RASTERISATION HQ par défaut (compatible tous GPU Vulkan).
Touches utiles :
  ZQSD / WASD / FLÈCHES : courir, viser, s'accroupir
  ESPACE ou K           : sauter
  X ou J                : tirer (maintenir)
  P ou ÉCHAP            : pause
  F1                    : basculer Rasterisation HQ <-> Ray Tracing Solari (si GPU compatible)
  F2 ou bouton ABOUT    : cracktro de présentation
  F8                    : mode cheat (invincible + vies infinies + tir surpuissant)
  Entrée / R            : démarrer / recommencer

Options en ligne de commande :
  GRYZOR-3D.exe --scene boss --god --autoplay
  GRYZOR-3D.exe --scene cracktro
  GRYZOR-3D.exe --no-rt --res 1920x1080
  GRYZOR-3D.exe --rt --quality high          (ray tracing, si supporté)
  GRYZOR-3D.exe --shot capture.png --shot-at 6
  GRYZOR-3D.exe --bench 10 --scene boss --god --autoplay

Tous les modèles 3D, textures, musiques et bruitages sont générés par les scripts
du dossier tools/ (Blender 5.2, Python) : aucun asset externe.
Hommage non commercial à Gryzor / Contra (Amstrad CPC 6128, 1987).
EOF

echo "[windows] création de $ZIP_PATH..."
(
  cd "$OUT_DIR"
  rm -f "$ZIP_PATH"
  zip -qr "$PKG_NAME.zip" "$PKG_NAME"
)
echo "[windows] OK : $PKG_DIR/GRYZOR-3D.exe et $ZIP_PATH ($(du -h "$ZIP_PATH" | cut -f1))"
