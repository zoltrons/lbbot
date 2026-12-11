-- Existing duplicate links retain their private histories and memberships. Only the
-- oldest user row for a profile participates in each ranking scope. Filter before
-- blocks/privacy so a second connection cannot bypass the first one's exclusion.
CREATE VIEW ranked_users AS
SELECT u.* FROM users u
WHERE NOT EXISTS (
    SELECT 1 FROM users earlier
    WHERE lower(earlier.lb_name) = lower(u.lb_name) AND earlier.id < u.id
);

CREATE VIEW ranked_members AS
SELECT gm.* FROM guild_members gm JOIN users u ON u.id = gm.user_id
WHERE NOT EXISTS (
    SELECT 1 FROM users earlier JOIN guild_members other ON other.user_id = earlier.id
    WHERE lower(earlier.lb_name) = lower(u.lb_name) AND earlier.id < u.id
      AND other.guild_hash = gm.guild_hash
);

CREATE VIEW ranked_crowns AS
SELECT c.* FROM guild_crowns c JOIN ranked_members gm
    ON gm.guild_hash = c.guild_hash AND gm.user_id = c.user_id;
