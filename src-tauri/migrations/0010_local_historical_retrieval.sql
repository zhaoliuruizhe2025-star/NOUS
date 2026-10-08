-- Derived, local-only retrieval data. A cheap queue is committed with raw save;
-- optional semantic/index work is never a prerequisite for saving experience.
CREATE TABLE history_semantics (
 source_id TEXT PRIMARY KEY REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 wire TEXT NOT NULL,
 provider_identity TEXT NOT NULL,
 source_metadata TEXT NOT NULL DEFAULT '{"origin":"UNKNOWN_ORIGIN"}',
 state TEXT NOT NULL CHECK(state IN ('CURRENT','STALE','INVALIDATED')),
 revision INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE history_documents (
 source_id TEXT UNIQUE NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 body TEXT NOT NULL,
 excluded INTEGER NOT NULL DEFAULT 0 CHECK(excluded IN (0,1))
);
CREATE VIRTUAL TABLE history_fts USING fts5(body, content='history_documents', content_rowid='rowid');
CREATE TRIGGER history_document_insert AFTER INSERT ON history_documents BEGIN
 INSERT INTO history_fts(rowid,body) VALUES(new.rowid,new.body);
END;
CREATE TRIGGER history_document_delete AFTER DELETE ON history_documents BEGIN
 INSERT INTO history_fts(history_fts,rowid,body) VALUES('delete',old.rowid,old.body);
END;
CREATE TRIGGER history_document_update AFTER UPDATE ON history_documents BEGIN
 INSERT INTO history_fts(history_fts,rowid,body) VALUES('delete',old.rowid,old.body);
 INSERT INTO history_fts(rowid,body) VALUES(new.rowid,new.body);
END;
CREATE TABLE history_features (
 source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 kind TEXT NOT NULL,
 term TEXT NOT NULL,
 PRIMARY KEY(kind,term,source_id)
);
CREATE INDEX history_features_source ON history_features(source_id);
CREATE TABLE history_index_queue (
 source_id TEXT PRIMARY KEY REFERENCES raw_user_turns(id) ON DELETE CASCADE
);
CREATE TABLE history_corrections (
 target_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 correction_source_id TEXT REFERENCES raw_user_turns(id) ON DELETE SET NULL,
 target_kind TEXT NOT NULL CHECK(target_kind IN ('SOURCE','INTERPRETATION')),
 PRIMARY KEY(target_id,correction_source_id,target_kind)
);
CREATE TRIGGER history_source_created AFTER INSERT ON raw_user_turns BEGIN
 INSERT OR IGNORE INTO history_index_queue(source_id) VALUES(new.id);
END;
INSERT INTO history_index_queue SELECT id FROM raw_user_turns;
UPDATE app_metadata SET value='10' WHERE key='schema_version';
