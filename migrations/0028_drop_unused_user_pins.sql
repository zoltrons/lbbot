-- Pinned recordings are read live from ListenBrainz's public `/1/{u}/pins` API,
-- so the unused export-only `user_pins` table is dropped.
DROP TABLE IF EXISTS user_pins;
