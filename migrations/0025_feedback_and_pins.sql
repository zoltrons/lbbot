-- Recording love/hate feedback (score: 1 = love, -1 = hate) imported from ListenBrainz exports.
CREATE TABLE user_feedback (
    user_id   int      NOT NULL,
    recording uuid     NOT NULL,
    score     smallint NOT NULL,
    created   bigint   NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, recording)
);

-- Pinned recordings imported from ListenBrainz exports.
CREATE TABLE user_pins (
    user_id      int    NOT NULL,
    recording    uuid,
    blurb        text,
    created      bigint NOT NULL,
    pinned_until bigint NOT NULL DEFAULT 0,
    PRIMARY KEY (user_id, created)
);
