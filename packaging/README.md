# The server package

`build-deb.sh` builds `lola-server_<version>_amd64.deb` from a release binary.

**Keep the .deb that is installed now before installing a new one.** It is the
way back, and the system does not keep it for you.

## Go back to the previous package

Before a new version changes the database, the server copies it to
`/var/lib/lola/backups/before-migration-<schema>-<date>.db`. An old version
cannot open a database that a newer one changed, so go back in this order:

1. Install the old package:

   ```
   sudo apt-get install --allow-downgrades ./lola-server_<old version>_amd64.deb
   ```

2. Find the copy made before the update (the newest `before-migration-`):

   ```
   sudo ls /var/lib/lola/backups
   ```

   If the update did not change the database there is no new copy: stop here,
   the old version works with the data as it is.

3. Put it back. What was taken after the update is not in it:

   ```
   sudo lola-restaura /var/lib/lola/backups/before-migration-<schema>-<date>.db
   ```

4. If the old version restarted too many times before the copy was back, systemd
   stops trying and `lola-restaura` ends with an error although the data is
   restored. Then:

   ```
   sudo systemctl reset-failed lola-server
   sudo systemctl start lola-server
   ```

The server keeps the newest 5 `before-migration-` and `before-restore-` copies.
