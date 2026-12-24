#!/bin/sh
# Packs each program for the GitHub release, with checksums.
#
#   packaging/archives.sh BINARIES ARCHIVES
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
binaries=$(cd "$1" && pwd)
mkdir -p "$2"
archives=$(cd "$2" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

for directory in "$binaries"/*/; do
    name=codling-$(basename "$directory")
    mkdir "$work/$name"
    cp "$directory"* "$root/README.md" "$root/LICENSE" "$work/$name/"
    case $name in
        *win32*) (cd "$work" && zip -qr "$archives/$name.zip" "$name") ;;
        *) tar -czf "$archives/$name.tar.gz" -C "$work" "$name" ;;
    esac
done
cd "$archives"
sha256sum codling-* >SHA256SUMS
cat SHA256SUMS
