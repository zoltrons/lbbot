-- Never delete or reassign historical links automatically. The login transaction
-- also protects the name on installations that still have conflicts.
DO $$
BEGIN
    IF EXISTS (SELECT lower(lb_name) FROM users GROUP BY lower(lb_name) HAVING count(*) > 1) THEN
        CREATE INDEX users_lb_name_lookup ON users (lower(lb_name));
        RAISE WARNING 'Duplicate ListenBrainz links exist. Resolve them before adding the unique index.';
    ELSE
        CREATE UNIQUE INDEX users_lb_name_unique ON users (lower(lb_name));
    END IF;
END $$;
