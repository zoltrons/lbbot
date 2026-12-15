CREATE TABLE featured_log (
    id            serial PRIMARY KEY,
    featured_at   bigint NOT NULL,
    user_id       int REFERENCES users(id) ON DELETE SET NULL,
    mode          smallint NOT NULL,
    release_group text NOT NULL,
    album_name    text NOT NULL,
    artist_name   text NOT NULL,
    artist_mbid   text,
    cover_url     text NOT NULL
);

CREATE INDEX featured_log_at ON featured_log (featured_at DESC, id DESC);
CREATE INDEX featured_log_user ON featured_log (user_id, featured_at DESC, id DESC) WHERE user_id IS NOT NULL;

ALTER TABLE featured_avatar ADD COLUMN log_id int REFERENCES featured_log(id) ON DELETE SET NULL;
