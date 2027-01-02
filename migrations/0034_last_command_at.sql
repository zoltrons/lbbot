ALTER TABLE users
    ADD COLUMN last_command_at BIGINT NOT NULL DEFAULT (extract(epoch FROM now())::bigint);
