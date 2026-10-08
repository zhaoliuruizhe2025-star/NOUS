-- Additive proposition store. Existing Belief/Value records are not reinterpreted.
CREATE TABLE self_model_revision_workspace (
 id INTEGER PRIMARY KEY CHECK(id=1),
 revision INTEGER NOT NULL CHECK(revision>=0),
 document TEXT NOT NULL CHECK(json_valid(document))
);
INSERT INTO self_model_revision_workspace VALUES
 (1,0,'{"format":"SM-v1","revision":0,"proposals":[],"versions":[],"authorizations":[],"authoredSources":[],"events":[],"relations":[]}');
UPDATE app_metadata SET value='9' WHERE key='schema_version';
