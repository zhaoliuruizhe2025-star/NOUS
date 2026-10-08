-- Versioned, user-authored starting context. Answer text remains in raw_user_turns;
-- this workspace records only flow state and provenance/correction links.
CREATE TABLE onboarding_workspace (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  onboarding_version INTEGER NOT NULL CHECK (onboarding_version > 0),
  status TEXT NOT NULL CHECK (status IN ('PENDING','IN_PROGRESS','COMPLETED','SKIPPED')),
  current_question INTEGER NOT NULL CHECK (current_question BETWEEN 0 AND 4),
  revision INTEGER NOT NULL CHECK (revision >= 0),
  updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0),
  completed_at_ms INTEGER CHECK (completed_at_ms IS NULL OR completed_at_ms >= 0)
);

CREATE TABLE onboarding_question_progress (
  question_key TEXT PRIMARY KEY CHECK (question_key IN ('attention','context','misunderstood','interaction')),
  outcome TEXT NOT NULL CHECK (outcome IN ('ANSWERED','SKIPPED','UNKNOWN')),
  updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= 0)
);

CREATE TABLE onboarding_context_versions (
  id TEXT PRIMARY KEY,
  question_key TEXT NOT NULL CHECK (question_key IN ('attention','context','misunderstood','interaction')),
  source_id TEXT NOT NULL UNIQUE REFERENCES raw_user_turns(id) ON DELETE CASCADE,
  revision INTEGER NOT NULL CHECK (revision > 0),
  supersedes_id TEXT REFERENCES onboarding_context_versions(id) ON DELETE SET NULL,
  state TEXT NOT NULL CHECK (state IN ('CURRENT','SUPERSEDED')),
  origin TEXT NOT NULL CHECK (origin = 'USER_VOLUNTEERED_ONBOARDING_CONTEXT'),
  created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0),
  UNIQUE(question_key, revision)
);
CREATE UNIQUE INDEX onboarding_one_current_answer
  ON onboarding_context_versions(question_key) WHERE state = 'CURRENT';

INSERT INTO onboarding_workspace
  (id, onboarding_version, status, current_question, revision, updated_at_ms, completed_at_ms)
VALUES (1, 2, 'PENDING', 0, 0, 0, NULL);

UPDATE app_metadata SET value='12' WHERE key='schema_version';
