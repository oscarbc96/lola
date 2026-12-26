#!/usr/bin/env bash
# Runs on Ubuntu every command of the guides in docs/, as they are written there,
# and checks what they print. `apps/server/tests/guides.rs` fails when a command
# or an output of a guide is not here. The only changes made to a command are the
# values between < >, which the person reading the guide fills in.
# Usage: sudo packaging/check-guides.sh <path of the .deb>, with the service
# installed. It is for a machine that is thrown away: it edits /etc/fstab, the
# time zone and the data of the server.
set -euo pipefail

deb=$(readlink -f "${1:?deb}")
docs=$(cd "$(dirname "$0")/../docs" && pwd)
version=$(dpkg-deb -f "$deb" Version)
newer=99.0.0
data=/var/lib/lola
work=$(mktemp -d)
cd "$work"

# The files the person has at hand: the package, a newer one and an app.
cp "$deb" "lola-server_${version}_amd64.deb"
dpkg-deb -R "$deb" newer
sed -i "s/^Version: .*/Version: $newer/" newer/DEBIAN/control
dpkg-deb --root-owner-group --build newer "lola-server_${newer}_amd64.deb" >/dev/null
echo "not a real app" >"lola-${version}.apk"
echo "not a real app" >"lola-${newer}.apk"

# The USB stick that brings the files.
truncate -s 128M stick.img
mkfs.vfat stick.img >/dev/null
stick=$(losetup -f --show stick.img)
mount "$stick" /mnt
cp lola-server_*.deb lola-*.apk /mnt/
umount /mnt
rm lola-server_*.deb lola-*.apk
# The guide starts from a machine without the server.
apt-get purge -y lola-server

# A USB drive with the label of the guide.
truncate -s 64M usb.img
mkfs.vfat -n LOLA usb.img >/dev/null
loop=$(losetup -f --show usb.img)
udevadm settle

declare -A values=(
    ['<versió>']=$version
    ['<versió nova>']=$newer
    ['<versió antiga>']=$version
    ['<nom del wifi>']=wifi-de-proves
    ['<disc>']=${stick#/dev/}
)
out=''

# Runs the command read from the input; $1 is what is typed to it.
run() {
    local command key
    read -r command
    echo "\$ $command"
    # What is checked here is what the reader is told to do, and nothing else.
    if ! grep -qxF -- "$command" "$docs"/*.md; then
        echo "no guide says: $command" >&2
        exit 1
    fi
    for key in "${!values[@]}"; do
        command=${command//"$key"/${values[$key]}}
    done
    out=$(printf '%s\n' "${1:-y}" | bash -c "$command" 2>&1) || {
        echo "$out"
        echo "failed: $command" >&2
        exit 1
    }
    echo "$out"
}

expect() {
    if ! grep -qF -- "$1" <<<"$out"; then
        echo "the guide shows '$1' and the output does not have it" >&2
        exit 1
    fi
}

wait_for_port() {
    for _ in $(seq 1 30); do
        if (exec 3<>/dev/tcp/127.0.0.1/7420) 2>/dev/null; then
            # This runs much faster than a person: without this systemd counts
            # the restarts of several steps together and refuses to start.
            systemctl reset-failed lola-server
            return 0
        fi
        sleep 1
    done
    echo "nothing listens on 7420" >&2
    journalctl -u lola-server --no-pager | tail -30 >&2 || true
    return 1
}

newest_backup() {
    find "$1" -name 'lola-*.db' | sort | tail -1 | sed 's/.*lola-//;s/\.db$//'
}

# docs/instalar.md

run <<'CMD'
sudo timedatectl set-timezone Europe/Madrid
CMD
run <<'CMD'
timedatectl
CMD
expect 'Time zone: Europe/Madrid'

run <<'CMD'
lsblk
CMD
expect "${values['<disc>']}"
run <<'CMD'
sudo mount /dev/<disc> /mnt
CMD
run <<'CMD'
cp /mnt/lola-server_<versió>_amd64.deb .
CMD
run <<'CMD'
cp /mnt/lola-<versió>.apk .
CMD
run <<'CMD'
sudo umount /mnt
CMD

run <<'CMD'
sudo apt-get install ./lola-server_<versió>_amd64.deb
CMD
wait_for_port
run <<'CMD'
systemctl status lola-server
CMD
expect 'Active: active (running)'
run <<'CMD'
lola-server --version
CMD
expect 'lola-server'
expect "$version"

run <<'CMD'
ip -4 -brief address
CMD
expect 'UP'

run <<'CMD'
sudo mkdir -p /media/lola-backups
CMD
run <<'CMD'
echo 'LABEL=LOLA /media/lola-backups vfat defaults,nofail,uid=lola,gid=lola,umask=077 0 0' | sudo tee -a /etc/fstab
CMD
run <<'CMD'
sudo mount /media/lola-backups
CMD
run <<'CMD'
sudo sed -i 's|^LOLA_ARGS=.*|LOLA_ARGS="--usb /media/lola-backups"|' /etc/default/lola-server
CMD
run <<'CMD'
sudo systemctl restart lola-server
CMD
wait_for_port
# The server that reads the new option makes its first copy when it stops.
run <<'CMD'
sudo systemctl restart lola-server
CMD
wait_for_port
run <<'CMD'
sudo ls /media/lola-backups
CMD
expect 'lola-'

run 'contrasenya-de-proves' <<'CMD'
sudo lola-vincula-admin --wifi "<nom del wifi>"
CMD
expect 'Scan it with the app, or type:'
expect 'Address:'
expect 'Code:'
expect 'Fingerprint:'
expect 'Good for one device, for 10 minutes.'
run <<'CMD'
sudo lola-vincula-admin
CMD

# docs/us.md: put a backup back.

run <<'CMD'
sudo ls /var/lib/lola/backups
CMD
expect 'lola-'
values['<data>']=$(newest_backup "$data/backups")
run <<'CMD'
sudo lola-restaura /var/lib/lola/backups/lola-<data>.db
CMD
expect 'Restored. Start the server again.'
wait_for_port
values['<data>']=$(newest_backup /media/lola-backups)
run <<'CMD'
sudo lola-restaura /media/lola-backups/lola-<data>.db
CMD
expect 'Restored. Start the server again.'
wait_for_port

# docs/instalar.md: update and go back.

run <<'CMD'
sudo mount /dev/<disc> /mnt
CMD
run <<'CMD'
cp /mnt/lola-server_<versió nova>_amd64.deb .
CMD
run <<'CMD'
cp /mnt/lola-<versió nova>.apk .
CMD
run <<'CMD'
sudo umount /mnt
CMD
run <<'CMD'
sudo apt-get install ./lola-server_<versió nova>_amd64.deb
CMD
wait_for_port
run <<'CMD'
systemctl status lola-server
CMD
expect 'Active: active (running)'
run <<'CMD'
lola-server --version
CMD
# The newer package of this check holds the same build.
expect 'lola-server'
expect "$version"
run <<'CMD'
sudo cp lola-<versió nova>.apk /usr/share/lola/apk/
CMD
test -f "/usr/share/lola/apk/lola-${newer}.apk"
# Going back: the server must stop offering the newer app.
run <<'CMD'
sudo rm -f /usr/share/lola/apk/lola-<versió nova>.apk
CMD
test ! -e "/usr/share/lola/apk/lola-${newer}.apk"
run <<'CMD'
sudo systemctl reset-failed lola-server
CMD
run <<'CMD'
sudo apt-get install --allow-downgrades ./lola-server_<versió antiga>_amd64.deb
CMD
wait_for_port

# As if the newer version had changed the database: a copy of before, and a
# database that this one does not open.
systemctl stop lola-server
schema=$(python3 -c "import sqlite3; print(sqlite3.connect('$data/lola.db').execute('PRAGMA user_version').fetchone()[0])")
values['<schema>']=$schema
values['<data>']=$(newest_backup "$data/backups")
cp -p "$data/backups/lola-${values['<data>']}.db" "$data/backups/before-migration-${schema}-${values['<data>']}.db"
python3 -c "import sqlite3; sqlite3.connect('$data/lola.db').execute('PRAGMA user_version = 99')"
systemctl start lola-server || true
sleep 3
run <<'CMD'
sudo journalctl -u lola-server -n 20
CMD
expect 'database version'
expect "is newer than this build ($schema)"
run <<'CMD'
sudo ls /var/lib/lola/backups
CMD
expect "before-migration-${schema}-"
run <<'CMD'
sudo systemctl reset-failed lola-server
CMD
run <<'CMD'
sudo lola-restaura /var/lib/lola/backups/before-migration-<schema>-<data>.db
CMD
expect 'Restored. Start the server again.'
wait_for_port

umount /media/lola-backups
losetup -d "$loop" "$stick"
echo "ok: every command of the guides does what they say"
