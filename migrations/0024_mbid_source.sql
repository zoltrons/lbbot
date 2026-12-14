-- Track whether a base row's MBID came from a fuzzy name lookup or unverified client tag
-- so an authoritative ListenBrainz mbid_mapping on a real listen can supersede it.
ALTER TABLE artists ADD COLUMN mbid_fuzzy boolean NOT NULL DEFAULT false;
ALTER TABLE tracks  ADD COLUMN mbid_fuzzy boolean NOT NULL DEFAULT false;
