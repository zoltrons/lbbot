-- Bumped when stored history chunks gain new metadata (e.g., format 4 listen services).
-- Existing indexed users default to 0 so `/update` can automatically backfill from an existing export.
ALTER TABLE users ADD COLUMN history_version smallint NOT NULL DEFAULT 0;
