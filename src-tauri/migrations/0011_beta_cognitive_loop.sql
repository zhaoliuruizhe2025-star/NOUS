-- Additive local-only state; never a fact/evidence/training table.
CREATE TABLE beta_runs (
 id TEXT PRIMARY KEY, source_id TEXT REFERENCES raw_user_turns(id) ON DELETE SET NULL,
 revision INTEGER NOT NULL, state TEXT NOT NULL, created_at INTEGER NOT NULL,
 updated_at INTEGER NOT NULL, snapshot TEXT, diagnostic TEXT
);
CREATE TABLE beta_run_sources (
 run_id TEXT NOT NULL REFERENCES beta_runs(id) ON DELETE CASCADE,
 source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 PRIMARY KEY(run_id,source_id)
);
CREATE INDEX beta_runs_source ON beta_runs(source_id,updated_at);
CREATE TABLE beta_clarification_answers (
 source_id TEXT PRIMARY KEY REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 parent_source_id TEXT REFERENCES raw_user_turns(id) ON DELETE SET NULL,
 run_id TEXT NOT NULL REFERENCES beta_runs(id)
);
-- Explicit user provenance assertions, not inferred from row count or agreement.
CREATE TABLE beta_source_provenance (
 source_id TEXT PRIMARY KEY REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 origin TEXT NOT NULL CHECK(origin IN ('USER_VOLUNTEERED','UNKNOWN_ORIGIN')),
 episode_id TEXT, created_at INTEGER NOT NULL
);
CREATE TABLE beta_feedback (
 id TEXT PRIMARY KEY, run_id TEXT REFERENCES beta_runs(id), candidate_id TEXT,
 revision_id TEXT, category TEXT NOT NULL, layer TEXT NOT NULL, status TEXT NOT NULL,
 created_at INTEGER NOT NULL, details TEXT, effect_event TEXT,
 selected_source_id TEXT REFERENCES raw_user_turns(id) ON DELETE SET NULL
);
CREATE TABLE beta_feedback_sources (
 feedback_id TEXT NOT NULL REFERENCES beta_feedback(id) ON DELETE CASCADE,
 source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 PRIMARY KEY(feedback_id,source_id)
);
CREATE TABLE beta_disputed_relations (
 current_source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 historical_source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
 feedback_id TEXT NOT NULL REFERENCES beta_feedback(id),
 PRIMARY KEY(current_source_id,historical_source_id)
);
CREATE TABLE beta_feedback_authored_sources (
 feedback_id TEXT NOT NULL REFERENCES beta_feedback(id) ON DELETE CASCADE,
 authored_source_id TEXT NOT NULL,
 PRIMARY KEY(feedback_id,authored_source_id)
);
-- Purge entire potentially reconstructable payloads before removing any cited source.
CREATE TRIGGER beta_purge_deleted_source BEFORE DELETE ON raw_user_turns BEGIN
 UPDATE beta_feedback SET details=NULL, status='SOURCE_DELETED'
 WHERE id IN (SELECT feedback_id FROM beta_feedback_sources WHERE source_id=OLD.id)
 OR run_id IN (SELECT run_id FROM beta_run_sources WHERE source_id=OLD.id);
 UPDATE beta_runs SET snapshot=NULL,state='FAILED_NON_FATAL',diagnostic='SOURCE_DELETED',revision=revision+1
 WHERE id IN (SELECT run_id FROM beta_run_sources WHERE source_id=OLD.id) OR source_id=OLD.id;
END;
INSERT INTO app_metadata(key,value) VALUES ('automatic_understanding','false');
UPDATE app_metadata SET value='11' WHERE key='schema_version';
