# The server package

`build-deb.sh` builds `lola-server_<version>_amd64.deb` from a release binary.

**Keep the .deb that is installed now before installing a new one.** It is the
way back, and the system does not keep it for you.

## Go back to the previous package

Before a new version changes the database, the server copies it to
`/var/lib/lola/backups/before-migration-<schema>-<date>.db`, where `<schema>` is
the number of the database before the change. An old version cannot open a
database that a newer one changed, so go back in this order:

1. Install the old package:

   ```
   sudo apt-get install --allow-downgrades ./lola-server_<old version>_amd64.deb
   ```

2. Find the schema of the old version. If the database is newer, the server does
   not start and its log says so, with the schema of the old version in the
   brackets: `database version 4 is newer than this build (3)`.

   ```
   sudo journalctl -u lola-server -n 20
   ```

   If it starts, the update did not change the database: stop here, the old
   version works with the data as it is.

3. Find the newest copy of that schema, not of a higher one:

   ```
   sudo ls /var/lib/lola/backups
   ```

4. Put it back. What was taken after the update is not in it. Run
   `reset-failed` first: after restarting too many times systemd would not start
   the server again.

   ```
   sudo systemctl reset-failed lola-server
   sudo lola-restaura /var/lib/lola/backups/before-migration-<schema>-<date>.db
   ```

The server keeps the newest 5 `before-migration-` copies of each schema, and the
newest 5 `before-restore-` copies.
