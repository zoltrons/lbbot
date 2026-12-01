-- The other artists credited on a recording, besides the one its track is filed under (`tracks.artist_id`). A
-- listen counts for every credited artist, like ListenBrainz: "Daniel Hart & The Vampire Lestat" counts for both.
-- Keyed by the recording's MusicBrainz id, not a track row: "Song" and "Song (feat. B)" share a track row but not
-- their credits, and a title MusicBrainz corrects later lands on a new track row but keeps its recording id.
CREATE TABLE track_credits (
    recording uuid NOT NULL,
    artist_id int NOT NULL,    -- base artist (artists.base_id IS NULL)
    identity_id int,           -- the exact artist (base_id + mbid), when MusicBrainz named it
    PRIMARY KEY (recording, artist_id)
);
CREATE INDEX track_credits_artist ON track_credits (artist_id);
CREATE INDEX tracks_recording ON tracks (mbid) WHERE base_id IS NOT NULL;

-- Each user's plays of a recording, for every artist it credits besides the one its track is filed under.
CREATE VIEW credited_plays AS
    SELECT c.artist_id, c.identity_id, p.user_id, p.plays
    FROM track_credits c
    JOIN tracks r ON r.mbid = c.recording AND r.base_id IS NOT NULL
    JOIN tracks b ON b.id = r.base_id
    JOIN user_recording_identities p ON p.track_id = r.id
    WHERE b.artist_id <> c.artist_id;

-- Artist counters as commands read them: the stored ones plus the credited plays.
CREATE VIEW artist_plays AS
    SELECT artist_id, user_id, sum(plays)::int AS plays FROM (
        SELECT artist_id, user_id, plays FROM user_artists
        UNION ALL
        SELECT artist_id, user_id, plays FROM credited_plays
    ) x GROUP BY artist_id, user_id;

CREATE VIEW artist_identity_plays AS
    SELECT artist_id, user_id, sum(plays)::int AS plays FROM (
        SELECT artist_id, user_id, plays FROM user_artist_identities
        UNION ALL
        SELECT identity_id, user_id, plays FROM credited_plays WHERE identity_id IS NOT NULL
    ) x GROUP BY artist_id, user_id;

-- Credits are read from the listens as they come in. Accounts indexed before this read their listens once more
-- for them (see `ingest::credits_loop`); their history and counters stay as they are.
ALTER TABLE users ADD COLUMN credits_scanned boolean NOT NULL DEFAULT false;
