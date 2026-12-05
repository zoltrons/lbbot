-- Persistent server crowns, server-level WhoKnows/crown settings, and server user blocks.
ALTER TABLE guilds ALTER COLUMN prefix SET DEFAULT ',';
ALTER TABLE guilds ADD COLUMN crown_min_plays int NOT NULL DEFAULT 30;
ALTER TABLE guilds ADD COLUMN crowns_enabled boolean NOT NULL DEFAULT true;

CREATE TABLE guild_crowns (
    guild_hash bigint NOT NULL,
    artist_id  int NOT NULL,
    user_id    int NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    plays      int NOT NULL,
    claimed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (guild_hash, artist_id)
);
CREATE INDEX guild_crowns_user ON guild_crowns (guild_hash, user_id);

CREATE TABLE guild_blocks (
    guild_hash   bigint NOT NULL,
    user_id      int NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    self_blocked boolean NOT NULL DEFAULT false,
    blocked_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (guild_hash, user_id)
);
