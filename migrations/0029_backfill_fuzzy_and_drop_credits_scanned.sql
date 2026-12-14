-- Mark pre-0024 base artist/track MBIDs as fuzzy so authoritative ListenBrainz `mbid_mapping`
-- updates can replace old wrong guessed IDs (matching IDs are unchanged).
UPDATE artists SET mbid_fuzzy = TRUE WHERE base_id IS NULL AND mbid IS NOT NULL;
UPDATE tracks SET mbid_fuzzy = TRUE WHERE base_id IS NULL AND mbid IS NOT NULL;

-- Drop dead column left over after removing legacy `/listens` credit scanning;
-- recreate `ranked_users` since its `SELECT u.*` expands to columns at creation time.
DROP VIEW IF EXISTS ranked_users;
ALTER TABLE users DROP COLUMN IF EXISTS credits_scanned;
CREATE VIEW ranked_users AS
SELECT u.* FROM users u
WHERE NOT EXISTS (
    SELECT 1 FROM users earlier
    WHERE lower(earlier.lb_name) = lower(u.lb_name) AND earlier.id < u.id
);
