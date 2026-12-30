#!/usr/bin/env bash
set -Eeuo pipefail
cd "$(dirname "$0")"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-3}
export RUSTFLAGS="--remap-path-prefix=$HOME=/r --remap-path-prefix=$PWD=/s"
CACHE=${CACHE:-$HOME/.cache/computer-checker}
NAMA="Computer Checker"
VERSI=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)
mkdir -p dist

windows() {
  CARGO_TARGET_DIR=$CACHE/win cargo build --release --locked --target x86_64-pc-windows-gnu
  cp "$CACHE/win/x86_64-pc-windows-gnu/release/computer-checker.exe" "dist/$NAMA.exe"
  x86_64-w64-mingw32-objdump -p "dist/$NAMA.exe" | awk '/DLL Name/{print $3}' | sort -u | tr '\n' ' '; echo
}

linux() {
  if [ ! -x "$CACHE/zig/bin/cargo-zigbuild" ]; then
    python3 -m venv "$CACHE/zig"
    "$CACHE/zig/bin/pip" -q install ziglang cargo-zigbuild
  fi
  PATH=$CACHE/zig/bin:$PATH CARGO_TARGET_DIR=$CACHE/linux cargo zigbuild --release --locked --target x86_64-unknown-linux-gnu.2.28
  local isi=$CACHE/paket/computer-checker
  rm -rf "$CACHE/paket"; mkdir -p "$isi"
  install -m 755 "$CACHE/linux/x86_64-unknown-linux-gnu/release/computer-checker" "$isi/computer-checker"
  install -m 644 LICENSE THIRD-PARTY-LICENSES.txt "$isi/"
  tar -C "$CACHE/paket" -czf "dist/$NAMA Linux.tar.gz" --owner=0 --group=0 computer-checker
  objdump -T "$isi/computer-checker" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -1
}

mac() {
  [ "$(uname)" = Darwin ] || { echo "The Mac version can only be built on a Mac"; exit 1; }
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  local t; for t in aarch64-apple-darwin x86_64-apple-darwin; do
    MACOSX_DEPLOYMENT_TARGET=11.0 CARGO_TARGET_DIR=$CACHE/mac cargo build --release --locked --target "$t"
  done
  local app="$CACHE/mac/$NAMA.app" ikon=$CACHE/mac/ikon.iconset u
  rm -rf "$app" "$ikon"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$ikon"
  for u in 16 32 128 256; do sips -z $u $u aset/ikon.png --out "$ikon/icon_${u}x${u}.png" >/dev/null; done
  iconutil -c icns "$ikon" -o "$app/Contents/Resources/ikon.icns"
  cp aset/Info.plist "$app/Contents/Info.plist"
  for u in CFBundleShortVersionString CFBundleVersion; do plutil -replace $u -string "$VERSI" "$app/Contents/Info.plist"; done
  lipo -create -output "$app/Contents/MacOS/computer-checker" "$CACHE"/mac/*-apple-darwin/release/computer-checker
  codesign --force --sign - "$app"
  rm -f "dist/$NAMA Mac.zip"
  local tujuan="$PWD/dist/$NAMA Mac.zip"
  (cd "$CACHE/mac" && zip -q -r -X "$tujuan" "$NAMA.app")
}

coba_mac() {
  local t=$CACHE/coba
  rm -rf "$t"; mkdir -p "$t" dist/coba
  ditto -x -k "dist/$NAMA Mac.zip" "$t"
  lipo -archs "$t/$NAMA.app/Contents/MacOS/computer-checker"
  codesign --verify --deep --strict "$t/$NAMA.app"
  local b; for b in En Zh; do
    echo "{\"bahasa\":\"$b\"}" > "$t/computer-checker-settings.json"
    open "$t/$NAMA.app"
    sleep 12
    pgrep -x computer-checker
    screencapture -x "dist/coba/layar-$b.png"
    pkill -x computer-checker
    sleep 2
  done
  CARGO_TARGET_DIR=$CACHE/uji cargo test --release --locked --lib sys::mac
  CARGO_TARGET_DIR=$CACHE/uji cargo test --release --locked --lib cek_sungguhan -- --ignored --nocapture | tee dist/coba/laporan.txt
}

for s in "${@:-windows linux}"; do for x in $s; do "$x"; done; done
ls -la dist
