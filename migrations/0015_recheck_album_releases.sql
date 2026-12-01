-- Album releases picked before a pick had to belong to the album's own release group can show another album
-- with the same title. Forget them; the next card picks again under the new rule, charts use the group cover meanwhile.
UPDATE albums SET release = NULL, release_checked = NULL WHERE release IS NOT NULL;
