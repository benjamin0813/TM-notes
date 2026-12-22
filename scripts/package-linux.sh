#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${TM_NOTES_PACKAGE_VERSION:-$(awk -F '"' '/^version = / { print $2; exit }' "$root/Cargo.toml")}"
architecture="$(dpkg --print-architecture)"
package_root="$root/target/deb-package"
output="$root/target/tm-notes_${version}_${architecture}.deb"

cargo build --manifest-path "$root/Cargo.toml" --release --locked

install -Dm755 "$root/target/release/tm-notes" "$package_root/usr/bin/tm-notes"
install -Dm644 "$root/packaging/linux/tm-notes.desktop" \
    "$package_root/usr/share/applications/tm-notes.desktop"
install -Dm644 "$root/assets/TM-Notes.png" "$package_root/usr/share/icons/hicolor/256x256/apps/tm-notes.png"
install -Dm644 "$root/packaging/linux/tm-notes.xml" "$package_root/usr/share/mime/packages/tm-notes.xml"
mkdir -p "$package_root/DEBIAN"

cat > "$package_root/DEBIAN/control" <<CONTROL
Package: tm-notes
Version: $version
Section: office
Priority: optional
Architecture: $architecture
Maintainer: T&M Notes contributors <tm-notes@localhost>
Depends: shared-mime-info, libc6, libgcc-s1, libgl1, libegl1, libx11-6, libxcursor1, libxfixes3, libxi6, libxkbcommon0, libxkbcommon-x11-0, libxrandr2, libwayland-client0, libwayland-cursor0, libwayland-egl1
Description: Editor de notas de texto y Markdown
 Aplicación de escritorio para crear notas de texto y Markdown y organizarlas
 en cuadernos comprimidos MDFZ.
CONTROL

dpkg-deb --build --root-owner-group "$package_root" "$output"
printf 'Created %s\n' "$output"
