-- Small facts about this database. `epoch` is a new random id each time the
-- server goes back to a backup, so a device never mixes two histories.
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
