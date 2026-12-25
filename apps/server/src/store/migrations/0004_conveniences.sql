-- Null until the device is here again.
ALTER TABLE devices ADD COLUMN last_seen_at INTEGER;

CREATE TABLE category_colours (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
CREATE TABLE replaced_menus (id TEXT PRIMARY KEY, data TEXT NOT NULL) WITHOUT ROWID;
