-- Index artists.mbid so canonical/alias lookups (e.g. artist_canonical_ids) avoid full-table scans.
CREATE INDEX artists_mbid ON artists (mbid) WHERE mbid IS NOT NULL;
