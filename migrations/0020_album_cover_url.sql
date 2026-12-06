-- Resolved fallback cover URL (from Spotify oEmbed or iTunes Search) for albums without Cover Art Archive art.
ALTER TABLE albums ADD COLUMN IF NOT EXISTS cover_url text;
