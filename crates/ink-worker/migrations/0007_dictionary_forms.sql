-- The current version of each stored form of the search index (ticket 22).
-- The Worker reads the row of its form: form 3 (`ink-index/3|`) since
-- ticket 22. `dictionary_current` (0001) stays the row of form 2, which the
-- Workers before ticket 22 read; the seed writes both forms of the same
-- data, so such a Worker keeps working between the seed and the deploy,
-- and after a rollback. `chunks` and `bytes` have the meaning of
-- `dictionary_current`.
CREATE TABLE dictionary_forms (
  form    INTEGER PRIMARY KEY,
  version TEXT NOT NULL,
  chunks  INTEGER NOT NULL,
  bytes   INTEGER NOT NULL
);
