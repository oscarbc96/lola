#!/usr/bin/env bash
# Builds the .deb of the server from a release binary.
# Usage: packaging/build-deb.sh <lola-server binary> <out dir> [lola-<version>.apk]
set -euo pipefail

binary=${1:?binary}
out=${2:?out dir}
apk=${3:-}
here=$(cd "$(dirname "$0")" && pwd)
version=$("$binary" --version | cut -d' ' -f2)

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT

install -D -m 0755 "$binary" "$root/usr/bin/lola-server"
install -D -m 0755 "$here/bin/lola-vincula-admin" "$root/usr/bin/lola-vincula-admin"
install -D -m 0755 "$here/bin/lola-restaura" "$root/usr/bin/lola-restaura"
install -D -m 0644 "$here/lola-server.service" "$root/lib/systemd/system/lola-server.service"
install -D -m 0644 "$here/default-lola-server" "$root/etc/default/lola-server"
install -d -m 0755 "$root/usr/share/lola/apk"
if [ -n "$apk" ]; then
    install -m 0644 "$apk" "$root/usr/share/lola/apk/$(basename "$apk")"
fi

install -d -m 0755 "$root/DEBIAN"
sed "s/@VERSION@/$version/" "$here/debian/control" >"$root/DEBIAN/control"
install -m 0644 "$here/debian/conffiles" "$root/DEBIAN/conffiles"
for script in postinst prerm postrm; do
    install -m 0755 "$here/debian/$script" "$root/DEBIAN/$script"
done

mkdir -p "$out"
dpkg-deb --root-owner-group --build "$root" "$out/lola-server_${version}_amd64.deb"
