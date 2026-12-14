-- Flagged when a background or manual sync detects a drastic listen-count divergence
-- so the bot can prompt users (especially those without a stored token) to re-import via Export.
ALTER TABLE users ADD COLUMN reexport_needed boolean NOT NULL DEFAULT false;
