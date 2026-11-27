-- User feedback is separate from raw testimony and machine extraction.
-- A review is never independent evidence or long-term model authorization.
CREATE TABLE interpretation_reviews (
  node_id TEXT NOT NULL,
  revision INTEGER NOT NULL CHECK(revision > 0),
  source_id TEXT NOT NULL REFERENCES raw_user_turns(id) ON DELETE CASCADE,
  original_statement TEXT NOT NULL,
  statement TEXT NOT NULL,
  category TEXT NOT NULL CHECK(category IN ('unknown','thought','opinion','belief','portrait')),
  action TEXT NOT NULL CHECK(action IN ('CONFIRM','CORRECT','REJECT','RECLASSIFY')),
  created_at_ms INTEGER NOT NULL,
  PRIMARY KEY(node_id,revision)
);
CREATE INDEX interpretation_reviews_source ON interpretation_reviews(source_id);
-- Even a concurrent inference result cannot replace an explicitly reviewed reading.
CREATE TRIGGER interpretation_review_protect_update BEFORE UPDATE OF wire ON history_semantics
WHEN NEW.wire <> OLD.wire AND EXISTS(SELECT 1 FROM interpretation_reviews WHERE source_id=NEW.source_id)
BEGIN SELECT RAISE(ABORT,'User reviewed interpretation requires separate proposal'); END;
CREATE TRIGGER interpretation_review_protect_insert BEFORE INSERT ON history_semantics
WHEN EXISTS(SELECT 1 FROM interpretation_reviews WHERE source_id=NEW.source_id)
BEGIN SELECT RAISE(ABORT,'User reviewed interpretation requires separate proposal'); END;
UPDATE app_metadata SET value='14' WHERE key='schema_version';
