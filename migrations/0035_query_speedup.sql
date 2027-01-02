-- Materialize artist_plays, artist_identity_plays, per-user credited play totals, and ambiguous artist
-- base IDs via statement-level triggers, and add covering / top-N indexes so hot queries stay inside
-- small shared_buffers (64 MiB) without recomputing 4-way joins or scanning full heaps.

CREATE TABLE artist_plays_cache (
    user_id int NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    artist_id int NOT NULL,
    plays int NOT NULL,
    PRIMARY KEY (user_id, artist_id)
);
CREATE INDEX artist_plays_cache_top ON artist_plays_cache (user_id, plays DESC, artist_id);
CREATE INDEX artist_plays_cache_artist ON artist_plays_cache (artist_id, user_id) INCLUDE (plays);

CREATE TABLE artist_identity_plays_cache (
    user_id int NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    artist_id int NOT NULL,
    plays int NOT NULL,
    PRIMARY KEY (user_id, artist_id) INCLUDE (plays)
);
CREATE INDEX artist_identity_plays_cache_artist ON artist_identity_plays_cache (artist_id, user_id) INCLUDE (plays);

CREATE TABLE user_credited_totals (
    user_id int PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    plays bigint NOT NULL
);

CREATE TABLE ambiguous_artists (
    base_id int PRIMARY KEY
);

-- Backfill caches from existing views/tables before switching the views over.
INSERT INTO artist_plays_cache (user_id, artist_id, plays)
SELECT user_id, artist_id, plays FROM artist_plays WHERE plays > 0;

INSERT INTO artist_identity_plays_cache (user_id, artist_id, plays)
SELECT user_id, artist_id, plays FROM artist_identity_plays WHERE plays > 0;

INSERT INTO user_credited_totals (user_id, plays)
SELECT user_id, sum(plays)::bigint FROM credited_plays GROUP BY user_id HAVING sum(plays) > 0;

INSERT INTO ambiguous_artists (base_id)
SELECT coalesce(base_id, id)
FROM artists
WHERE mbid IS NOT NULL
GROUP BY coalesce(base_id, id)
HAVING count(DISTINCT mbid) > 1;

-- Views now read directly from the indexed cache tables (inlined by Postgres).
CREATE OR REPLACE VIEW artist_plays AS
    SELECT artist_id, user_id, plays FROM artist_plays_cache;

CREATE OR REPLACE VIEW artist_identity_plays AS
    SELECT artist_id, user_id, plays FROM artist_identity_plays_cache;

-- Shared delta helpers: lock in deterministic key order and only prune <= 0 rows when an UPDATE ran.
CREATE FUNCTION apply_artist_plays_delta(uids int[], aids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF uids IS NULL THEN RETURN; END IF;
    INSERT INTO artist_plays_cache (user_id, artist_id, plays)
    SELECT u, a, d FROM unnest(uids, aids, deltas) AS x(u, a, d)
    WHERE d > 0 ORDER BY u, a
    ON CONFLICT (user_id, artist_id) DO UPDATE SET plays = artist_plays_cache.plays + EXCLUDED.plays;

    UPDATE artist_plays_cache c SET plays = c.plays + x.d
    FROM (SELECT u, a, d FROM unnest(uids, aids, deltas) AS t(u, a, d) WHERE d < 0 ORDER BY u, a) x
    WHERE c.user_id = x.u AND c.artist_id = x.a;

    IF FOUND THEN
        DELETE FROM artist_plays_cache WHERE plays <= 0 AND user_id = ANY(uids);
    END IF;
END;
$$;

CREATE FUNCTION apply_artist_identity_plays_delta(uids int[], aids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    IF uids IS NULL THEN RETURN; END IF;
    INSERT INTO artist_identity_plays_cache (user_id, artist_id, plays)
    SELECT u, a, d FROM unnest(uids, aids, deltas) AS x(u, a, d)
    WHERE d > 0 ORDER BY u, a
    ON CONFLICT (user_id, artist_id) DO UPDATE SET plays = artist_identity_plays_cache.plays + EXCLUDED.plays;

    UPDATE artist_identity_plays_cache c SET plays = c.plays + x.d
    FROM (SELECT u, a, d FROM unnest(uids, aids, deltas) AS t(u, a, d) WHERE d < 0 ORDER BY u, a) x
    WHERE c.user_id = x.u AND c.artist_id = x.a;

    IF FOUND THEN
        DELETE FROM artist_identity_plays_cache WHERE plays <= 0 AND user_id = ANY(uids);
    END IF;
END;
$$;

CREATE FUNCTION apply_credited_rows(uids int[], aids int[], iids int[], deltas int[]) RETURNS void LANGUAGE plpgsql AS $$
DECLARE nu int[]; na int[]; nd int[]; iu int[]; ia int[]; id int[]; tu int[]; td bigint[];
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

        UPDATE user_credited_totals c SET plays = c.plays + x.d
        FROM (SELECT u, d FROM unnest(tu, td) AS t(u, d) WHERE d < 0 ORDER BY u) x
        WHERE c.user_id = x.u;

        IF FOUND THEN
            DELETE FROM user_credited_totals WHERE plays <= 0 AND user_id = ANY(tu);
        END IF;
    END IF;
END;
$$;

-- Statement-level triggers for user_artists -> artist_plays_cache.
CREATE FUNCTION trg_user_artists_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, sum(plays)::int AS p FROM new_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_user_artists_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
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

CREATE FUNCTION trg_user_artists_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, -sum(plays)::int AS p FROM old_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE TRIGGER user_artists_cache_ins AFTER INSERT ON user_artists
    REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artists_ins();
CREATE TRIGGER user_artists_cache_upd AFTER UPDATE ON user_artists
    REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artists_upd();
CREATE TRIGGER user_artists_cache_del AFTER DELETE ON user_artists
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artists_del();

-- Statement-level triggers for user_artist_identities -> artist_identity_plays_cache.
CREATE FUNCTION trg_user_artist_id_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, sum(plays)::int AS p FROM new_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_identity_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_user_artist_id_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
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

CREATE FUNCTION trg_user_artist_id_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(p) INTO u, a, d
    FROM (SELECT user_id, artist_id, -sum(plays)::int AS p FROM old_rows GROUP BY user_id, artist_id HAVING sum(plays) <> 0) x;
    PERFORM apply_artist_identity_plays_delta(u, a, d);
    RETURN NULL;
END;
$$;

CREATE TRIGGER user_artist_identities_cache_ins AFTER INSERT ON user_artist_identities
    REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artist_id_ins();
CREATE TRIGGER user_artist_identities_cache_upd AFTER UPDATE ON user_artist_identities
    REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artist_id_upd();
CREATE TRIGGER user_artist_identities_cache_del AFTER DELETE ON user_artist_identities
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_user_artist_id_del();

-- Statement-level triggers for user_recording_identities -> credited plays in all 3 caches.
CREATE FUNCTION trg_uri_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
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

CREATE FUNCTION trg_uri_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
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

CREATE FUNCTION trg_uri_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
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

CREATE TRIGGER uri_cache_ins AFTER INSERT ON user_recording_identities
    REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_uri_ins();
CREATE TRIGGER uri_cache_upd AFTER UPDATE ON user_recording_identities
    REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_uri_upd();
CREATE TRIGGER uri_cache_del AFTER DELETE ON user_recording_identities
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_uri_del();

-- Statement-level triggers for track_credits -> credited plays in all 3 caches.
CREATE FUNCTION trg_tc_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM new_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(p.user_id), array_agg(c.artist_id), array_agg(c.identity_id), array_agg(p.plays)
    INTO u, a, i, d
    FROM new_rows c
    JOIN tracks r ON r.mbid = c.recording AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id AND b.artist_id <> c.artist_id
    JOIN user_recording_identities p ON p.track_id = r.id;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_tc_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(user_id), array_agg(artist_id), array_agg(identity_id), array_agg(plays)
    INTO u, a, i, d
    FROM (
        SELECT p.user_id, c.artist_id, c.identity_id, p.plays
        FROM new_rows c
        JOIN tracks r ON r.mbid = c.recording AND r.base_id IS NOT NULL
        JOIN tracks b ON b.id = r.base_id AND b.artist_id <> c.artist_id
        JOIN user_recording_identities p ON p.track_id = r.id
        UNION ALL
        SELECT p.user_id, c.artist_id, c.identity_id, -p.plays
        FROM old_rows c
        JOIN tracks r ON r.mbid = c.recording AND r.base_id IS NOT NULL
        JOIN tracks b ON b.id = r.base_id AND b.artist_id <> c.artist_id
        JOIN user_recording_identities p ON p.track_id = r.id
    ) x;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_tc_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE u int[]; a int[]; i int[]; d int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(p.user_id), array_agg(c.artist_id), array_agg(c.identity_id), array_agg(-p.plays)
    INTO u, a, i, d
    FROM old_rows c
    JOIN tracks r ON r.mbid = c.recording AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id AND b.artist_id <> c.artist_id
    JOIN user_recording_identities p ON p.track_id = r.id;
    PERFORM apply_credited_rows(u, a, i, d);
    RETURN NULL;
END;
$$;

CREATE TRIGGER tc_cache_ins AFTER INSERT ON track_credits
    REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_tc_ins();
CREATE TRIGGER tc_cache_upd AFTER UPDATE ON track_credits
    REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_tc_upd();
CREATE TRIGGER tc_cache_del AFTER DELETE ON track_credits
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_tc_del();

-- Statement-level triggers for artists -> ambiguous_artists.
CREATE FUNCTION refresh_ambiguous_artists(base_ids int[]) RETURNS void LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM ambiguous_artists WHERE base_id = ANY(base_ids);
    INSERT INTO ambiguous_artists (base_id)
    SELECT x.b
    FROM unnest(base_ids) AS x(b)
    WHERE (
        SELECT count(DISTINCT a.mbid) > 1
        FROM artists a
        WHERE (a.id = x.b OR a.base_id = x.b) AND a.mbid IS NOT NULL
    )
    ORDER BY x.b
    ON CONFLICT DO NOTHING;
END;
$$;

CREATE FUNCTION trg_artists_ambig_ins() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[];
BEGIN
    SELECT array_agg(DISTINCT coalesce(base_id, id) ORDER BY coalesce(base_id, id)) INTO affected FROM new_rows WHERE mbid IS NOT NULL;
    IF affected IS NOT NULL THEN PERFORM refresh_ambiguous_artists(affected); END IF;
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_artists_ambig_upd() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[];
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
    IF affected IS NOT NULL THEN PERFORM refresh_ambiguous_artists(affected); END IF;
    RETURN NULL;
END;
$$;

CREATE FUNCTION trg_artists_ambig_del() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE affected int[];
BEGIN
    IF NOT EXISTS (SELECT 1 FROM old_rows) THEN RETURN NULL; END IF;
    SELECT array_agg(DISTINCT coalesce(base_id, id) ORDER BY coalesce(base_id, id)) INTO affected FROM old_rows WHERE mbid IS NOT NULL;
    IF affected IS NOT NULL THEN PERFORM refresh_ambiguous_artists(affected); END IF;
    RETURN NULL;
END;
$$;

CREATE TRIGGER artists_ambig_ins AFTER INSERT ON artists
    REFERENCING NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_artists_ambig_ins();
CREATE TRIGGER artists_ambig_upd AFTER UPDATE ON artists
    REFERENCING OLD TABLE AS old_rows NEW TABLE AS new_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_artists_ambig_upd();
CREATE TRIGGER artists_ambig_del AFTER DELETE ON artists
    REFERENCING OLD TABLE AS old_rows FOR EACH STATEMENT EXECUTE FUNCTION trg_artists_ambig_del();

-- Covering / Top-N indexes replacing narrower single-column indexes.
CREATE INDEX user_tracks_user_plays ON user_tracks (user_id, plays DESC, track_id);
DROP INDEX IF EXISTS user_tracks_by_user;

CREATE INDEX user_albums_user_plays ON user_albums (user_id, plays DESC, album_id);
DROP INDEX IF EXISTS user_albums_by_user;

CREATE INDEX user_recording_identities_user ON user_recording_identities (user_id, track_id) INCLUDE (plays);

CREATE INDEX tracks_id_artist ON tracks (id) INCLUDE (artist_id);
CREATE INDEX tracks_rec_id_lookup ON tracks (id) INCLUDE (mbid, artist_id) WHERE base_id IS NOT NULL;
