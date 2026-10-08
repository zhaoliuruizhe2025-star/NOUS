CREATE TABLE raw_user_turns (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    text TEXT NOT NULL CHECK (length(trim(text)) > 0),
    submitted_at_ms INTEGER NOT NULL CHECK (submitted_at_ms >= 0),
    FOREIGN KEY (subject_id) REFERENCES self_subjects(id) ON DELETE RESTRICT
);

CREATE INDEX raw_user_turns_subject_time_idx
    ON raw_user_turns(subject_id, submitted_at_ms, id);

CREATE TRIGGER raw_user_turns_immutable
BEFORE UPDATE ON raw_user_turns
BEGIN
    SELECT RAISE(ABORT, 'raw user turns are immutable');
END;

UPDATE app_metadata SET value = '6' WHERE key = 'schema_version';
