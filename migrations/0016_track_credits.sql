-- The other artists credited on a track, besides the one it is filed under (`tracks.artist_id`). A listen counts
-- for every credited artist, like ListenBrainz: "Daniel Hart & The Vampire Lestat" counts for both.
-- One row per track and artist, not per listen; the extra plays come from `user_tracks` when they are read.
CREATE TABLE track_credits (
    track_id int NOT NULL,     -- base track (tracks.base_id IS NULL)
    artist_id int NOT NULL,    -- base artist (artists.base_id IS NULL)
    identity_id int,           -- the exact artist (base_id + mbid), when MusicBrainz named it
    PRIMARY KEY (track_id, artist_id)
);
CREATE INDEX track_credits_artist ON track_credits (artist_id);
CREATE INDEX track_credits_identity ON track_credits (identity_id) WHERE identity_id IS NOT NULL;

-- Artist counters as commands read them: the stored ones plus the plays of tracks that also credit the artist.
CREATE VIEW artist_plays AS
    SELECT artist_id, user_id, sum(plays)::int AS plays FROM (
        SELECT artist_id, user_id, plays FROM user_artists
        UNION ALL
        SELECT c.artist_id, t.user_id, t.plays FROM track_credits c JOIN user_tracks t ON t.track_id = c.track_id
    ) x GROUP BY artist_id, user_id;

CREATE VIEW artist_identity_plays AS
    SELECT artist_id, user_id, sum(plays)::int AS plays FROM (
        SELECT artist_id, user_id, plays FROM user_artist_identities
        UNION ALL
        SELECT c.identity_id, t.user_id, t.plays FROM track_credits c JOIN user_tracks t ON t.track_id = c.track_id
        WHERE c.identity_id IS NOT NULL
    ) x GROUP BY artist_id, user_id;

-- Credits are read from the listens as they come in. Accounts indexed before this read their listens once more
-- for them (see `ingest::credits_loop`); their history and counters stay as they are.
ALTER TABLE users ADD COLUMN credits_scanned boolean NOT NULL DEFAULT false;
