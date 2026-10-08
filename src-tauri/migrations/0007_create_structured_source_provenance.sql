-- Typed, version-bound source provenance. Existing records deliberately receive no origin.
CREATE UNIQUE INDEX raw_user_turns_id_subject_unique_idx ON raw_user_turns(id, subject_id);
CREATE UNIQUE INDEX situation_corrections_target_subject_sequence_unique_idx
    ON situation_corrections(situation_id, subject_id, correction_sequence);
CREATE UNIQUE INDEX observation_corrections_target_subject_sequence_unique_idx
    ON observation_corrections(observation_id, subject_id, correction_sequence);
CREATE UNIQUE INDEX thought_corrections_target_subject_sequence_unique_idx
    ON thought_corrections(thought_id, subject_id, correction_sequence);

CREATE TABLE situation_representation_origins (
    situation_id TEXT NOT NULL CHECK (length(trim(situation_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    correction_sequence INTEGER NULL,
    origin_kind TEXT NOT NULL CHECK (origin_kind IN ('userManualEntry', 'userManualCorrection')),
    PRIMARY KEY (situation_id, representation_sequence),
    UNIQUE (situation_id, subject_id, representation_sequence),
    CHECK ((representation_sequence = 0 AND correction_sequence IS NULL AND origin_kind = 'userManualEntry')
        OR (representation_sequence > 0 AND correction_sequence IS NOT NULL AND correction_sequence = representation_sequence AND origin_kind = 'userManualCorrection')),
    FOREIGN KEY (situation_id, subject_id) REFERENCES situations(id, subject_id) ON DELETE RESTRICT,
    FOREIGN KEY (situation_id, subject_id, correction_sequence)
        REFERENCES situation_corrections(situation_id, subject_id, correction_sequence) ON DELETE RESTRICT
);
CREATE TABLE observation_representation_origins (
    observation_id TEXT NOT NULL CHECK (length(trim(observation_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    correction_sequence INTEGER NULL,
    origin_kind TEXT NOT NULL CHECK (origin_kind IN ('userManualEntry', 'userManualCorrection')),
    PRIMARY KEY (observation_id, representation_sequence),
    UNIQUE (observation_id, subject_id, representation_sequence),
    CHECK ((representation_sequence = 0 AND correction_sequence IS NULL AND origin_kind = 'userManualEntry')
        OR (representation_sequence > 0 AND correction_sequence IS NOT NULL AND correction_sequence = representation_sequence AND origin_kind = 'userManualCorrection')),
    FOREIGN KEY (observation_id, subject_id) REFERENCES observations(id, subject_id) ON DELETE RESTRICT,
    FOREIGN KEY (observation_id, subject_id, correction_sequence)
        REFERENCES observation_corrections(observation_id, subject_id, correction_sequence) ON DELETE RESTRICT
);
CREATE TABLE thought_representation_origins (
    thought_id TEXT NOT NULL CHECK (length(trim(thought_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    correction_sequence INTEGER NULL,
    origin_kind TEXT NOT NULL CHECK (origin_kind IN ('userManualEntry', 'userManualCorrection')),
    PRIMARY KEY (thought_id, representation_sequence),
    UNIQUE (thought_id, subject_id, representation_sequence),
    CHECK ((representation_sequence = 0 AND correction_sequence IS NULL AND origin_kind = 'userManualEntry')
        OR (representation_sequence > 0 AND correction_sequence IS NOT NULL AND correction_sequence = representation_sequence AND origin_kind = 'userManualCorrection')),
    FOREIGN KEY (thought_id, subject_id) REFERENCES thoughts(id, subject_id) ON DELETE RESTRICT,
    FOREIGN KEY (thought_id, subject_id, correction_sequence)
        REFERENCES thought_corrections(thought_id, subject_id, correction_sequence) ON DELETE RESTRICT
);

CREATE TABLE situation_source_references (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    situation_id TEXT NOT NULL CHECK (length(trim(situation_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    raw_user_turn_id TEXT NULL CHECK (raw_user_turn_id IS NULL OR length(trim(raw_user_turn_id)) > 0),
    source_status TEXT NOT NULL CHECK (source_status IN ('available', 'deleted')),
    CHECK ((source_status = 'available' AND raw_user_turn_id IS NOT NULL)
        OR (source_status = 'deleted' AND raw_user_turn_id IS NULL)),
    FOREIGN KEY (situation_id, subject_id, representation_sequence)
        REFERENCES situation_representation_origins(situation_id, subject_id, representation_sequence) ON DELETE RESTRICT,
    FOREIGN KEY (raw_user_turn_id, subject_id) REFERENCES raw_user_turns(id, subject_id) ON DELETE RESTRICT
);
CREATE TABLE observation_source_references (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    observation_id TEXT NOT NULL CHECK (length(trim(observation_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    raw_user_turn_id TEXT NULL CHECK (raw_user_turn_id IS NULL OR length(trim(raw_user_turn_id)) > 0),
    source_status TEXT NOT NULL CHECK (source_status IN ('available', 'deleted')),
    CHECK ((source_status = 'available' AND raw_user_turn_id IS NOT NULL)
        OR (source_status = 'deleted' AND raw_user_turn_id IS NULL)),
    FOREIGN KEY (observation_id, subject_id, representation_sequence)
        REFERENCES observation_representation_origins(observation_id, subject_id, representation_sequence) ON DELETE RESTRICT,
    FOREIGN KEY (raw_user_turn_id, subject_id) REFERENCES raw_user_turns(id, subject_id) ON DELETE RESTRICT
);
CREATE TABLE thought_source_references (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    thought_id TEXT NOT NULL CHECK (length(trim(thought_id)) > 0),
    subject_id TEXT NOT NULL CHECK (length(trim(subject_id)) > 0),
    representation_sequence INTEGER NOT NULL CHECK (representation_sequence >= 0),
    raw_user_turn_id TEXT NULL CHECK (raw_user_turn_id IS NULL OR length(trim(raw_user_turn_id)) > 0),
    source_status TEXT NOT NULL CHECK (source_status IN ('available', 'deleted')),
    CHECK ((source_status = 'available' AND raw_user_turn_id IS NOT NULL)
        OR (source_status = 'deleted' AND raw_user_turn_id IS NULL)),
    FOREIGN KEY (thought_id, subject_id, representation_sequence)
        REFERENCES thought_representation_origins(thought_id, subject_id, representation_sequence) ON DELETE RESTRICT,
    FOREIGN KEY (raw_user_turn_id, subject_id) REFERENCES raw_user_turns(id, subject_id) ON DELETE RESTRICT
);

CREATE UNIQUE INDEX situation_source_references_live_unique_idx
    ON situation_source_references(situation_id, representation_sequence, raw_user_turn_id)
    WHERE source_status = 'available';
CREATE UNIQUE INDEX observation_source_references_live_unique_idx
    ON observation_source_references(observation_id, representation_sequence, raw_user_turn_id)
    WHERE source_status = 'available';
CREATE UNIQUE INDEX thought_source_references_live_unique_idx
    ON thought_source_references(thought_id, representation_sequence, raw_user_turn_id)
    WHERE source_status = 'available';
CREATE INDEX situation_source_references_raw_idx ON situation_source_references(raw_user_turn_id, subject_id);
CREATE INDEX observation_source_references_raw_idx ON observation_source_references(raw_user_turn_id, subject_id);
CREATE INDEX thought_source_references_raw_idx ON thought_source_references(raw_user_turn_id, subject_id);

CREATE TRIGGER situation_origin_immutable BEFORE UPDATE ON situation_representation_origins
BEGIN SELECT RAISE(ABORT, 'representation origin is immutable'); END;
CREATE TRIGGER observation_origin_immutable BEFORE UPDATE ON observation_representation_origins
BEGIN SELECT RAISE(ABORT, 'representation origin is immutable'); END;
CREATE TRIGGER thought_origin_immutable BEFORE UPDATE ON thought_representation_origins
BEGIN SELECT RAISE(ABORT, 'representation origin is immutable'); END;
CREATE TRIGGER situation_source_transition_guard BEFORE UPDATE ON situation_source_references
WHEN NOT (OLD.source_status = 'available' AND NEW.source_status = 'deleted' AND NEW.raw_user_turn_id IS NULL
    AND NEW.id = OLD.id AND NEW.situation_id = OLD.situation_id AND NEW.subject_id = OLD.subject_id
    AND NEW.representation_sequence = OLD.representation_sequence)
BEGIN SELECT RAISE(ABORT, 'source reference may only become a deleted marker'); END;
CREATE TRIGGER observation_source_transition_guard BEFORE UPDATE ON observation_source_references
WHEN NOT (OLD.source_status = 'available' AND NEW.source_status = 'deleted' AND NEW.raw_user_turn_id IS NULL
    AND NEW.id = OLD.id AND NEW.observation_id = OLD.observation_id AND NEW.subject_id = OLD.subject_id
    AND NEW.representation_sequence = OLD.representation_sequence)
BEGIN SELECT RAISE(ABORT, 'source reference may only become a deleted marker'); END;
CREATE TRIGGER thought_source_transition_guard BEFORE UPDATE ON thought_source_references
WHEN NOT (OLD.source_status = 'available' AND NEW.source_status = 'deleted' AND NEW.raw_user_turn_id IS NULL
    AND NEW.id = OLD.id AND NEW.thought_id = OLD.thought_id AND NEW.subject_id = OLD.subject_id
    AND NEW.representation_sequence = OLD.representation_sequence)
BEGIN SELECT RAISE(ABORT, 'source reference may only become a deleted marker'); END;

UPDATE app_metadata SET value = '7' WHERE key = 'schema_version';
