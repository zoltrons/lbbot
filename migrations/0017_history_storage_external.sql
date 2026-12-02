-- History chunks are zstd-compressed by the bot; let Postgres store them out of line without trying to
-- compress them again on every write. Existing rows keep their storage until rewritten.
ALTER TABLE history ALTER COLUMN data SET STORAGE EXTERNAL;
