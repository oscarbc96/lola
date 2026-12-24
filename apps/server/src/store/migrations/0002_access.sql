-- Who can connect and what as. Nothing here is a secret as it is.

-- `key_digest` is the SHA-256 of a random key that only the device has.
-- Unlinked ones stay, to tell the device why it cannot get in.
CREATE TABLE devices (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    role TEXT NOT NULL,
    key_digest TEXT NOT NULL,
    linked_at INTEGER NOT NULL,
    unlinked_at INTEGER
) WITHOUT ROWID;

-- The waiters that entered their PIN on a device since it is used by waiters.
CREATE TABLE shifts (
    device TEXT NOT NULL REFERENCES devices (id),
    staff TEXT NOT NULL,
    PRIMARY KEY (device, staff)
) WITHOUT ROWID;

-- Argon2 hashes. `who` is `admin` or the identifier of a waiter.
CREATE TABLE pins (
    who TEXT PRIMARY KEY,
    hash TEXT NOT NULL
) WITHOUT ROWID;

-- `wrong` counts the bad codes in a row since this one was made.
CREATE TABLE pairing_codes (
    digest TEXT PRIMARY KEY,
    role TEXT NOT NULL,
    expires_at INTEGER NOT NULL,
    wrong INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

-- One row. The password is encrypted with the key in `wifi.key`.
CREATE TABLE wifi (
    one INTEGER PRIMARY KEY CHECK (one = 1),
    name TEXT NOT NULL,
    password BLOB NOT NULL
);
