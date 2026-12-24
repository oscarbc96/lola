-- What there is now. One row per thing, as JSON: the rules read it whole from
-- memory, and SQL only looks things up by identifier.
CREATE TABLE articles (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE daily_menus (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE tables (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE staff (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE stock (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE occupied (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE freed_at (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE merged (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;

-- With their sections, units and payments. Closed ones stay until
-- administration deletes them.
CREATE TABLE sittings (
    id TEXT PRIMARY KEY,
    data TEXT NOT NULL,
    closed_at INTEGER GENERATED ALWAYS AS (data ->> '$.closed_at') VIRTUAL
) WITHOUT ROWID;
CREATE INDEX sittings_closed_at ON sittings (closed_at);

-- `place` keeps them oldest first.
CREATE TABLE notices (
    place INTEGER PRIMARY KEY,
    id TEXT NOT NULL UNIQUE,
    data TEXT NOT NULL
);

-- Numbered from 1 without gaps; the old ones are deleted.
CREATE TABLE events (
    seq INTEGER PRIMARY KEY,
    at INTEGER NOT NULL,
    data TEXT NOT NULL
);
CREATE INDEX events_at ON events (at);

-- The answer to every command, kept for good: a phone can come back with its
-- queue after any time.
CREATE TABLE commands (
    id TEXT PRIMARY KEY,
    device TEXT NOT NULL,
    at INTEGER NOT NULL,
    outcome TEXT NOT NULL
) WITHOUT ROWID;
