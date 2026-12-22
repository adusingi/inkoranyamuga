-- The dictionary in D1. `cargo xtask seed` writes the rows (see the
-- RUNBOOK); the Worker reads only `dictionary_current` and
-- `dictionary_chunks`.

-- The 19 domains, with the ids of production (1 to 19 in name order).
CREATE TABLE domains (
  id   INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE
);

-- The entries, with the ids of production (the position in
-- data/dictionary.json). The term lists are JSON arrays of strings.
CREATE TABLE entries (
  id             INTEGER PRIMARY KEY,
  entry_id       TEXT NOT NULL UNIQUE,
  headword_kin   TEXT NOT NULL,
  pronunciation  TEXT,
  synonym_kin    TEXT,
  english_terms  TEXT NOT NULL DEFAULT '[]',
  french_terms   TEXT NOT NULL DEFAULT '[]',
  domain_id      INTEGER REFERENCES domains(id),
  definition_kin TEXT NOT NULL,
  source_page    INTEGER,
  source_year    INTEGER
);

-- The stored form of the search index (`ink_core::Index::to_stored_json`),
-- cut into pieces: one SQL statement may have at most 100,000 bytes.
-- `version` is a hash of the whole text; the pieces of one version, in
-- `seq` order (0, 1, 2 …), join to that text.
CREATE TABLE dictionary_chunks (
  version TEXT NOT NULL,
  seq     INTEGER NOT NULL,
  body    TEXT NOT NULL,
  PRIMARY KEY (version, seq)
) WITHOUT ROWID;

-- The version that the Worker loads: one row, with the number of pieces
-- and the length of the joined text in bytes, so a Worker can see a load
-- that is not complete.
CREATE TABLE dictionary_current (
  id      INTEGER PRIMARY KEY CHECK (id = 1),
  version TEXT NOT NULL,
  chunks  INTEGER NOT NULL,
  bytes   INTEGER NOT NULL
);
