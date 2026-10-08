-- Additive second calibration. Version 2 sources and revision lineage stay untouched.
CREATE TABLE story_calibration_workspace (
  id INTEGER PRIMARY KEY CHECK(id=1),
  status TEXT NOT NULL CHECK(status IN ('PENDING','IN_PROGRESS','COMPLETED','SKIPPED')),
  current_question INTEGER NOT NULL CHECK(current_question BETWEEN 0 AND 4),
  revision INTEGER NOT NULL CHECK(revision >= 0),
  updated_at_ms INTEGER NOT NULL CHECK(updated_at_ms >= 0)
);
CREATE TABLE story_calibration_progress (
  question_key TEXT PRIMARY KEY CHECK(question_key IN ('decision','uncertainty','belief','misunderstood')),
  outcome TEXT NOT NULL CHECK(outcome IN ('ANSWERED','SKIPPED','UNKNOWN')),
  updated_at_ms INTEGER NOT NULL CHECK(updated_at_ms >= 0)
);
CREATE TABLE story_calibration_versions (
  id TEXT PRIMARY KEY,
  question_key TEXT NOT NULL CHECK(question_key IN ('decision','uncertainty','belief','misunderstood')),
  source_id TEXT NOT NULL UNIQUE REFERENCES raw_user_turns(id) ON DELETE CASCADE,
  revision INTEGER NOT NULL CHECK(revision > 0),
  supersedes_id TEXT REFERENCES story_calibration_versions(id) ON DELETE SET NULL,
  state TEXT NOT NULL CHECK(state IN ('CURRENT','SUPERSEDED')),
  origin TEXT NOT NULL CHECK(origin='USER_VOLUNTEERED_ONBOARDING_CONTEXT'),
  created_at_ms INTEGER NOT NULL CHECK(created_at_ms >= 0),
  UNIQUE(question_key,revision)
);
CREATE UNIQUE INDEX story_calibration_one_current ON story_calibration_versions(question_key) WHERE state='CURRENT';
-- Existing Beta owners are invited from Settings. Fresh profiles enter calibration.
INSERT INTO story_calibration_workspace(id,status,current_question,revision,updated_at_ms)
SELECT 1, CASE WHEN status IN ('COMPLETED','SKIPPED','IN_PROGRESS') THEN 'SKIPPED' ELSE 'PENDING' END, 0, 0, 0
FROM onboarding_workspace WHERE id=1;
UPDATE app_metadata SET value='13' WHERE key='schema_version';
