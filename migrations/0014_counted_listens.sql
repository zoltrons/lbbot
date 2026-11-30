-- Rows kept from ListenBrainz but left out of every count (see `history::Uncounted`). `listens` counts the rest,
-- so the number of stored rows is listens + skipped + duplicates.
ALTER TABLE users ADD COLUMN skipped int NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN duplicates int NOT NULL DEFAULT 0;
-- Histories written before these rules are rebuilt from ListenBrainz in the background (see `ingest::rebuild_loop`).
ALTER TABLE users ADD COLUMN counting_version smallint NOT NULL DEFAULT 0;

-- What players said about an album, the first time any of them did: the release group and release from tagged
-- files, and Spotify's album id. `release` is the digital release chosen from them (see `meta::album_release`).
ALTER TABLE albums ADD COLUMN mbid uuid;
ALTER TABLE albums ADD COLUMN release_hint uuid;
ALTER TABLE albums ADD COLUMN spotify_album text;
ALTER TABLE albums ADD COLUMN release uuid;
ALTER TABLE albums ADD COLUMN release_checked timestamptz;
