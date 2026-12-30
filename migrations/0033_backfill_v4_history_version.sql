-- Histories with 3+ chunks whose chunks are all already format 4 (listen services) were already
-- full-imported after migration 0031, so mark them at history_version = 1 to avoid a redundant backfill.
-- 1- and 2-chunk histories are left at 0 because a 1,000-listen `check_recent` reconciliation can overlap
-- chunk 0 (4,096 rows) and re-encode both chunks as format 4 while older rows still lack service metadata.
UPDATE users u
SET history_version = 1
WHERE u.indexed
  AND u.history_version = 0
  AND (
      SELECT count(*) > 2 AND bool_and(octet_length(h.data) > 0 AND get_byte(h.data, 0) = 4)
      FROM history h
      WHERE h.user_id = u.id
  );
