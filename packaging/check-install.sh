#!/usr/bin/env bash
# What CI checks of the .deb on Ubuntu: it installs, the service starts and
# listens on 7420, comes back after a restart and after being killed, restores
# a backup, and removing the package keeps the data.
# Usage: sudo packaging/check-install.sh <path of the .deb>
set -euo pipefail

deb=$(readlink -f "${1:?deb}")
data=/var/lib/lola

wait_for_port() {
    for _ in $(seq 1 30); do
        if (exec 3<>/dev/tcp/127.0.0.1/7420) 2>/dev/null; then
            return 0
        fi
        sleep 1
    done
    echo "nothing listens on 7420" >&2
    journalctl -u lola-server --no-pager | tail -30 >&2 || true
    return 1
}

apt-get install -y "$deb"
systemctl is-active --quiet lola-server
wait_for_port
echo "ok: installed, started and listening on 7420"

# Run as the service user: the data stays its own.
lola-vincula-admin >/dev/null
test "$(stat -c %U "$data/lola.db")" = lola
test "$(stat -c %U "$data/identity.key")" = lola
echo "ok: vincula-admin keeps the data owned by the service"

systemctl restart lola-server
wait_for_port
echo "ok: survives a restart"

# The writer breaking ends the program: the service has to bring it back.
systemctl kill --signal=KILL lola-server
wait_for_port
systemctl is-active --quiet lola-server
echo "ok: comes back after being killed"

# Stopping makes the last backup.
systemctl stop lola-server
backup=$(find "$data/backups" -name 'lola-*.db' | sort | tail -1)
test -n "$backup"
lola-restaura "$backup"
wait_for_port
echo "ok: a backup is made on stop and can be restored"

apt-get remove -y lola-server
if systemctl is-active --quiet lola-server; then
    echo "the service is still running after removing the package" >&2
    exit 1
fi
test -f "$data/lola.db"
test -f "$data/identity.key"
echo "ok: removing the package keeps the data"

apt-get install -y "$deb"
wait_for_port
echo "ok: installing again finds the same data"
