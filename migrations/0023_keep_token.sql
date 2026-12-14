-- Users may opt in during /login to keep their encrypted ListenBrainz token
-- so full history rebuilds (,update full) can use the official Export API
-- without re-logging in. Default is false (delete token after initial import).
ALTER TABLE users ADD COLUMN keep_token boolean NOT NULL DEFAULT false;
