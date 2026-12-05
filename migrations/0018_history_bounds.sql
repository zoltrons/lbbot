-- Store each chunk's latest timestamp so windowed history queries skip older chunks in SQL.
-- Older rows stay NULL and are still inspected when needed.
ALTER TABLE history ADD COLUMN max_ts bigint;
