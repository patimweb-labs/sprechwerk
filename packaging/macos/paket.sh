#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Copyright (C) 2026 Patrick Weppelmann
#
# macOS-Pakete für die **zwei getrennten Anwendungen**, als Universal-Binary
# (Apple Silicon + Intel):
#
#   Client  „Sprechwerk"          Sprechwerk.app        -> eigenes .dmg
#                                 sprechwerk-cli        -> .zip
#   Server  „Sprechwerk Server"   Sprechwerk Server.app -> eigenes .dmg
#
# Den Konsolen-Server für alle vier Systeme baut `server.yml`; hier entstehen
# nur die Bündel, die ein Doppelklick startet.
#
# Aufruf aus dem Wurzelverzeichnis auf macOS: packaging/macos/paket.sh
# Braucht: rustup-Ziele aarch64-apple-darwin und x86_64-apple-darwin,
#          packaging/opus/libopus.0.dylib (universal, siehe pakete.yml).
# Unsigniert, solange keine Zertifikate hinterlegt sind (Gatekeeper fragt).
set -euo pipefail
cd "$(dirname "$0")/../.."

# ---- Werkzeuge -------------------------------------------------------------
# Die Rust-Fassung steht in `rust-toolchain.toml`, und sie ist nicht Kosmetik:
# egui 0.37 verlangt 1.95. Ein `cargo` aus Homebrew (1.86) baut das Projekt
# nicht — die Meldung nennt dann vierzig Pakete und den falschen Grund. Und
# `rustup run <kanal> cargo` genügt nicht: das `cargo` ruft seinerseits `rustc`
# aus dem PATH auf, und dort steht weiter das fremde. Deshalb kommt der
# Werkzeugordner der festgelegten Fassung **vorn** an den PATH.
kanal=$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml | head -1)
if command -v rustup >/dev/null 2>&1 && [ -n "$kanal" ]; then
  for ordner in "${RUSTUP_HOME:-$HOME/.rustup}"/toolchains/"$kanal"-*; do
    [ -x "$ordner/bin/cargo" ] && PATH="$ordner/bin:$PATH"
  done
fi
export PATH
if [ -n "$kanal" ] && ! cargo --version | grep -qF "$kanal"; then
  echo "Rust $kanal fehlt (gefunden: $(cargo --version 2>/dev/null || echo keins))." >&2
  echo "  rustup toolchain install $kanal" >&2
  echo "Die Fassung steht in rust-toolchain.toml — sie ist festgelegt, nicht beliebig." >&2
  exit 1
fi
for ziel in aarch64-apple-darwin x86_64-apple-darwin; do
  if ! rustup target list --installed 2>/dev/null | grep -qx "$ziel"; then
    echo "Rust-Ziel $ziel fehlt." >&2
    echo "  rustup target add aarch64-apple-darwin x86_64-apple-darwin" >&2
    exit 1
  fi
done
if [ ! -f packaging/opus/libopus.0.dylib ]; then
  echo "packaging/opus/libopus.0.dylib fehlt (universal, arm64 + x86_64)." >&2
  echo "In der CI baut sie `pakete.yml`; von Hand so:" >&2
  echo "  curl -fsSLo /tmp/opus.tar.gz https://downloads.xiph.org/releases/opus/opus-1.5.2.tar.gz" >&2
  echo "  tar xzf /tmp/opus.tar.gz -C /tmp && cd /tmp/opus-1.5.2" >&2
  echo "  for a in arm64 x86_64; do cmake -S . -B /tmp/opus-\$a -DBUILD_SHARED_LIBS=ON \\" >&2
  echo "    -DOPUS_BUILD_PROGRAMS=OFF -DOPUS_BUILD_TESTING=OFF -DCMAKE_BUILD_TYPE=Release \\" >&2
  echo "    -DCMAKE_OSX_ARCHITECTURES=\$a -DCMAKE_OSX_DEPLOYMENT_TARGET=11.0 && cmake --build /tmp/opus-\$a; done" >&2
  echo "  lipo -create /tmp/opus-arm64/libopus.0.dylib /tmp/opus-x86_64/libopus.0.dylib \\" >&2
  echo "    -output packaging/opus/libopus.0.dylib" >&2
  exit 1
fi

VERSION=$(packaging/version.sh)
export MACOSX_DEPLOYMENT_TARGET=11.0
ZIELE=(aarch64-apple-darwin x86_64-apple-darwin)
PROGRAMME=(sprechwerk-fenster sprechwerk-server-fenster sprechwerk sprechwerk-cli)

for ziel in "${ZIELE[@]}"; do
  cargo build --release --locked --target "$ziel" -p sprechwerk-fenster \
    -p sprechwerk-server-fenster -p sprechwerk-server -p sprechwerk-cli
done
mkdir -p dist/universal
for p in "${PROGRAMME[@]}"; do
  lipo -create "target/aarch64-apple-darwin/release/$p" "target/x86_64-apple-darwin/release/$p" \
    -output "dist/universal/$p"
done

# buendel <Anzeigename> <Programm> <Bundle-ID> <Zielordner>
buendel() {
  local name=$1 programm=$2 kennung=$3 ordner=$4
  local app="$ordner/$name.app"
  mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Frameworks"
  cp "dist/universal/$programm" "$app/Contents/MacOS/$programm"
  # Opus wird zur Laufzeit gesucht, u. a. in Contents/Frameworks (crates/audio/src/opus.rs).
  # Der Server braucht es nicht (er wandelt keine Sprache), schadet aber nicht.
  cp packaging/opus/libopus.0.dylib "$app/Contents/Frameworks/"
  cp packaging/icons/icon.icns "$app/Contents/Resources/sprechwerk.icns"
  sed -e "s/@NAME@/$name/g" -e "s/@PROGRAMM@/$programm/g" -e "s/@KENNUNG@/$kennung/g" \
    -e "s/@VERSION@/$VERSION/g" packaging/macos/Info.plist.in > "$app/Contents/Info.plist"
  # Ad-hoc-Signatur: ohne sie startet ein Universal-Binary auf Apple Silicon nicht.
  codesign --force --deep --sign - "$app"
}

dmg() {
  local ordner=$1 datei=$2
  ln -s /Applications "$ordner/Programme"
  hdiutil create -volname "Sprechwerk $VERSION" -srcfolder "$ordner" -ov -format UDZO "$datei"
}

rm -rf dist/dmg-client dist/dmg-server dist/cli && mkdir -p dist/dmg-client dist/dmg-server dist/cli

# --- Client ----------------------------------------------------------------
buendel "Sprechwerk" sprechwerk-fenster de.weppelmann.Sprechwerk dist/dmg-client
dmg dist/dmg-client "dist/Sprechwerk-${VERSION}-macos-universal.dmg"

# Referenzclient als eigenes Zip — er hat kein Fenster, also kein Bündel.
cp dist/universal/sprechwerk-cli packaging/opus/libopus.0.dylib LICENSE dist/cli/
(cd dist/cli && zip -q "../sprechwerk-${VERSION}-macos-universal-konsole.zip" ./*)

# --- Server ----------------------------------------------------------------
buendel "Sprechwerk Server" sprechwerk-server-fenster de.weppelmann.Sprechwerk.Server dist/dmg-server
dmg dist/dmg-server "dist/Sprechwerk-Server-${VERSION}-macos-universal.dmg"

rm -rf dist/dmg-client dist/dmg-server dist/cli dist/universal
ls -la dist/
