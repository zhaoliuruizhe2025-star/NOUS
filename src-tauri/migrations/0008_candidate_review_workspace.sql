-- Additive, local-only derived proposals. Not canonical Self Model entities.
CREATE TABLE candidate_review_workspace (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    revision INTEGER NOT NULL CHECK (revision >= 0),
    document TEXT NOT NULL CHECK (json_valid(document))
);
INSERT INTO candidate_review_workspace (id, revision, document)
VALUES (1, 0, '{"format":"CR-v1","revision":0,"nodes":[],"versions":[],"reviews":[]}');
UPDATE app_metadata SET value = '8' WHERE key = 'schema_version';
