#!/usr/bin/env bash
# Builds the release and packs it with its licences into dist/.
# On macOS, SIGN_IDENTITY holds the name of a "Developer ID Application" certificate. Without it
# the programs get an ad-hoc signature, and macOS warns when somebody opens a downloaded copy.
set -euo pipefail
cd "$(dirname "$0")/.."

name=$(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.toml | head -1)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
target=$(rustc -vV | sed -n 's/^host: //p')
folder="$name-$version-$target"
info_plist=packaging/macos/Info.plist
features=()
if [ -f "$info_plist" ]; then
    features=(--features gui)
fi

sign() {
    if [ -n "${SIGN_IDENTITY:-}" ]; then
        codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$1"
    else
        codesign --force --sign - "$1"
    fi
    codesign --verify --strict --verbose=2 "$1"
}

make_app() {
    local contents="dist/$folder/$name.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources"
    sed "s/@VERSION@/$version/g" "$info_plist" > "$contents/Info.plist"
    cp packaging/macos/icon.icns "$contents/Resources/icon.icns"
    cp THIRD_PARTY_LICENSES.txt LICENSE "$contents/Resources/"
    cp "$binary" "$contents/MacOS/$name"
}

# Without this the program would carry the folder names of whoever builds it.
source_folder=$PWD
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
target_folder="${CARGO_TARGET_DIR:-$source_folder/target}"
prefix_maps=("$target_folder=/target" "$source_folder=/source" "$cargo_home=/cargo")
rust_flags=()
for map in "${prefix_maps[@]}"; do
    rust_flags+=("--remap-path-prefix=$map")
    export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$map"
    export CXXFLAGS="${CXXFLAGS:-} -ffile-prefix-map=$map"
done
# Cargo splits this variable at the unit separator, so folder names may contain spaces.
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f'; echo "${rust_flags[*]}")
export CARGO_ENCODED_RUSTFLAGS

cargo build --release --locked ${features[@]+"${features[@]}"}
binary="$target_folder/release/$name"
private_paths=("$cargo_home/" "$source_folder/" "$target_folder/")
# "/root/" names nobody and also appears where two unrelated texts meet in the program.
if [ "$HOME" != /root ]; then
    private_paths+=("$HOME/")
fi
for private_path in "${private_paths[@]}"; do
    if grep -aqF "$private_path" "$binary"; then
        echo "error: $binary contains the path $private_path" >&2
        exit 1
    fi
done

rm -rf "dist/$folder"
mkdir -p "dist/$folder/assets/logo" "dist/$folder/docs"
cp "$binary" LICENSE THIRD_PARTY_LICENSES.txt SECURITY.md README.md README.en.md CHANGELOG.md "dist/$folder/"
# The pictures of the README files.
cp assets/logo/logo.svg "dist/$folder/assets/logo/"
cp docs/ekran.png docs/ekran-koyu.png "dist/$folder/docs/"

if [ "$(uname)" = Darwin ]; then
    sign "dist/$folder/$name"
    if [ -f "$info_plist" ]; then
        make_app
        plutil -lint "dist/$folder/$name.app/Contents/Info.plist"
        sign "dist/$folder/$name.app"
    fi
    archive="$folder.zip"
    rm -f "dist/$archive"
    ditto -c -k --keepParent "dist/$folder" "dist/$archive"
else
    cp packaging/linux/*.desktop "dist/$folder/"
    cp assets/logo/logo.svg "dist/$folder/$name.svg"
    archive="$folder.tar.gz"
    tar -C dist --owner=0 --group=0 --numeric-owner -czf "dist/$archive" "$folder"
fi
"dist/$folder/$name" --version
echo "dist/$archive"
