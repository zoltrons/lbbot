-- Eliminate server_top_alltime/server_artist_counts runtime joins and disk spills via
-- user_resolved_artists, merge redundant artist_plays_cache indexes, re-enable HOT updates
-- on counter/metadata tables, and cut trigger/FK overhead on bulk writes.

-- 1. Drop redundant per-row user_id FKs on trigger-maintained cache tables; a single
--    statement-level AFTER DELETE trigger on users cleans them all without per-row FK checks.
ALTER TABLE artist_plays_cache DROP CONSTRAINT IF EXISTS artist_plays_cache_user_id_fkey;
ALTER TABLE artist_identity_plays_cache DROP CONSTRAINT IF EXISTS artist_identity_plays_cache_user_id_fkey;
ALTER TABLE user_credited_totals DROP CONSTRAINT IF EXISTS user_credited_totals_user_id_fkey;

-- 2. Merge artist_plays_cache_pkey (user_id, artist_id) and artist_plays_cache_artist
--    (artist_id, user_id) INCLUDE (plays) into a single covering PK, cutting 1/3 of index writes.
ALTER TABLE artist_plays_cache DROP CONSTRAINT artist_plays_cache_pkey;
DROP INDEX IF EXISTS artist_plays_cache_artist;
ALTER TABLE artist_plays_cache ADD PRIMARY KEY (artist_id, user_id) INCLUDE (plays);

-- 3. Shrink user_artists / user_recording_identities secondary indexes and drop INCLUDE (plays)
--    so play-count bumps become HOT updates (zero index writes).
DROP INDEX IF EXISTS user_artists_user_rank;
CREATE INDEX user_artists_user ON user_artists (user_id);

DROP INDEX IF EXISTS user_recording_identities_user;
CREATE INDEX user_recording_identities_user ON user_recording_identities (user_id);

-- 4. Leave headroom for HOT updates on metadata and counter tables.
ALTER TABLE tracks SET (fillfactor = 85);
ALTER TABLE artists SET (fillfactor = 85);
ALTER TABLE albums SET (fillfactor = 85);
ALTER TABLE user_artists SET (fillfactor = 85);
ALTER TABLE user_recording_identities SET (fillfactor = 85);

-- 5. Per-user resolved artist plays: pre-subtracts exact identity plays from base artist plays
--    and collapses per-user MBID aliases so server_top_alltime and server_artist_counts read
--    one covering PK index with HashAggregate (no count(DISTINCT) sort, zero disk spill).
CREATE TABLE user_resolved_artists (
    user_id int NOT NULL,
    artist_id int NOT NULL,
    mbid uuid,
    plays int NOT NULL,
    PRIMARY KEY (user_id, artist_id) INCLUDE (mbid, plays)
);

-- Backfill user_resolved_artists from current caches.
INSERT INTO user_resolved_artists (user_id, artist_id, mbid, plays)
WITH exact AS (
    SELECT c.user_id, c.artist_id, c.plays, a.base_id, a.mbid
    FROM artist_identity_plays_cache c
    JOIN artists a ON a.id = c.artist_id
), known AS (
    SELECT user_id, base_id, sum(plays)::int AS plays FROM exact GROUP BY user_id, base_id
), named_rem AS (
    SELECT c.user_id, c.artist_id, c.plays - coalesce(k.plays, 0) AS plays,
           CASE WHEN x.base_id IS NULL THEN a.mbid END AS mbid
    FROM artist_plays_cache c
    LEFT JOIN known k ON k.user_id = c.user_id AND k.base_id = c.artist_id
    JOIN artists a ON a.id = c.artist_id
    LEFT JOIN ambiguous_artists x ON x.base_id = a.id
    WHERE c.plays > coalesce(k.plays, 0)
), resolved AS (
    SELECT user_id, mbid, artist_id, plays FROM exact
    UNION ALL
    SELECT user_id, mbid, artist_id, plays FROM named_rem
)
SELECT user_id, min(artist_id), mbid, sum(plays)::int
FROM resolved
GROUP BY user_id, mbid, CASE WHEN mbid IS NULL THEN artist_id END
ORDER BY user_id, min(artist_id);

-- Clean up all cache tables when a user is deleted.
CREATE FUNCTION trg_users_cache_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE uids int[];
BEGIN
    SELECT array_agg(id) INTO uids FROM old_rows;
    IF uids IS NULL THEN RETURN NULL; END IF;
    DELETE FROM artist_plays_cache WHERE user_id = ANY(uids);
    DELETE FROM artist_identity_plays_cache WHERE user_id = ANY(uids);
    DELETE FROM user_credited_totals WHERE user_id = ANY(uids);
    DELETE FROM user_resolved_artists WHERE user_id = ANY(uids);
    RETURN NULL;
END;
$$;

CREATE TRIGGER users_cache_del AFTER DELETE ON users
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_users_cache_del();

-- Full per-user rebuild of user_resolved_artists (used once after bulk imports when defer_resolved is on).
CREATE FUNCTION refresh_user_resolved_artists_full(uid int) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM user_resolved_artists WHERE user_id = uid;
    INSERT INTO user_resolved_artists (user_id, artist_id, mbid, plays)
    WITH exact AS (
        SELECT c.artist_id, c.plays, a.base_id, a.mbid
        FROM artist_identity_plays_cache c
        JOIN artists a ON a.id = c.artist_id
        WHERE c.user_id = uid
    ), known AS (
        SELECT base_id, sum(plays)::int AS plays FROM exact GROUP BY base_id
    ), named_rem AS (
        SELECT c.artist_id, c.plays - coalesce(k.plays, 0) AS plays,
               CASE WHEN x.base_id IS NULL THEN a.mbid END AS mbid
        FROM artist_plays_cache c
        LEFT JOIN known k ON k.base_id = c.artist_id
        JOIN artists a ON a.id = c.artist_id
        LEFT JOIN ambiguous_artists x ON x.base_id = a.id
        WHERE c.user_id = uid AND c.plays > coalesce(k.plays, 0)
    ), resolved AS (
        SELECT mbid, artist_id, plays FROM exact
        UNION ALL
        SELECT mbid, artist_id, plays FROM named_rem
    )
    SELECT uid, min(artist_id), mbid, sum(plays)::int
    FROM resolved
    GROUP BY mbid, CASE WHEN mbid IS NULL THEN artist_id END
    ORDER BY min(artist_id);
END;
$$;

-- Shared incremental refresh of user_resolved_artists over the full transitive (base_id <-> mbid)
-- connected component. When `uids` is NULL (artist metadata mutation), affected users are found via
-- indexed lookups on artist_plays_cache / artist_identity_plays_cache (avoiding any full scan of
-- user_resolved_artists unless artist rows were deleted).
CREATE FUNCTION refresh_resolved_artists(
    uids int[], base_ids int[], extra_mbids uuid[], deleted_ids int[]
) RETURNS void LANGUAGE plpgsql AS $$
DECLARE
    all_bases int[];
    all_mbids uuid[];
    closure_ids int[];
    closure_children int[];
    target_uids int[];
BEGIN
    WITH RECURSIVE comp(b) AS (
        SELECT unnest(base_ids)
        UNION
        SELECT coalesce(a.base_id, a.id) FROM artists a WHERE extra_mbids IS NOT NULL AND a.mbid = ANY(extra_mbids)
        UNION
        SELECT coalesce(a2.base_id, a2.id)
        FROM comp c
        JOIN artists a1 ON (a1.id = c.b OR a1.base_id = c.b) AND a1.mbid IS NOT NULL
        JOIN artists a2 ON a2.mbid = a1.mbid
    )
    SELECT array_agg(DISTINCT b ORDER BY b) INTO all_bases FROM comp WHERE b IS NOT NULL;

    SELECT array_agg(DISTINCT m) INTO all_mbids FROM (
        SELECT unnest(extra_mbids) AS m
        UNION
        SELECT a.mbid AS m FROM artists a
        WHERE all_bases IS NOT NULL AND (a.id = ANY(all_bases) OR a.base_id = ANY(all_bases)) AND a.mbid IS NOT NULL
    ) s WHERE m IS NOT NULL;

    SELECT array_agg(DISTINCT id ORDER BY id) INTO closure_ids FROM (
        SELECT unnest(deleted_ids) AS id
        UNION
        SELECT a.id FROM artists a WHERE all_bases IS NOT NULL AND (a.id = ANY(all_bases) OR a.base_id = ANY(all_bases))
    ) s WHERE id IS NOT NULL;

    IF closure_ids IS NULL AND all_mbids IS NULL THEN RETURN; END IF;

    SELECT array_agg(a.id ORDER BY a.id) INTO closure_children
    FROM artists a
    WHERE all_bases IS NOT NULL AND a.base_id = ANY(all_bases);

    IF uids IS NOT NULL THEN
        SELECT array_agg(DISTINCT u ORDER BY u) INTO target_uids FROM unnest(uids) AS x(u);
    ELSE
        SELECT array_agg(DISTINCT u ORDER BY u) INTO target_uids FROM (
            SELECT c.user_id AS u FROM artist_plays_cache c WHERE all_bases IS NOT NULL AND c.artist_id = ANY(all_bases)
            UNION
            SELECT c.user_id AS u FROM artist_identity_plays_cache c WHERE closure_children IS NOT NULL AND c.artist_id = ANY(closure_children)
            UNION
            SELECT r.user_id AS u FROM user_resolved_artists r
            WHERE deleted_ids IS NOT NULL AND r.artist_id = ANY(deleted_ids)
        ) s;
    END IF;

    IF target_uids IS NULL THEN RETURN; END IF;

    DELETE FROM user_resolved_artists r
    WHERE r.user_id = ANY(target_uids)
      AND ((closure_ids IS NOT NULL AND r.artist_id = ANY(closure_ids))
        OR (all_mbids IS NOT NULL AND r.mbid = ANY(all_mbids)));

    IF all_bases IS NULL THEN RETURN; END IF;

    INSERT INTO user_resolved_artists (user_id, artist_id, mbid, plays)
    WITH exact AS (
        SELECT c.user_id, c.artist_id, c.plays, a.base_id, a.mbid
        FROM artist_identity_plays_cache c
        JOIN artists a ON a.id = c.artist_id
        WHERE closure_children IS NOT NULL
          AND c.artist_id = ANY(closure_children)
          AND c.user_id = ANY(target_uids)
    ), known AS (
        SELECT user_id, base_id, sum(plays)::int AS plays FROM exact GROUP BY user_id, base_id
    ), named_rem AS (
        SELECT c.user_id, c.artist_id, c.plays - coalesce(k.plays, 0) AS plays,
               CASE WHEN x.base_id IS NULL THEN a.mbid END AS mbid
        FROM artist_plays_cache c
        LEFT JOIN known k ON k.user_id = c.user_id AND k.base_id = c.artist_id
        JOIN artists a ON a.id = c.artist_id
        LEFT JOIN ambiguous_artists x ON x.base_id = a.id
        WHERE c.artist_id = ANY(all_bases)
          AND c.user_id = ANY(target_uids)
          AND c.plays > coalesce(k.plays, 0)
    ), resolved AS (
        SELECT user_id, mbid, artist_id, plays FROM exact
        UNION ALL
        SELECT user_id, mbid, artist_id, plays FROM named_rem
    )
    SELECT user_id, min(artist_id), mbid, sum(plays)::int
    FROM resolved
    GROUP BY user_id, mbid, CASE WHEN mbid IS NULL THEN artist_id END
    ORDER BY user_id, min(artist_id);
END;
$$;

-- 6. Update delta helpers: use new PK (artist_id, user_id), skip negative UPDATE when all deltas > 0,
--    and keep user_resolved_artists in sync unless deferred by write_listens.
CREATE OR REPLACE FUNCTION apply_artist_plays_delta(uids int[], aids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
DECLARE has_neg boolean;
BEGIN
    IF uids IS NULL THEN RETURN; END IF;
    INSERT INTO artist_plays_cache (user_id, artist_id, plays)
    SELECT u, a, d FROM unnest(uids, aids, deltas) AS x(u, a, d)
    WHERE d > 0 ORDER BY a, u
    ON CONFLICT (artist_id, user_id) DO UPDATE SET plays = artist_plays_cache.plays + EXCLUDED.plays;

    SELECT EXISTS (SELECT 1 FROM unnest(deltas) AS d WHERE d < 0) INTO has_neg;
    IF has_neg THEN
        UPDATE artist_plays_cache c SET plays = c.plays + x.d
        FROM (SELECT u, a, d FROM unnest(uids, aids, deltas) AS t(u, a, d) WHERE d < 0 ORDER BY a, u) x
        WHERE c.artist_id = x.a AND c.user_id = x.u;

        IF FOUND THEN
            DELETE FROM artist_plays_cache WHERE plays <= 0 AND user_id = ANY(uids);
        END IF;
    END IF;

    IF current_setting('lbbot.defer_resolved', true) IS DISTINCT FROM 'on' THEN
        PERFORM refresh_resolved_artists(uids, aids, NULL, NULL);
    END IF;
END;
$$;

CREATE OR REPLACE FUNCTION apply_artist_identity_plays_delta(uids int[], aids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
DECLARE has_neg boolean; base_ids int[];
BEGIN
    IF uids IS NULL THEN RETURN; END IF;
    INSERT INTO artist_identity_plays_cache (user_id, artist_id, plays)
    SELECT u, a, d FROM unnest(uids, aids, deltas) AS x(u, a, d)
    WHERE d > 0 ORDER BY u, a
    ON CONFLICT (user_id, artist_id) DO UPDATE SET plays = artist_identity_plays_cache.plays + EXCLUDED.plays;

    SELECT EXISTS (SELECT 1 FROM unnest(deltas) AS d WHERE d < 0) INTO has_neg;
    IF has_neg THEN
        UPDATE artist_identity_plays_cache c SET plays = c.plays + x.d
        FROM (SELECT u, a, d FROM unnest(uids, aids, deltas) AS t(u, a, d) WHERE d < 0 ORDER BY u, a) x
        WHERE c.user_id = x.u AND c.artist_id = x.a;

        IF FOUND THEN
            DELETE FROM artist_identity_plays_cache WHERE plays <= 0 AND user_id = ANY(uids);
        END IF;
    END IF;

    IF current_setting('lbbot.defer_resolved', true) IS DISTINCT FROM 'on' THEN
        SELECT array_agg(DISTINCT a.base_id) INTO base_ids
        FROM artists a WHERE a.id = ANY(aids) AND a.base_id IS NOT NULL;
        IF base_ids IS NOT NULL THEN
            PERFORM refresh_resolved_artists(uids, base_ids, NULL, NULL);
        END IF;
    END IF;
END;
$$;

CREATE OR REPLACE FUNCTION apply_credited_rows(uids int[], aids int[], iids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
DECLARE nu int[]; na int[]; nd int[]; iu int[]; ia int[]; id int[]; tu int[]; td bigint[]; has_neg boolean;
BEGIN
    IF uids IS NULL THEN RETURN; END IF;
    SELECT array_agg(u), array_agg(a), array_agg(p) INTO nu, na, nd
    FROM (SELECT u, a, sum(d)::int AS p FROM unnest(uids, aids, deltas) AS x(u, a, d) GROUP BY u, a HAVING sum(d) <> 0) s;

    SELECT array_agg(u), array_agg(i), array_agg(p) INTO iu, ia, id
    FROM (SELECT u, i, sum(d)::int AS p FROM unnest(uids, iids, deltas) AS x(u, i, d) WHERE i IS NOT NULL GROUP BY u, i HAVING sum(d) <> 0) s;

    SELECT array_agg(u), array_agg(p) INTO tu, td
    FROM (SELECT u, sum(d)::bigint AS p FROM unnest(uids, deltas) AS x(u, d) GROUP BY u HAVING sum(d) <> 0) s;

    PERFORM apply_artist_plays_delta(nu, na, nd);
    PERFORM apply_artist_identity_plays_delta(iu, ia, id);

    IF tu IS NOT NULL THEN
        INSERT INTO user_credited_totals (user_id, plays)
        SELECT u, d FROM unnest(tu, td) AS x(u, d) WHERE d > 0 ORDER BY u
        ON CONFLICT (user_id) DO UPDATE SET plays = user_credited_totals.plays + EXCLUDED.plays;

        SELECT EXISTS (SELECT 1 FROM unnest(td) AS d WHERE d < 0) INTO has_neg;
        IF has_neg THEN
            UPDATE user_credited_totals c SET plays = c.plays + x.d
            FROM (SELECT u, d FROM unnest(tu, td) AS t(u, d) WHERE d < 0 ORDER BY u) x
            WHERE c.user_id = x.u;

            IF FOUND THEN
                DELETE FROM user_credited_totals WHERE plays <= 0 AND user_id = ANY(tu);
            END IF;
        END IF;
    END IF;
END;
$$;

-- 7. Guard counter DELETE/INSERT/UPDATE triggers with lbbot.skip_cache_triggers so
--    clear_listening_data can wipe per-user caches directly in O(1) statements.
CREATE OR REPLACE FUNCTION trg_user_artists_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, sum(plays)::int AS p FROM new_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_user_artists_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (
        SELECT user_id, artist_id, sum(p)::int AS p FROM (
            SELECT user_id, artist_id, plays AS p FROM new_rows
            UNION ALL
            SELECT user_id, artist_id, -plays AS p FROM old_rows
        ) raw GROUP BY user_id, artist_id HAVING sum(p) <> 0
    ) x;
    PERFORM apply_artist_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_user_artists_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, -sum(plays)::int AS p FROM old_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_user_artist_id_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, sum(plays)::int AS p FROM new_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_identity_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_user_artist_id_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (
        SELECT user_id, artist_id, sum(p)::int AS p FROM (
            SELECT user_id, artist_id, plays AS p FROM new_rows
            UNION ALL
            SELECT user_id, artist_id, -plays AS p FROM old_rows
        ) raw GROUP BY user_id, artist_id HAVING sum(p) <> 0
    ) x;
    PERFORM apply_artist_identity_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_user_artist_id_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, -sum(plays)::int AS p FROM old_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_identity_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_uri_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(p.user_id), array_agg(c.artist_id), array_agg(c.identity_id), array_agg(p.plays)
    INTO u, a, i, d
    FROM new_rows p
    JOIN tracks r ON r.id = p.track_id AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id
    JOIN track_credits c ON c.recording = r.mbid AND b.artist_id <> c.artist_id;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_uri_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    WITH rec_delta AS (
        SELECT track_id, user_id, sum(p)::int AS plays FROM (
            SELECT track_id, user_id, plays AS p FROM new_rows
            UNION ALL
            SELECT track_id, user_id, -plays AS p FROM old_rows
        ) x GROUP BY track_id, user_id HAVING sum(p) <> 0
    )
    SELECT array_agg(p.user_id), array_agg(c.artist_id), array_agg(c.identity_id), array_agg(p.plays)
    INTO u, a, i, d
    FROM rec_delta p
    JOIN tracks r ON r.id = p.track_id AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id
    JOIN track_credits c ON c.recording = r.mbid AND b.artist_id <> c.artist_id;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_uri_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF current_setting('lbbot.skip_cache_triggers', true) = 'on' OR NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(p.user_id), array_agg(c.artist_id), array_agg(c.identity_id), array_agg(-p.plays)
    INTO u, a, i, d
    FROM old_rows p
    JOIN tracks r ON r.id = p.track_id AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id
    JOIN track_credits c ON c.recording = r.mbid AND b.artist_id <> c.artist_id;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

-- 8. Update artists triggers to also refresh user_resolved_artists when MBIDs / base_ids change or rows are deleted.
CREATE OR REPLACE FUNCTION trg_artists_ambig_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[]; mbids uuid[];
BEGIN
    SELECT array_agg(DISTINCT coalesce(base_id, id) ORDER BY coalesce(base_id, id)),
           array_agg(DISTINCT mbid)
    INTO affected, mbids
    FROM new_rows WHERE mbid IS NOT NULL;
    IF affected IS NOT NULL THEN
        PERFORM refresh_ambiguous_artists(affected);
        PERFORM refresh_resolved_artists(NULL, affected, mbids, NULL);
    END IF;
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_artists_ambig_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[]; mbids uuid[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(DISTINCT b ORDER BY b) INTO affected FROM (
        SELECT coalesce(n.base_id, n.id) AS b
        FROM new_rows n JOIN old_rows o ON o.id = n.id
        WHERE o.mbid IS DISTINCT FROM n.mbid OR o.base_id IS DISTINCT FROM n.base_id
        UNION
        SELECT coalesce(o.base_id, o.id) AS b
        FROM new_rows n JOIN old_rows o ON o.id = n.id
        WHERE o.mbid IS DISTINCT FROM n.mbid OR o.base_id IS DISTINCT FROM n.base_id
    ) x;
    IF affected IS NOT NULL THEN
        SELECT array_agg(DISTINCT m) INTO mbids FROM (
            SELECT n.mbid AS m FROM new_rows n JOIN old_rows o ON o.id = n.id
            WHERE o.mbid IS DISTINCT FROM n.mbid OR o.base_id IS DISTINCT FROM n.base_id
            UNION
            SELECT o.mbid AS m FROM new_rows n JOIN old_rows o ON o.id = n.id
            WHERE o.mbid IS DISTINCT FROM n.mbid OR o.base_id IS DISTINCT FROM n.base_id
        ) y WHERE m IS NOT NULL;
        PERFORM refresh_ambiguous_artists(affected);
        PERFORM refresh_resolved_artists(NULL, affected, mbids, NULL);
    END IF;
    RETURN NULL;
END;
$$;

CREATE OR REPLACE FUNCTION trg_artists_ambig_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[]; mbids uuid[]; del_ids int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(DISTINCT coalesce(base_id, id) ORDER BY coalesce(base_id, id)) FILTER (WHERE mbid IS NOT NULL),
           array_agg(DISTINCT mbid) FILTER (WHERE mbid IS NOT NULL),
           array_agg(id ORDER BY id)
    INTO affected, mbids, del_ids
    FROM old_rows;
    IF affected IS NOT NULL THEN
        PERFORM refresh_ambiguous_artists(affected);
    END IF;
    PERFORM refresh_resolved_artists(NULL, affected, mbids, del_ids);
    RETURN NULL;
END;
$$;
