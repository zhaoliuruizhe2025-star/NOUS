CREATE TABLE decision_outcome_revisions (
    decision_id TEXT,
    outcome_id TEXT,
    revision INTEGER NOT NULL CHECK (revision >= 0),
    description TEXT CHECK (length(trim(description)) > 0),
    reported_date TEXT CHECK (reported_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
    user_meaning TEXT CHECK (length(trim(user_meaning)) > 0),
    recorded_at_ms INTEGER NOT NULL CHECK (recorded_at_ms >= 0),
    CHECK ((decision_id IS NULL) <> (outcome_id IS NULL)),
    CHECK ((revision = 0) = (description IS NULL)),
    UNIQUE (decision_id, revision),
    UNIQUE (outcome_id, revision),
    FOREIGN KEY (decision_id) REFERENCES decisions(id) ON DELETE CASCADE,
    FOREIGN KEY (outcome_id) REFERENCES outcomes(id) ON DELETE CASCADE
);

CREATE TRIGGER decision_outcome_revision_immutable
BEFORE UPDATE ON decision_outcome_revisions
BEGIN
    SELECT RAISE(ABORT, 'decision_outcome_revision_immutable');
END;

UPDATE app_metadata SET value = '15' WHERE key = 'schema_version';
